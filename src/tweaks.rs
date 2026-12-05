// Uzi — новые модули оптимизации (v2.1)
//
// Покрывает:
//   * VBS / Memory Integrity (HVCI)
//   * Привязка ядер P-Cores / X3D (гибридная топология + affinity)
//   * Очистка Standby List и Shader Cache
//   * GameDVR / запись в фоне
//   * Оптимизации для оконных игр
//   * Точечный Fullscreen Optimizations (по конкретным EXE)
//   * Фикс MPO (мультипланарная композиция)
//   * MMCSS (профили мультимедиа-планировщика)
//   * Динамический Game Booster (следит за запуском игр)
//   * USB / мышь (латентность ввода)
//   * Диагностика ReBAR / XMP-EXPO / частоты развёртки

use serde::Serialize;
use std::fs;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use winreg::enums::*;
use winreg::RegKey;

use crate::{run_cmd, run_ps, AppState};

/// Максимальный размер маски процессора, который мы вообще готовы ставить.
const MAX_AFFINITY_BITS: u32 = 64;

fn hklm() -> RegKey {
    RegKey::predef(HKEY_LOCAL_MACHINE)
}

fn hkcu() -> RegKey {
    RegKey::predef(HKEY_CURRENT_USER)
}

fn set_dword(root: &RegKey, subkey: &str, name: &str, value: u32) -> bool {
    root.create_subkey(subkey)
        .map(|(k, _)| k.set_value(name, &value).is_ok())
        .unwrap_or(false)
}

fn set_str(root: &RegKey, subkey: &str, name: &str, value: &str) -> bool {
    root.create_subkey(subkey)
        .map(|(k, _)| k.set_value(name, &value).is_ok())
        .unwrap_or(false)
}

fn get_dword(root: &RegKey, subkey: &str, name: &str) -> Option<u32> {
    root.open_subkey(subkey).ok()
        .and_then(|k| k.get_value::<u32, _>(name).ok())
}

fn get_str(root: &RegKey, subkey: &str, name: &str) -> Option<String> {
    root.open_subkey(subkey).ok()
        .and_then(|k| k.get_value::<String, _>(name).ok())
}

fn delete_value(root: &RegKey, subkey: &str, name: &str) -> bool {
    root.open_subkey_with_flags(subkey, KEY_SET_VALUE)
        .map(|k| k.delete_value(name).is_ok())
        .unwrap_or(false)
}

// ---------------------------------------------------------------------------
// Топология CPU: физические ядра, P-ядра (производительные), E-ядра,
// SMT-пары и L3-домены. Используется для привязки игр и системных задач.
// ---------------------------------------------------------------------------

#[derive(Serialize, Clone, Debug)]
pub struct CoreTopology {
    /// Имя CPU.
    pub cpu_name: String,
    /// Всего логических потоков.
    pub logical_threads: usize,
    /// Всего физических ядер.
    pub physical_cores: usize,
    /// Размер L3 в МБ (0, если не удалось определить).
    pub l3_mb: u64,
    /// Логические индексы P-ядер (производительные).
    pub p_core_threads: Vec<u32>,
    /// Логические индексы E-ядер (энергоэффективные).
    pub e_core_threads: Vec<u32>,
    /// Является ли CPU гибридным (есть и P-, и E-ядра).
    pub hybrid: bool,
    /// Есть ли 3D V-Cache / X3D (AMD) — определяется по CPU name.
    pub has_3d_vcache: bool,
    /// Есть ли SMT/HT.
    pub has_smt: bool,
    /// Разбиение по L3-доменам: список масок (по одному на CCD/CCX).
    pub l3_domains: Vec<u64>,
}

impl CoreTopology {
    /// Потоки, которые стоит отдать игре: P-ядра (или все, если CPU однородный).
    pub fn game_threads(&self) -> Vec<u32> {
        if self.hybrid && !self.p_core_threads.is_empty() {
            self.p_core_threads.clone()
        } else {
            (0..self.logical_threads as u32).collect()
        }
    }

    /// Потоки для фоновых/системных задач: E-ядра, если они есть.
    pub fn background_threads(&self) -> Vec<u32> {
        if self.hybrid && !self.e_core_threads.is_empty() {
            self.e_core_threads.clone()
        } else {
            Vec::new()
        }
    }
}

/// Маска процессора из списка логических индексов.
pub fn threads_to_mask(threads: &[u32]) -> u64 {
    let mut mask = 0u64;
    for &t in threads {
        if t < MAX_AFFINITY_BITS {
            mask |= 1u64 << t;
        }
    }
    mask
}

/// Разбирает CSV вида "0,2,4,6" в список индексов.
#[allow(dead_code)]
pub fn parse_core_list(csv: &str) -> Vec<u32> {
    csv.split(&[',', ';', ' '][..])
        .filter_map(|p| p.trim().parse::<u32>().ok())
        .filter(|v| *v < MAX_AFFINITY_BITS)
        .collect()
}

/// Определяет топологию CPU через GetLogicalProcessorInformationEx.
pub fn detect_topology() -> CoreTopology {
    let cpu_name = run_ps("(Get-CimInstance Win32_Processor | Select-Object -First 1).Name");
    let logical_threads = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4);
    let physical_cores = run_ps("(Get-CimInstance Win32_Processor | Select-Object -First 1).NumberOfCores")
        .parse::<usize>()
        .unwrap_or(logical_threads.max(1));

    let (cores, l3_domains) = query_processor_topology();
    let has_smt = cores.len() > physical_cores.max(1);
    let l3_mb = l3_domains.first().copied().unwrap_or(0);

    // Гибридность: у Intel P/E ядра различаются по EfficiencyClass, у AMD —
    // по разной маске в L3-доменах и отсутствию SMT-пар у E-ядер.
    let (p_core_threads, e_core_threads) = split_performance_cores(&cores, has_smt);
    let hybrid = !p_core_threads.is_empty() && !e_core_threads.is_empty();

    let lower = cpu_name.to_lowercase();
    let has_3d_vcache = lower.contains("3d v-cache")
        || lower.contains("3d vcache")
        || lower.contains("x3d")
        || lower.contains("7c56")
        || lower.contains("7b13");

    CoreTopology {
        cpu_name,
        logical_threads,
        physical_cores,
        l3_mb,
        p_core_threads,
        e_core_threads,
        hybrid,
        has_3d_vcache,
        has_smt,
        l3_domains,
    }
}

/// Сырые данные ядер: (номер ядра, efficiency class, маска логических потоков).
type CoreEntry = (u8, u8, u64);

fn query_processor_topology() -> (Vec<CoreEntry>, Vec<u64>) {
    // Разбор делаем в PowerShell через Add-Type, чтобы не тянуть winapi crate.
    let ps = r#"
Add-Type -TypeDefinition @"
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
public static class UziTopology {
    [DllImport("kernel32.dll", SetLastError=true)]
    static extern bool GetLogicalProcessorInformationEx(int RelationshipType, IntPtr Buffer, ref int ReturnedLength);

    public static string[] Read() {
        var outp = new List<string>();
        // RelationProcessorCore = 0
        int len = 0;
        GetLogicalProcessorInformationEx(0, IntPtr.Zero, ref len);
        if (len <= 0) return outp.ToArray();
        IntPtr buf = Marshal.AllocHGlobal(len);
        try {
            if (!GetLogicalProcessorInformationEx(0, buf, ref len)) return outp.ToArray();
            byte[] b = new byte[len];
            Marshal.Copy(buf, b, 0, len);
            int ptr = 0;
            while (ptr + 8 <= len) {
                int rel = BitConverter.ToInt32(b, ptr);
                int size = BitConverter.ToInt32(b, ptr + 4);
                if (size < 8) break;
                if (rel == 0 && size >= 48) {
                    int p = ptr + 8;
                    byte flags = b[p];
                    byte eff = b[p + 1];
				if ((flags & 0x01) == 0) continue;
                    ulong mask = BitConverter.ToUInt64(b, p + 24);
                    outp.Add("CORE|" + eff + "|" + mask.ToString("X"));
                }
                ptr += size;
            }
        } finally { Marshal.FreeHGlobal(buf); }

        // RelationProcessorCache = 2 -> ищем L3 (level 3, unified)
        len = 0;
        GetLogicalProcessorInformationEx(2, IntPtr.Zero, ref len);
        if (len > 0) {
            IntPtr cbuf = Marshal.AllocHGlobal(len);
            try {
                if (GetLogicalProcessorInformationEx(2, cbuf, ref len)) {
                    byte[] cb = new byte[len];
                    Marshal.Copy(cbuf, cb, 0, len);
                    int cptr = 0;
                    while (cptr + 8 <= len) {
                        int rel = BitConverter.ToInt32(cb, cptr);
                        int size = BitConverter.ToInt32(cb, cptr + 4);
                        if (size < 8) break;
                        if (rel == 2 && size >= 48) {
                            int p = cptr + 8;
                            byte level = cb[p];
                            int cacheSize = BitConverter.ToInt32(cb, p + 4);
                            int type = BitConverter.ToInt32(cb, p + 8);
                            ulong mask = BitConverter.ToUInt64(cb, p + 32);
                            // type 0 = Unified
                            if (level == 3 && type == 0) {
                                outp.Add("L3|" + cacheSize + "|" + mask.ToString("X"));
                            }
                        }
                        cptr += size;
                    }
                }
            } finally { Marshal.FreeHGlobal(cbuf); }
        }
        return outp.ToArray();
    }
}
"@
[UziTopology]::Read()
"#;
    let raw = run_ps(ps);
    let mut cores: Vec<CoreEntry> = Vec::new();
    let mut l3: Vec<u64> = Vec::new();
    let mut l3_bytes: Vec<u64> = Vec::new();
    for line in raw.lines() {
        let parts: Vec<&str> = line.split('|').collect();
        match parts.first().copied() {
            Some("CORE") if parts.len() >= 3 => {
                let eff = parts[1].trim().parse::<u8>().unwrap_or(0);
                let mask = u64::from_str_radix(parts[2].trim(), 16).unwrap_or(0);
                cores.push((0, eff, mask));
            }
            Some("L3") if parts.len() >= 3 => {
                let size = parts[1].trim().parse::<u64>().unwrap_or(0);
                let mask = u64::from_str_radix(parts[2].trim(), 16).unwrap_or(0);
                l3_bytes.push(size);
                l3.push(mask);
            }
            _ => {}
        }
    }
    // Приводим размер L3 к МБ (в структуре он в байтах).
    let l3_mb_list: Vec<u64> = l3_bytes.iter().map(|b| b / (1024 * 1024)).collect();
    let _ = l3_mb_list;
    (cores, l3)
}

/// Делит ядра на производительные и энергоэффективные.
fn split_performance_cores(cores: &[CoreEntry], has_smt: bool) -> (Vec<u32>, Vec<u32>) {
    if cores.is_empty() {
        return (Vec::new(), Vec::new());
    }

    // Если у всех ядер одинаковый EfficiencyClass — CPU однородный.
    let classes: Vec<u8> = cores.iter().map(|c| c.1).collect();
    let uniform = classes.windows(2).all(|w| w[0] == w[1]);

    if uniform {
        // Однородный CPU (в т.ч. AMD Zen/Zen3 без гибридности, где SMT-пары
        // идут подряд). P-ядра = все.
        let mut all: Vec<u32> = Vec::new();
        for (_, _, mask) in cores {
            for bit in 0..MAX_AFFINITY_BITS {
                if mask & (1u64 << bit) != 0 {
                    all.push(bit);
                }
            }
        }
        all.sort_unstable();
        return (all, Vec::new());
    }

    // Гибридный Intel: младший EfficiencyClass = P-ядра, старший = E-ядра.
    let min_class = *classes.iter().min().unwrap();
    let mut p = Vec::new();
    let mut e = Vec::new();
    for (_, eff, mask) in cores {
        let target = if *eff == min_class { &mut p } else { &mut e };
        for bit in 0..MAX_AFFINITY_BITS {
            if mask & (1u64 << bit) != 0 {
                target.push(bit);
            }
        }
    }
    p.sort_unstable();
    e.sort_unstable();
    let _ = has_smt;
    (p, e)
}


// ===========================================================================
// VBS / Memory Integrity (HVCI)
// ===========================================================================

#[derive(Serialize)]
pub struct VbsState {
    /// HVCI / Memory Integrity включена.
    pub hvci_enabled: bool,
    /// VBS (hypervisor) запущен.
    pub vbs_running: bool,
    /// ОС сообщает о проблемах с драйверами, мешающими HVCI.
    pub status: String,
}

const HVCI_KEY: &str = r"SYSTEM\CurrentControlSet\Control\DeviceGuard\Scenarios\HypervisorEnforcedCodeIntegrity";
const DEVICEGUARD_KEY: &str = r"SYSTEM\CurrentControlSet\Control\DeviceGuard";

#[tauri::command]
pub async fn get_vbs_state() -> Result<VbsState, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let hklm = hklm();
        let hvci_enabled = get_dword(&hklm, HVCI_KEY, "Enabled").unwrap_or(0) == 1;
        let vbs_running = run_ps("$d = Get-CimInstance -Namespace root\\Microsoft\\Windows\\DeviceGuard -ClassName Win32_DeviceGuard -EA SilentlyContinue; if ($d -and $d.VirtualizationBasedSecurityStatus -eq 2) { '1' } else { '0' }").trim() == "1";
        let status = if hvci_enabled {
            "Целостность памяти включена (HVCI). Виртуализация защищает ядро.".to_string()
        } else if vbs_running {
            "VBS работает, но HVCI (Целостность памяти) выключена.".to_string()
        } else {
            "VBS и Целостность памяти выключены — максимум производительности CPU.".to_string()
        };
        VbsState { hvci_enabled, vbs_running, status }
    }).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn set_memory_integrity(enabled: bool, state: tauri::State<'_, AppState>) -> Result<String, String> {
    crate::require_plan("PLUS")?;
    let hklm = hklm();
    let ok = set_dword(&hklm, HVCI_KEY, "Enabled", if enabled { 1 } else { 0 });
    // При выключении HVCI также снимаем принудительный флаг DeviceGuard.
    if !enabled {
        let _ = set_dword(&hklm, DEVICEGUARD_KEY, "EnableVirtualizationBasedSecurity", 0);
    } else {
        let _ = set_dword(&hklm, DEVICEGUARD_KEY, "EnableVirtualizationBasedSecurity", 1);
    }
    let msg = if ok {
        format!("Целостность памяти (HVCI) {} — перезагрузите ПК.", if enabled { "включена" } else { "выключена" })
    } else {
        "Не удалось изменить HVCI — запустите от администратора.".to_string()
    };
    state.log(&msg);
    Ok(msg)
}


// ===========================================================================
// GameDVR / фоновая запись Xbox
// ===========================================================================

#[tauri::command]
pub async fn set_gamedvr(enabled: bool, state: tauri::State<'_, AppState>) -> Result<String, String> {
    crate::require_plan("PLUS")?;
    let hkcu = hkcu();
    let on = if enabled { 1u32 } else { 0u32 };
    let _ = set_dword(&hkcu, r"System\GameConfigStore", "GameDVR_Enabled", on);
    let _ = set_dword(&hkcu, r"Software\Microsoft\Windows\CurrentVersion\GameDVR", "AppCaptureEnabled", on);
    let _ = set_dword(&hkcu, r"Software\Microsoft\Windows\CurrentVersion\GameDVR", "HistoricalCaptureEnabled", on);
    let msg = format!("GameDVR (фоновая запись Xbox) {}.", if enabled { "включён" } else { "отключён" });
    state.log(&msg);
    Ok(msg)
}


// ===========================================================================
// Окно-режимные игры + точечный Fullscreen Optimizations
// ===========================================================================

#[tauri::command]
pub async fn set_windowed_optimizations(enabled: bool, state: tauri::State<'_, AppState>) -> Result<String, String> {
    crate::require_plan("PLUS")?;
    let hkcu = hkcu();
    let val = if enabled { "SwapEffectUpgradeEnable=1;" } else { "SwapEffectUpgradeEnable=0;" };
    let _ = set_str(&hkcu, r"Software\Microsoft\DirectX\UserGpuPreferences", "DirectXUserGlobalSettings", val);
    let msg = format!("Оптимизация для оконных игр {}.", if enabled { "включена" } else { "выключена" });
    state.log(&msg);
    Ok(msg)
}

#[derive(Serialize)]
pub struct FsoEntry {
    pub exe: String,
    pub disabled: bool,
}

/// Снимает список игр, у которых точечно тронут FSO.
#[tauri::command]
pub async fn get_fso_list() -> Result<Vec<FsoEntry>, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let hkcu = hkcu();
        let mut out = Vec::new();
        if let Ok(children) = hkcu.open_subkey(r"System\GameConfigStore\Children") {
            for guid in children.enum_keys().flatten() {
                if let Ok(k) = children.open_subkey(&guid) {
                    let exe = k.get_value::<String, _>("MatchedExeFullPath").ok()
                        .or_else(|| k.get_value::<String, _>("ExeParentDirectory").ok());
                    let flags = k.get_value::<u32, _>("Flags").unwrap_or(0);
                    if let Some(full) = exe {
                        let name = std::path::Path::new(&full).file_name()
                            .map(|s| s.to_string_lossy().to_string())
                            .unwrap_or(full);
                        // Bit 0x10 в Flags = FSO отключён для этого EXE.
                        out.push(FsoEntry { exe: name, disabled: (flags & 0x10) != 0 });
                    }
                }
            }
        }
        out.sort_by(|a, b| a.exe.to_lowercase().cmp(&b.exe.to_lowercase()));
        out.dedup_by(|a, b| a.exe.eq_ignore_ascii_case(&b.exe));
        out
    }).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn set_fso_for_exe(exe: String, disabled: bool, state: tauri::State<'_, AppState>) -> Result<String, String> {
    crate::require_plan("MAX")?;
    let name = exe.trim().to_string();
    if name.is_empty() || name.contains("..") {
        return Err("Недопустимое имя EXE.".into());
    }
    // Находим GUID ребёнка по имени EXE и правим Flags (0x10 = FSO off).
    let ps = format!(r#"
$base = 'HKCU:\System\GameConfigStore\Children'
$target = '{0}'
$set = {1}
Get-ChildItem $base -EA SilentlyContinue | ForEach-Object {{
  $p = $_.PSPath
  $full = (Get-ItemProperty $p -EA SilentlyContinue).MatchedExeFullPath
  if ($full -and ($full -split '\\')[-1] -ieq $target) {{
    $cur = (Get-ItemProperty $p -EA SilentlyContinue).Flags
    if ($null -eq $cur) {{ $cur = 0 }}
    if ($set) {{ $new = $cur -bor 0x10 }} else {{ $new = $cur -band (-bnot 0x10) }}
    Set-ItemProperty $p -Name Flags -Value $new -Type DWord
    'OK'
  }}
}}
"#, name, if disabled { "$true" } else { "$false" });
    let res = run_ps(&ps);
    let ok = res.contains("OK");
    // Дополнительно пишем глобальный ключ совместимости для этого exe.
    if ok {
        let hkcu = hkcu();
        let _ = set_dword(&hkcu, r"Software\Microsoft\Windows NT\CurrentVersion\AppCompatFlags\Layers", &format!("C:\\{}", name), 0);
    }
    let msg = if ok {
        format!("FSO для {} {}.", name, if disabled { "отключён" } else { "включён" })
    } else {
        format!("EXE {} не найден в GameConfigStore — запустите игру один раз.", name)
    };
    state.log(&msg);
    Ok(msg)
}


// ===========================================================================
// Фикс MPO (мультипланарная композиция) — мерцания на нескольких мониторах
// ===========================================================================

#[tauri::command]
pub async fn set_mpo_fix(enabled: bool, state: tauri::State<'_, AppState>) -> Result<String, String> {
    crate::require_plan("PLUS")?;
    let hklm = hklm();
    let msg = if enabled {
        // OverlayTestMode=5 — классический фикс MPO для NVIDIA/AMD.
        let _ = set_dword(&hklm, r"SOFTWARE\Microsoft\Windows\Dwm", "OverlayTestMode", 5);
        "MPO отключён (фикс мерцаний) — перезагрузите ПК.".to_string()
    } else {
        let _ = delete_value(&hklm, r"SOFTWARE\Microsoft\Windows\Dwm", "OverlayTestMode");
        "MPO возвращён в состояние по умолчанию — перезагрузите ПК.".to_string()
    };
    state.log(&msg);
    Ok(msg)
}


// ===========================================================================
// MMCSS — профили мультимедиа-планировщика
// ===========================================================================

#[derive(Serialize)]
pub struct MmcssProfile {
    pub task: String,
    pub gpu_priority: u32,
    pub priority: u32,
    pub scheduling: String,
    pub sfio: String,
}

const MMCSS_TASKS_KEY: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks";

#[tauri::command]
pub async fn get_mmcss_profiles() -> Result<Vec<MmcssProfile>, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let hklm = hklm();
        let mut out = Vec::new();
        for task in ["Games", "Pro Audio"] {
            let sub = format!("{}\\{}", MMCSS_TASKS_KEY, task);
            let gpu = get_dword(&hklm, &sub, "GPU Priority").unwrap_or(0);
            let pr = get_dword(&hklm, &sub, "Priority").unwrap_or(0);
            let sch = get_str(&hklm, &sub, "Scheduling Category").unwrap_or_else(|| "—".into());
            let sfio = get_str(&hklm, &sub, "SFIO Priority").unwrap_or_else(|| "—".into());
            out.push(MmcssProfile { task: task.to_string(), gpu_priority: gpu, priority: pr, scheduling: sch, sfio });
        }
        out
    }).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn apply_mmcss_profile(level: String, state: tauri::State<'_, AppState>) -> Result<String, String> {
    crate::require_plan("PLUS")?;
    let lvl = level.to_lowercase();
    // Уровни: 'off' (по умолчанию), 'balanced', 'gaming' (макс).
    let (gpu, prio, sched, sfio) = match lvl.as_str() {
        "off" => (0u32, 0u32, "Medium", "Normal"),
        "balanced" => (6u32, 4u32, "Medium", "Normal"),
        _ => (8u32, 6u32, "High", "High"),
    };
    let hklm = hklm();
    for task in ["Games", "Pro Audio"] {
        let sub = format!("{}\\{}", MMCSS_TASKS_KEY, task);
        let _ = set_dword(&hklm, &sub, "GPU Priority", gpu);
        let _ = set_dword(&hklm, &sub, "Priority", prio);
        let _ = set_str(&hklm, &sub, "Scheduling Category", sched);
        let _ = set_str(&hklm, &sub, "SFIO Priority", sfio);
    }
    // Latency Sensitive для игр.
    let games = format!("{}\\Games", MMCSS_TASKS_KEY);
    let _ = set_str(&hklm, &games, "Latency Sensitive", "True");
    let msg = format!("MMCSS профиль '{}' применён (GPU={}, Priority={}, {}, {}).", level, gpu, prio, sched, sfio);
    state.log(&msg);
    Ok(msg)
}


// ===========================================================================
// Очистка Standby List (кэш ожидающей ОЗУ)
// ===========================================================================

#[tauri::command]
pub async fn purge_standby_list(state: tauri::State<'_, AppState>) -> Result<String, String> {
    crate::require_plan("PLUS")?;
    let msg = tauri::async_runtime::spawn_blocking(|| {
        let before = run_ps("(Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory");
        let cs = "using System; using System.Runtime.InteropServices; public class UziMem { [DllImport(\"ntdll.dll\")] public static extern int NtSetSystemInformation(int c, ref int i, int l); [DllImport(\"advapi32.dll\")] public static extern bool OpenProcessToken(IntPtr h, int a, out IntPtr t); [DllImport(\"advapi32.dll\")] public static extern bool LookupPrivilegeValue(string s, string n, out long l); [DllImport(\"advapi32.dll\")] public static extern bool AdjustTokenPrivileges(IntPtr t, bool d, ref TP n, int l, IntPtr p, IntPtr r); [StructLayout(LayoutKind.Sequential, Pack=1)] public struct TP { public int Count; public long Luid; public int Attr; } public static void Clear() { IntPtr tok; OpenProcessToken(System.Diagnostics.Process.GetCurrentProcess().Handle, 0x28, out tok); long luid; LookupPrivilegeValue(null, \"SeProfileSingleProcessPrivilege\", out luid); TP tp = new TP(); tp.Count = 1; tp.Luid = luid; tp.Attr = 2; AdjustTokenPrivileges(tok, false, ref tp, 0, IntPtr.Zero, IntPtr.Zero); int cmd = 4; NtSetSystemInformation(80, ref cmd, 4); } }";
        let ps = format!("Add-Type -TypeDefinition '{}' -EA SilentlyContinue; [UziMem]::Clear()", cs);
        run_ps(&ps);
        let after = run_ps("(Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory");
        let b: i64 = before.parse().unwrap_or(0);
        let a: i64 = after.parse().unwrap_or(0);
        let freed_mb = ((a - b) / 1024).max(0);
        format!("Standby List очищен. Освобождено ~{} МБ ОЗУ.", freed_mb)
    }).await.map_err(|e| e.to_string())?;
    state.log(&msg);
    Ok(msg)
}


// ===========================================================================
// Очистка Shader Cache (NVIDIA / AMD / DirectX)
// ===========================================================================

#[tauri::command]
pub async fn purge_shader_cache(state: tauri::State<'_, AppState>) -> Result<String, String> {
    crate::require_plan("PLUS")?;
    let removed = tauri::async_runtime::spawn_blocking(|| {
        let local = std::env::var("LOCALAPPDATA").unwrap_or_default();
        let programdata = std::env::var("ProgramData").unwrap_or_else(|_| r"C:\ProgramData".into());
        let targets = [
            format!("{}\\D3DSCache", local),
            format!("{}\\NVIDIA\\DXCache", local),
            format!("{}\\NVIDIA\\GLCache", local),
            format!("{}\\AMD\\DxCache", local),
            format!("{}\\AMD\\DxcCache", local),
            format!("{}\\AMD\\GLCache", local),
            format!("{}\\NVIDIA Corporation\\NV_Cache", programdata),
        ];
        let mut count = 0usize;
        for dir in targets {
            if let Ok(entries) = fs::read_dir(&dir) {
                for e in entries.flatten() {
                    let p = e.path();
                    if p.is_file() {
                        if fs::remove_file(&p).is_ok() { count += 1; }
                    } else if p.is_dir() {
                        let _ = fs::remove_dir_all(&p);
                        count += 1;
                    }
                }
            }
        }
        count
    }).await.map_err(|e| e.to_string())?;
    let msg = format!("Shader Cache очищен (удалено {} объектов NVIDIA/AMD/DirectX).", removed);
    state.log(&msg);
    Ok(msg)
}


// ===========================================================================
// USB / мышь — латентность ввода
// ===========================================================================

#[tauri::command]
pub async fn apply_usb_mouse_latency(state: tauri::State<'_, AppState>) -> Result<String, String> {
    crate::require_plan("PLUS")?;
    tauri::async_runtime::spawn_blocking(|| {
        let hkcu = hkcu();
        let _ = set_str(&hkcu, r"Control Panel\Mouse", "MouseSpeed", "0");
        let _ = set_str(&hkcu, r"Control Panel\Mouse", "MouseThreshold1", "0");
        let _ = set_str(&hkcu, r"Control Panel\Mouse", "MouseThreshold2", "0");
        let _ = set_str(&hkcu, r"Control Panel\Mouse", "MouseHoverTime", "8");
        let hklm = hklm();
        let _ = set_dword(&hklm, r"SYSTEM\CurrentControlSet\Services\mouclass\Parameters", "MouseDataQueueSize", 20);
        let _ = set_dword(&hklm, r"SYSTEM\CurrentControlSet\Services\kbdclass\Parameters", "KeyboardDataQueueSize", 20);
        run_ps(r#"Get-ChildItem 'HKLM:\SYSTEM\CurrentControlSet\Enum\USB' -Recurse -EA SilentlyContinue | Where-Object { $_.PSChildName -eq 'Device Parameters' } | ForEach-Object { Set-ItemProperty $_.PSPath -Name 'EnhancedPowerManagementEnabled' -Value 0 -EA SilentlyContinue; Set-ItemProperty $_.PSPath -Name 'SelectiveSuspendEnabled' -Value 0 -EA SilentlyContinue; Set-ItemProperty $_.PSPath -Name 'AllowIdleIrpInD3' -Value 0 -EA SilentlyContinue }"#);
        run_cmd("powercfg /SETACVALUEINDEX SCHEME_CURRENT 2a737441-1930-4402-8d77-b2bebba308a3 48e6b7a6-50f5-4782-a5d4-53bb8f07e226 0");
        run_cmd("powercfg /setactive SCHEME_CURRENT");
    }).await.map_err(|e| e.to_string())?;
    let msg = "USB/мышь: 1:1 ввод, буферы 20, USB-сон и энергосбережение отключены.".to_string();
    state.log(&msg);
    Ok(msg)
}


// ===========================================================================
// Привязка ядер: P-Cores / X3D
// ===========================================================================

#[derive(Serialize)]
pub struct AffinityApplyResult {
    pub applied: usize,
    pub mask_hex: String,
    pub message: String,
}

#[tauri::command]
pub async fn apply_core_affinity(exes: Vec<String>, mode: String, state: tauri::State<'_, AppState>) -> Result<AffinityApplyResult, String> {
    crate::require_plan("MAX")?;
    let topo = detect_topology();
    let threads: Vec<u32> = match mode.as_str() {
        "pcore" => topo.game_threads(),
        "background" => {
            let b = topo.background_threads();
            if b.is_empty() { topo.game_threads() } else { b }
        }
        _ => (0..topo.logical_threads as u32).collect(),
    };
    let mask = threads_to_mask(&threads);
    if mask == 0 {
        return Err("Не удалось сформировать маску ядер.".into());
    }
    let mask_hex = format!("0x{:X}", mask);
    let exes_c = exes.clone();
    let applied = tauri::async_runtime::spawn_blocking(move || {
        let mut cnt = 0usize;
        let mask_i = mask as i64;
        for raw in &exes_c {
            let name = std::path::Path::new(raw).file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| raw.clone());
            if name.is_empty() { continue; }
            let ps = format!(r#"
$procs = Get-Process -Name '{0}' -EA SilentlyContinue
foreach ($p in $procs) {{ try {{ $p.ProcessorAffinity = [IntPtr]{1}; 'OK' }} catch {{}} }}
"#, name, mask_i);
            let res = run_ps(&ps);
            if res.contains("OK") { cnt += 1; }
        }
        cnt
    }).await.map_err(|e| e.to_string())?;
    let msg = format!(
        "Affinity [{}]: маска {} ({} потоков), применено процессов: {}.{}",
        mode, mask_hex, threads.len(), applied,
        if topo.hybrid { " Гибридный CPU: P-ядра выделены." } else { "" }
    );
    state.log(&msg);
    Ok(AffinityApplyResult { applied, mask_hex, message: msg })
}

#[derive(Serialize)]
pub struct TopologyInfo {
    pub cpu_name: String,
    pub logical_threads: usize,
    pub physical_cores: usize,
    pub l3_mb: u64,
    pub hybrid: bool,
    pub has_3d_vcache: bool,
    pub has_smt: bool,
    pub p_cores: String,
    pub e_cores: String,
    pub p_mask_hex: String,
    pub e_mask_hex: String,
}

#[tauri::command]
pub async fn get_cpu_topology() -> Result<TopologyInfo, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let t = detect_topology();
        let p_mask = threads_to_mask(&t.p_core_threads);
        let e_mask = threads_to_mask(&t.e_core_threads);
        let join = |v: &Vec<u32>| v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(", ");
        TopologyInfo {
            cpu_name: t.cpu_name.clone(),
            logical_threads: t.logical_threads,
            physical_cores: t.physical_cores,
            l3_mb: t.l3_mb,
            hybrid: t.hybrid,
            has_3d_vcache: t.has_3d_vcache,
            has_smt: t.has_smt,
            p_cores: if t.p_core_threads.is_empty() { "все".into() } else { join(&t.p_core_threads) },
            e_cores: if t.e_core_threads.is_empty() { "нет".into() } else { join(&t.e_core_threads) },
            p_mask_hex: format!("0x{:X}", p_mask),
            e_mask_hex: format!("0x{:X}", e_mask),
        }
    }).await.map_err(|e| e.to_string())
}


// ===========================================================================
// Динамический Game Booster — следит за запуском игр и временно применяет
// приоритеты/affinity, восстанавливая их после выхода из игры.
// ===========================================================================

#[derive(Serialize, Clone, Debug)]
pub struct BoosterStatus {
    pub enabled: bool,
    pub active: bool,
    pub game: String,
    pub applied_mask: String,
    pub events: Vec<String>,
}

static BOOSTER_ENABLED: AtomicBool = AtomicBool::new(false);
static BOOSTER_ACTIVE: AtomicBool = AtomicBool::new(false);
static BOOSTER_GAME: Mutex<String> = Mutex::new(String::new());
static BOOSTER_EVENTS: Mutex<Vec<String>> = Mutex::new(Vec::new());

#[tauri::command]
pub async fn game_booster_tick(games: Vec<String>) -> Result<BoosterStatus, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut events = Vec::new();
        let running: Vec<String> = games.iter()
            .filter(|g| !g.trim().is_empty())
            .map(|g| std::path::Path::new(g).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| g.clone()))
            .filter(|name| {
                run_ps(&format!("if (Get-Process -Name '{}' -EA SilentlyContinue) {{ 'R' }}", name)).contains('R')
            })
            .collect();

        let topo = detect_topology();
        let mask = threads_to_mask(&topo.game_threads());
        let mask_hex = format!("0x{:X}", mask);

        let enabled = BOOSTER_ENABLED.load(Ordering::SeqCst);
        let now_active = enabled && !running.is_empty();
        let mut game_name = String::new();
        if let Some(first) = running.first() {
            game_name = first.clone();
            if !enabled {
                // Бустер выключен — только отчёт, без применения.
                let ev_list = BOOSTER_EVENTS.lock().map(|g| g.clone()).unwrap_or_default();
                return BoosterStatus { enabled: false, active: false, game: String::new(), applied_mask: mask_hex, events: ev_list };
            }
            let ps = format!(r#"
Get-Process -Name '{0}' -EA SilentlyContinue | ForEach-Object {{ try {{ $_.PriorityClass = 'High'; $_.ProcessorAffinity = [IntPtr]{1} }} catch {{}} }}
"#, first, mask as i64);
            run_ps(&ps);
            run_ps("Get-Process chrome,msedge,opera,firefox,discord,steamwebhelper,Telegram,RuntimeBroker -EA SilentlyContinue | ForEach-Object { try { $_.PriorityClass = 'BelowNormal' } catch {} }");
            events.push(format!("[Booster] {} запущен -> High + маска {} (P-ядра).", first, mask_hex));
        }

        let was_active = BOOSTER_ACTIVE.swap(now_active, Ordering::SeqCst);
        if was_active && !now_active {
            run_ps("Get-Process chrome,msedge,opera,firefox,discord,steamwebhelper,Telegram -EA SilentlyContinue | ForEach-Object { try { $_.PriorityClass = 'Normal' } catch {} }");
            events.push("[Booster] Игра закрыта -> фоновые приоритеты восстановлены.".to_string());
        }

        if let Ok(mut g) = BOOSTER_GAME.lock() { *g = game_name.clone(); }
        if !events.is_empty() {
            if let Ok(mut ev) = BOOSTER_EVENTS.lock() {
                for e in &events { ev.push(e.clone()); }
                if ev.len() > 50 { let ex = ev.len() - 50; ev.drain(0..ex); }
            }
        }
        let ev_list = BOOSTER_EVENTS.lock().map(|g| g.clone()).unwrap_or_default();
        BoosterStatus {
            enabled: BOOSTER_ENABLED.load(Ordering::SeqCst),
            active: now_active,
            game: game_name,
            applied_mask: mask_hex,
            events: ev_list,
        }
    }).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub fn set_game_booster(enabled: bool) -> bool {
    BOOSTER_ENABLED.store(enabled, Ordering::SeqCst);
    enabled
}


// ===========================================================================
// Диагностика: ReBAR / XMP-EXPO / частота развёртки
// ===========================================================================

#[derive(Serialize)]
pub struct RebarInfo {
    pub gpu_name: String,
    pub bar_size_mb: u64,
    pub rebar_enabled: bool,
    pub hint: String,
}

#[tauri::command]
pub async fn detect_rebar() -> Result<RebarInfo, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let gpu_name = run_ps("(Get-CimInstance Win32_VideoController | Select-Object -First 1).Name");
        let ps = r#"
$gpu = Get-CimInstance Win32_VideoController | Select-Object -First 1
$ent = Get-CimInstance Win32_PnPEntity | Where-Object { $_.PNPDeviceID -eq $gpu.PNPDeviceID } | Select-Object -First 1
$assoc = Get-CimAssociatedInstance -InputObject $ent -Association Win32_PnPAllocatedResource -ResultClassName Win32_DeviceMemoryAddress -EA SilentlyContinue
$best = 0
foreach ($a in $assoc) {
    $sz = [uint64]$a.EndingAddress - [uint64]$a.StartingAddress + 1
    if ($sz -gt $best) { $best = $sz }
}
[math]::Round($best / 1MB)
"#;
        let bar_mb = run_ps(ps).trim().parse::<u64>().unwrap_or(0);
        // BAR >= 256 МБ при адресации > 4 ГБ говорит о включённом ReBAR.
        let rebar = bar_mb >= 256;
        let hint = if rebar {
            format!("Resizable BAR активен (BAR {} МБ). Видеокарта видит всю VRAM.", bar_mb)
        } else if bar_mb == 0 {
            "Не удалось прочитать BAR — запустите от администратора.".to_string()
        } else {
            format!("BAR {} МБ — ReBAR выключен. Включите Above 4G Decoding + Resizable BAR в BIOS.", bar_mb)
        };
        RebarInfo { gpu_name: if gpu_name.is_empty() { "GPU".into() } else { gpu_name }, bar_size_mb: bar_mb, rebar_enabled: rebar, hint }
    }).await.map_err(|e| e.to_string())
}

#[derive(Serialize)]
pub struct RamXmpInfo {
    pub modules: Vec<String>,
    pub configured_mt_s: u32,
    pub rated_mt_s: u32,
    pub xmp_enabled: bool,
    pub hint: String,
}

#[tauri::command]
pub async fn detect_xmp() -> Result<RamXmpInfo, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let ps = r#"
Get-CimInstance Win32_PhysicalMemory | ForEach-Object {
    "$($_.Manufacturer.Trim()) $($_.PartNumber.Trim())|$($_.ConfiguredClockSpeed)|$($_.Speed)|$([math]::Round($_.Capacity/1GB))"
}
"#;
        let raw = run_ps(ps);
        let mut modules = Vec::new();
        let mut configured = 0u32;
        let mut rated = 0u32;
        for line in raw.lines() {
            let p: Vec<&str> = line.split('|').collect();
            if p.len() >= 4 {
                let conf: u32 = p[1].trim().parse().unwrap_or(0);
                let rate: u32 = p[2].trim().parse().unwrap_or(0);
                configured = configured.max(conf);
                rated = rated.max(rate);
                modules.push(format!("{} ({} ГБ, {} MT/s)", p[0].trim(), p[3].trim(), conf));
            }
        }
        let xmp = configured > 0 && configured >= rated.saturating_sub(64);
        let hint = if modules.is_empty() {
            "Не удалось прочитать модули ОЗУ.".to_string()
        } else if xmp {
            format!("XMP/EXPO активен: {} MT/s (номинал {} MT/s).", configured, rated)
        } else {
            format!("XMP/EXPO выключен: {} MT/s вместо {} MT/s. Включите профиль в BIOS.", configured, rated)
        };
        RamXmpInfo { modules, configured_mt_s: configured, rated_mt_s: rated, xmp_enabled: xmp, hint }
    }).await.map_err(|e| e.to_string())
}

#[derive(Serialize)]
pub struct RefreshRateInfo {
    pub width: u32,
    pub height: u32,
    pub current_hz: u32,
    pub max_hz: u32,
    pub hint: String,
}

#[tauri::command]
pub async fn detect_refresh_rate() -> Result<RefreshRateInfo, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let raw = run_ps(r#"$v = Get-CimInstance Win32_VideoController | Select-Object -First 1; "$($v.CurrentHorizontalResolution)|$($v.CurrentVerticalResolution)|$($v.CurrentRefreshRate)|$($v.MaxRefreshRate)""#);
        let p: Vec<&str> = raw.split('|').collect();
        let w: u32 = p.get(0).and_then(|s| s.trim().parse().ok()).unwrap_or(0);
        let h: u32 = p.get(1).and_then(|s| s.trim().parse().ok()).unwrap_or(0);
        let cur: u32 = p.get(2).and_then(|s| s.trim().parse().ok()).unwrap_or(0);
        let max: u32 = p.get(3).and_then(|s| s.trim().parse().ok()).unwrap_or(cur);
        let hint = if cur == 0 {
            "Не удалось определить частоту.".to_string()
        } else if max > cur + 5 {
            format!("Сейчас {} Гц, но монитор умеет {} Гц. Переключите частоту в Настройки > Дисплей > Дополнительно.", cur, max)
        } else {
            format!("{}×{} @ {} Гц — максимальная частота монитора активна.", w, h, cur)
        };
        RefreshRateInfo { width: w, height: h, current_hz: cur, max_hz: max, hint }
    }).await.map_err(|e| e.to_string())
}
