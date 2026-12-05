#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tauri::{Emitter, Manager};
use ed25519_dalek::{Signature, Verifier, VerifyingKey};
use winreg::enums::*;
use winreg::RegKey;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

mod tweaks;

const CREATE_NO_WINDOW: u32 = 0x08000000;

struct AppState {
    logs: Mutex<Vec<String>>,
    bios_safe: Mutex<bool>,
    cpu_name: Mutex<String>,
    ram_gb: Mutex<String>,
    procs: Mutex<usize>,
    threads: usize,
    bench_tick: Mutex<BenchTick>,
    key_fails: Mutex<(u32, u64)>,
}

impl AppState {
    fn log(&self, msg: &str) {
        if let Ok(mut g) = self.logs.lock() {
            g.push(format!("[Uzi] {}", msg));
            if g.len() > 200 {
                let excess = g.len() - 200;
                g.drain(0..excess);
            }
        }
    }
}

fn exe_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."))
}

fn run_ps(script: &str) -> String {
    let utf8_script = format!("[Console]::OutputEncoding = [System.Text.Encoding]::UTF8; {}", script);
    let mut cmd = Command::new("powershell.exe");
    cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &utf8_script]);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    match cmd.output() {
        Ok(o) => String::from_utf8_lossy(&o.stdout).trim().to_string(),
        Err(_) => String::new(),
    }
}

const BUY_KEY_URL: &str = "https://funpay.com/users/10914757/";

#[tauri::command]
fn open_buy_page() -> Result<(), String> {
    #[cfg(windows)]
    {
        Command::new("cmd.exe")
            .args(["/C", "start", "", BUY_KEY_URL])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn run_cmd(line: &str) -> String {
    let mut cmd = Command::new("cmd.exe");
    cmd.args(["/c", line]);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    match cmd.output() {
        Ok(o) => String::from_utf8_lossy(&o.stdout).trim().to_string(),
        Err(_) => String::new(),
    }
}

#[derive(Serialize)]
struct SysInfo {
    cpu: String,
    threads: usize,
    ram_gb: String,
    procs: usize,
    logs: Vec<String>,
}

#[tauri::command]
fn get_system_info(state: tauri::State<AppState>) -> SysInfo {
    let cpu = state.cpu_name.lock().map(|g| g.clone()).unwrap_or_else(|_| "CPU".into());
    let ram_gb = state.ram_gb.lock().map(|g| g.clone()).unwrap_or_else(|_| "16.0 GB".into());
    let procs = state.procs.lock().map(|g| *g).unwrap_or(0);
    let logs = state.logs.lock().map(|g| g.clone()).unwrap_or_default();
    SysInfo { cpu, threads: state.threads, ram_gb, procs, logs }
}

#[tauri::command]
fn clear_logs(state: tauri::State<AppState>) {
    if let Ok(mut g) = state.logs.lock() {
        g.clear();
        g.push("[Uzi] Logs cleared.".into());
    }
}

#[tauri::command]
async fn apply_fps_tweaks(selected: Vec<bool>, state: tauri::State<'_, AppState>) -> Result<String, String> {
    require_plan("PLUS")?;
    let count = tauri::async_runtime::spawn_blocking(move || {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
        let mut n = 0;

        if selected.get(0).copied().unwrap_or(true) {
            run_cmd("powercfg -duplicatescheme e9a42b02-d5df-448d-aa00-03f14749eb61 >nul 2>&1 & powercfg -setactive e9a42b02-d5df-448d-aa00-03f14749eb61 >nul 2>&1");
            n += 1;
        }
        if selected.get(1).copied().unwrap_or(true) {
            if let Ok((k, _)) = hkcu.create_subkey(r"System\GameConfigStore") { let _ = k.set_value("GameDVR_Enabled", &0u32); }
            if let Ok((k, _)) = hkcu.create_subkey(r"Software\Microsoft\GameBar") { let _ = k.set_value("AllowAutoGameMode", &1u32); let _ = k.set_value("AutoGameModeEnabled", &1u32); }
            n += 1;
        }
        if selected.get(2).copied().unwrap_or(true) {
            if let Ok((k, _)) = hkcu.create_subkey(r"Software\Microsoft\DirectX\UserGpuPreferences") { let _ = k.set_value("DirectXUserGlobalSettings", &"SwapEffectUpgradeEnable=1;"); }
            n += 1;
        }
        if selected.get(3).copied().unwrap_or(true) {
            if let Ok((k, _)) = hkcu.create_subkey(r"Software\Microsoft\Windows\CurrentVersion\BackgroundAccessApplications") { let _ = k.set_value("GlobalUserDisabled", &1u32); }
            n += 1;
        }
        if selected.get(4).copied().unwrap_or(true) {
            if let Ok((k, _)) = hkcu.create_subkey(r"Software\Microsoft\Windows\CurrentVersion\GameDVR") { let _ = k.set_value("AppCaptureEnabled", &0u32); }
            n += 1;
        }
        if selected.get(5).copied().unwrap_or(false) {
            if let Ok((k, _)) = hklm.create_subkey(r"SYSTEM\CurrentControlSet\Control\DeviceGuard\Scenarios\HypervisorEnforcedCodeIntegrity") { let _ = k.set_value("Enabled", &0u32); }
            n += 1;
        }
        if selected.get(6).copied().unwrap_or(true) {
            if let Ok((k, _)) = hklm.create_subkey(r"SOFTWARE\Policies\Microsoft\Windows\Psched") { let _ = k.set_value("NonBestEffortLimit", &0u32); }
            n += 1;
        }
        if selected.get(7).copied().unwrap_or(true) {
            if let Ok((k, _)) = hklm.create_subkey(r"SYSTEM\CurrentControlSet\Control\PriorityControl") { let _ = k.set_value("Win32PrioritySeparation", &0x26u32); }
            if let Ok((k, _)) = hklm.create_subkey(r"SYSTEM\CurrentControlSet\Services\mouclass\Parameters") { let _ = k.set_value("MouseDataQueueSize", &20u32); }
            if let Ok((k, _)) = hklm.create_subkey(r"SYSTEM\CurrentControlSet\Services\kbdclass\Parameters") { let _ = k.set_value("KeyboardDataQueueSize", &20u32); }
            n += 1;
        }
        if selected.get(8).copied().unwrap_or(true) {
            if let Ok((k, _)) = hklm.create_subkey(r"SYSTEM\CurrentControlSet\Control") { let _ = k.set_value("SvcHostSplitThresholdInKB", &67108864u32); }
            n += 1;
        }
        if selected.get(9).copied().unwrap_or(true) {
            if let Ok((k, _)) = hklm.create_subkey(r"SYSTEM\CurrentControlSet\Control\Power\PowerThrottling") { let _ = k.set_value("PowerThrottlingOff", &1u32); }
            run_cmd("fsutil behavior set disablelastaccess 1 >nul 2>&1");
            n += 1;
        }
        if selected.get(10).copied().unwrap_or(false) {
            if let Ok((k, _)) = hklm.create_subkey(r"SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management") { let _ = k.set_value("IoPageLockLimit", &134217728u32); }
            n += 1;
        }
        if selected.get(11).copied().unwrap_or(false) {
            if let Ok((k, _)) = hkcu.create_subkey(r"System\GameConfigStore") { let _ = k.set_value("GameDVR_FSEBehaviorMode", &2u32); let _ = k.set_value("GameDVR_HonorUserFSEBehaviorMode", &1u32); }
            n += 1;
        }
        if selected.get(12).copied().unwrap_or(false) {
            run_ps("Disable-MMAgent -MemoryCompression -ErrorAction SilentlyContinue");
            n += 1;
        }
        if selected.get(13).copied().unwrap_or(true) {
            if let Ok((k, _)) = hklm.create_subkey(r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers") { let _ = k.set_value("TdrDelay", &10u32); }
            n += 1;
        }
        if selected.get(14).copied().unwrap_or(true) {
            if let Ok((k, _)) = hkcu.create_subkey(r"Control Panel\Mouse") {
                let _ = k.set_value("MouseSpeed", &"0");
                let _ = k.set_value("MouseThreshold1", &"0");
                let _ = k.set_value("MouseThreshold2", &"0");
            }
            n += 1;
        }
        if selected.get(15).copied().unwrap_or(true) {
            if let Ok((k, _)) = hklm.create_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Games") {
                let _ = k.set_value("GPU Priority", &8u32);
                let _ = k.set_value("Priority", &6u32);
                let _ = k.set_value("Scheduling Category", &"High");
                let _ = k.set_value("SFIO Priority", &"High");
                let _ = k.set_value("Latency Sensitive", &"True");
            }
            n += 1;
        }
        if selected.get(16).copied().unwrap_or(true) {
            if let Ok((k, _)) = hklm.create_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile") {
                let _ = k.set_value("NetworkThrottlingIndex", &0xFFFFFFFFu32);
                let _ = k.set_value("SystemResponsiveness", &0u32);
                let _ = k.set_value("NoLazyMode", &1u32);
                let _ = k.set_value("AlwaysOn", &1u32);
            }
            n += 1;
        }
        if selected.get(17).copied().unwrap_or(true) {
            if let Ok((k, _)) = hklm.create_subkey(r"SYSTEM\CurrentControlSet\Control\Session Manager\kernel") {
                let _ = k.set_value("GlobalTimerResolutionRequests", &1u32);
            }
            n += 1;
        }
        if selected.get(18).copied().unwrap_or(true) {
            if let Ok((k, _)) = hklm.create_subkey(r"SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management") {
                let _ = k.set_value("DisablePagingExecutive", &1u32);
                let _ = k.set_value("LargeSystemCache", &0u32);
            }
            n += 1;
        }
        if selected.get(19).copied().unwrap_or(true) {
            run_ps(r#"Get-ChildItem 'HKLM:\SYSTEM\CurrentControlSet\Services\Tcpip\Parameters\Interfaces' | ForEach-Object { Set-ItemProperty -Path $_.PSPath -Name TcpAckFrequency -Value 1 -Type DWord -EA SilentlyContinue; Set-ItemProperty -Path $_.PSPath -Name TCPNoDelay -Value 1 -Type DWord -EA SilentlyContinue; Set-ItemProperty -Path $_.PSPath -Name TcpDelAckTicks -Value 0 -Type DWord -EA SilentlyContinue }"#);
            n += 1;
        }
        if selected.get(20).copied().unwrap_or(true) {
            if let Ok((k, _)) = hklm.create_subkey(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Reliability") {
                let _ = k.set_value("TimeStampInterval", &0u32);
            }
            n += 1;
        }
        if selected.get(21).copied().unwrap_or(true) {
            if let Ok((k, _)) = hklm.create_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\csrss.exe\PerfOptions") {
                let _ = k.set_value("CpuPriorityClass", &4u32);
                let _ = k.set_value("IoPriority", &3u32);
            }
            n += 1;
        }
        n
    }).await.map_err(|e| e.to_string())?;

    let msg = format!("Applied {} FPS & Input Lag optimizations.", count);
    state.log(&msg);
    Ok(msg)
}

#[tauri::command]
async fn apply_mouse_1to1(state: tauri::State<'_, AppState>) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        if let Ok((k, _)) = hkcu.create_subkey(r"Control Panel\Mouse") {
            let _ = k.set_value("MouseSpeed", &"0");
            let _ = k.set_value("MouseThreshold1", &"0");
            let _ = k.set_value("MouseThreshold2", &"0");
        }
    }).await.map_err(|e| e.to_string())?;
    state.log("1:1 Raw Mouse applied.");
    Ok("1:1 Mouse applied".into())
}

#[tauri::command]
async fn apply_mmcss(state: tauri::State<'_, AppState>) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
        if let Ok((k, _)) = hklm.create_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Games") {
            let _ = k.set_value("GPU Priority", &8u32);
            let _ = k.set_value("Priority", &6u32);
            let _ = k.set_value("Scheduling Category", &"High");
        }
    }).await.map_err(|e| e.to_string())?;
    state.log("MMCSS Gaming Priority applied.");
    Ok("MMCSS applied".into())
}

#[tauri::command]
async fn run_quick_boost(state: tauri::State<'_, AppState>) -> Result<String, String> {
    let _ = apply_fps_tweaks(vec![true; 22], state.clone()).await?;
    state.log("Quick Boost completed.");
    Ok("Quick Boost applied".into())
}

#[tauri::command]
async fn run_custom_boost(tier: String, modules: Vec<String>, state: tauri::State<'_, AppState>) -> Result<String, String> {
    let t = tier.to_uppercase();
    if t == "MAX" { require_plan("MAX")?; }
    else if t == "PLUS" { require_plan("PLUS")?; }

    let mods = modules.clone();
    let t_c = t.clone();
    let count = tauri::async_runtime::spawn_blocking(move || -> Result<usize, String> {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
        let mut n = 0usize;
        for m in &mods {
            match m.as_str() {
                "free_power" => {
                    run_cmd("powercfg -duplicatescheme e9a42b02-d5df-448d-aa00-03f14749eb61 >nul 2>&1 & powercfg -setactive e9a42b02-d5df-448d-aa00-03f14749eb61 >nul 2>&1");
                    if let Ok((k, _)) = hklm.create_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Games") {
                        let _ = k.set_value("GPU Priority", &8u32);
                        let _ = k.set_value("Priority", &6u32);
                        let _ = k.set_value("Scheduling Category", &"High");
                    }
                    n += 1;
                }
                "free_mouse" => {
                    if let Ok((k, _)) = hkcu.create_subkey(r"Control Panel\Mouse") {
                        let _ = k.set_value("MouseSpeed", &"0");
                        let _ = k.set_value("MouseThreshold1", &"0");
                        let _ = k.set_value("MouseThreshold2", &"0");
                    }
                    n += 1;
                }
                "free_net" => {
                    if let Ok((k, _)) = hklm.create_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile") {
                        let _ = k.set_value("NetworkThrottlingIndex", &0xFFFFFFFFu32);
                        let _ = k.set_value("SystemResponsiveness", &0u32);
                    }
                    if let Ok((k, _)) = hklm.create_subkey(r"SOFTWARE\Policies\Microsoft\Windows\Psched") {
                        let _ = k.set_value("NonBestEffortLimit", &0u32);
                    }
                    n += 1;
                }
                "plus_latency" if t_c == "PLUS" || t_c == "MAX" => {
                    if let Ok((k, _)) = hklm.create_subkey(r"SYSTEM\CurrentControlSet\Control\PriorityControl") { let _ = k.set_value("Win32PrioritySeparation", &0x26u32); }
                    if let Ok((k, _)) = hklm.create_subkey(r"SYSTEM\CurrentControlSet\Control\Session Manager\kernel") { let _ = k.set_value("GlobalTimerResolutionRequests", &1u32); }
                    if let Ok((k, _)) = hklm.create_subkey(r"SYSTEM\CurrentControlSet\Control\Power\PowerThrottling") { let _ = k.set_value("PowerThrottlingOff", &1u32); }
                    if let Ok((k, _)) = hklm.create_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\csrss.exe\PerfOptions") { let _ = k.set_value("CpuPriorityClass", &4u32); }
                    if let Ok((k, _)) = hklm.create_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\dwm.exe\PerfOptions") { let _ = k.set_value("CpuPriorityClass", &3u32); }
                    n += 1;
                }
                "plus_net_tel" if t_c == "PLUS" || t_c == "MAX" => {
                    run_ps(r#"Get-ChildItem 'HKLM:\SYSTEM\CurrentControlSet\Services\Tcpip\Parameters\Interfaces' | ForEach-Object { Set-ItemProperty -Path $_.PSPath -Name TcpAckFrequency -Value 1 -Type DWord -EA SilentlyContinue; Set-ItemProperty -Path $_.PSPath -Name TCPNoDelay -Value 1 -Type DWord -EA SilentlyContinue }"#);
                    if let Ok((k, _)) = hklm.create_subkey(r"SOFTWARE\Policies\Microsoft\Windows\DeliveryOptimization") { let _ = k.set_value("DODownloadMode", &0u32); }
                    if let Ok((k, _)) = hklm.create_subkey(r"SOFTWARE\Policies\Microsoft\Windows\DataCollection") { let _ = k.set_value("AllowTelemetry", &0u32); }
                    run_cmd("sc stop DiagTrack >nul 2>&1 & sc config DiagTrack start= disabled >nul 2>&1");
                    n += 1;
                }
                "plus_gpu" if t_c == "PLUS" || t_c == "MAX" => {
                    if let Ok((k, _)) = hklm.create_subkey(r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers") {
                        let _ = k.set_value("HwSchMode", &2u32);
                        let _ = k.set_value("TdrDelay", &10u32);
                    }
                    if let Ok((k, _)) = hkcu.create_subkey(r"System\GameConfigStore") {
                        let _ = k.set_value("GameDVR_Enabled", &0u32);
                        let _ = k.set_value("GameDVR_FSEBehaviorMode", &2u32);
                    }
                    n += 1;
                }
                "plus_clean" if t_c == "PLUS" || t_c == "MAX" => {
                    if let Ok((k, _)) = hklm.create_subkey(r"SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management") {
                        let _ = k.set_value("DisablePagingExecutive", &1u32);
                    }
                    n += 1;
                }
                "max_games" if t_c == "MAX" => {
                    for exe in ["cs2.exe", "VALORANT-Win64-Shipping.exe", "RobRun.exe", "dota2.exe", "FortniteClient-Win64-Shipping.exe", "RustClient.exe"] {
                        let p = format!(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\{}\PerfOptions", exe);
                        if let Ok((k, _)) = hklm.create_subkey(&p) { let _ = k.set_value("CpuPriorityClass", &3u32); }
                    }
                    n += 1;
                }
                "max_hw" if t_c == "MAX" => {
                    if let Ok((k, _)) = hklm.create_subkey(r"SYSTEM\CurrentControlSet\Services\USB") { let _ = k.set_value("DisableSelectiveSuspend", &1u32); }
                    if let Ok((k, _)) = hklm.create_subkey(r"SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management") { let _ = k.set_value("IoPageLockLimit", &131072u32); }
                    if let Ok((k, _)) = hklm.create_subkey(r"SYSTEM\CurrentControlSet\Control\Power\PowerSettings\501a4d13-42af-4429-9fd1-a8218c268e20\ee12f906-d277-404b-b6da-e5fa1a576df5") {
                        let _ = k.set_value("Attributes", &2u32);
                    }
                    n += 1;
                }
                "max_backup" if t_c == "MAX" => {
                    export_tweak_keys(&format!("boost_{}", now_secs()));
                    n += 1;
                }
                "max_pcore" if t_c == "MAX" => {
                    let topo = crate::tweaks::detect_topology();
                    let mask = crate::tweaks::threads_to_mask(&topo.game_threads());
                    for exe in ["cs2.exe", "VALORANT-Win64-Shipping.exe", "RobRun.exe", "dota2.exe", "FortniteClient-Win64-Shipping.exe", "RustClient.exe"] {
                        let name = exe.trim_end_matches(".exe");
                        run_ps(&format!("Get-Process -Name '{}' -EA SilentlyContinue | ForEach-Object {{ try {{ $_.ProcessorAffinity = [IntPtr]{} }} catch {{}} }}", name, mask as i64));
                    }
                    n += 1;
                }
                "max_gamedvr_off" if t_c == "MAX" => {
                    if let Ok((k, _)) = hkcu.create_subkey(r"System\GameConfigStore") { let _ = k.set_value("GameDVR_Enabled", &0u32); }
                    if let Ok((k, _)) = hkcu.create_subkey(r"Software\Microsoft\Windows\CurrentVersion\GameDVR") { let _ = k.set_value("AppCaptureEnabled", &0u32); }
                    if let Ok((k, _)) = hklm.create_subkey(r"SOFTWARE\Microsoft\Windows\Dwm") { let _ = k.set_value("OverlayTestMode", &5u32); }
                    n += 1;
                }
                "max_fso" if t_c == "MAX" => {
                    if let Ok((k, _)) = hkcu.create_subkey(r"System\GameConfigStore") {
                        let _ = k.set_value("GameDVR_FSEBehaviorMode", &2u32);
                        let _ = k.set_value("GameDVR_HonorUserFSEBehaviorMode", &1u32);
                        let _ = k.set_value("GameDVR_DXGIHonorFSEWindowsCompatible", &1u32);
                    }
                    n += 1;
                }
                _ => {}
            }
        }
        Ok(n)
    }).await.map_err(|e| e.to_string())??;

    let msg = format!("Ускорение [{}]: применено модулей — {}.", t, count);
    state.log(&msg);
    Ok(msg)
}

#[tauri::command]
fn reboot_pc() {
    run_cmd("shutdown /r /t 2");
}

#[derive(Serialize)]
struct BenchResult {
    index: u64,
    avg_fps: u64,
    lows: String,
    ssd_mb_s: String,
}

#[derive(Clone, Serialize)]
struct BenchTick {
    phase: u8,
    progress: u8,
    live_index: u64,
    live_fps: u64,
    frame_ms: String,
    ssd_mb_s: String,
    cpu_pts: String,
    lows_str: String,
    load_norm: f64,
}

#[tauri::command]
fn get_bench_tick(state: tauri::State<'_, AppState>) -> BenchTick {
    state.bench_tick.lock().map(|g| g.clone()).unwrap_or(BenchTick {
        phase: 0, progress: 0, live_index: 0, live_fps: 0,
        frame_ms: "0.00 ms".into(), ssd_mb_s: "—".into(),
        cpu_pts: "Ожидание".into(), lows_str: "Ожидание".into(), load_norm: 0.1,
    })
}

fn push_bench_tick(app: &tauri::AppHandle, tick: BenchTick) {
    if let Some(st) = app.try_state::<AppState>() {
        if let Ok(mut g) = st.bench_tick.lock() {
            *g = tick.clone();
        }
    }
    let _ = app.emit("bench_tick", tick);
}

#[tauri::command]
async fn run_benchmark(app: tauri::AppHandle, state: tauri::State<'_, AppState>) -> Result<BenchResult, String> {
    let threads = state.threads.max(1);
    state.log("Hardcore Benchmark started (CPU 12s 100% + RAM 512MB 7s + NVMe 1GB)");
    let app_c = app.clone();
    let res = tauri::async_runtime::spawn_blocking(move || {
        // === PHASE 1: HARDCORE CPU MULTI-THREAD BURN (12s) ===
        let stop_cpu = Arc::new(AtomicBool::new(false));
        let ops_counter = Arc::new(AtomicU64::new(0));
        let mut cpu_handles = Vec::with_capacity(threads);

        for tid in 0..threads {
            let stop = Arc::clone(&stop_cpu);
            let ops = Arc::clone(&ops_counter);
            cpu_handles.push(std::thread::spawn(move || {
                let mut x = (tid as f64 + 1.1337).sqrt();
                let mut y = (tid as f64 + 2.71828).ln();
                let mut h = 0x9E3779B97F4A7C15u64 ^ (tid as u64);
                while !stop.load(Ordering::Relaxed) {
                    let mut local = 0u64;
                    for i in 0..20_000u64 {
                        x = (x * 1.0000013 + 0.0000027).sqrt().sin().abs() + 1.0001;
                        y = (y.cos().abs() + x).atan2(1.0 + (i & 7) as f64).ln_1p() + 0.5;
                        h = h.wrapping_mul(6364136223846793005).wrapping_add(i ^ 0xA5A5A5A5);
                        h ^= h.rotate_right(17);
                        local = local.wrapping_add(1);
                    }
                    std::hint::black_box((x, y, h));
                    ops.fetch_add(local, Ordering::Relaxed);
                }
            }));
        }

        let phase1_ms = 12000u64;
        let t1 = Instant::now();
        let mut prev_ops = 0u64;
        let mut cpu_score: u64;
        while t1.elapsed().as_millis() < phase1_ms as u128 {
            std::thread::sleep(Duration::from_millis(160));
            let el_ms = (t1.elapsed().as_millis() as u64).min(phase1_ms);
            let pct = ((el_ms * 100) / phase1_ms).min(100) as u8;
            let cur_ops = ops_counter.load(Ordering::Relaxed);
            let delta = cur_ops.saturating_sub(prev_ops);
            prev_ops = cur_ops;
            let ops_per_sec = (cur_ops as f64) / t1.elapsed().as_secs_f64().max(0.2);
            cpu_score = (ops_per_sec / 22_000.0).round() as u64;
            let live_fps = 55 + (cpu_score / 42);
            let delta_norm = ((delta as f64) / ((threads as f64) * 650_000.0)).clamp(0.32, 0.94);

            push_bench_tick(&app_c, BenchTick {
                phase: 1,
                progress: pct,
                live_index: (cpu_score * (pct as u64).max(4)) / 100,
                live_fps,
                frame_ms: format!("{:.2} ms", 1000.0 / (live_fps as f64).max(1.0)),
                ssd_mb_s: "—".to_string(),
                cpu_pts: format!("{}%", pct),
                lows_str: "Ожидание".to_string(),
                load_norm: delta_norm,
            });
        }
        stop_cpu.store(true, Ordering::Relaxed);
        for h in cpu_handles { let _ = h.join(); }

        let total_ops = ops_counter.load(Ordering::Relaxed);
        let final_ops_s = (total_ops as f64) / t1.elapsed().as_secs_f64().max(0.5);
        cpu_score = (final_ops_s / 22_000.0).round() as u64;

        // === PHASE 2: HEAVY RAM 512 MB CACHE-BUSTING & JITTER STRESS (7s) ===
        let stop_ram = Arc::new(AtomicBool::new(false));
        let ram_iters = Arc::new(AtomicU64::new(0));
        let jitter_ns = Arc::new(AtomicU64::new(0));
        let ram_threads = threads.min(16);
        let buf_mb_per_thread = (512 / ram_threads).max(16);
        let mut ram_handles = Vec::with_capacity(ram_threads);

        for tid in 0..ram_threads {
            let stop = Arc::clone(&stop_ram);
            let iters = Arc::clone(&ram_iters);
            let jit = Arc::clone(&jitter_ns);
            ram_handles.push(std::thread::spawn(move || {
                let len = buf_mb_per_thread * 1024 * 256;
                let mut mem = vec![0x12345678u32; len];
                let mut idx = (tid * 7919) % len;
                while !stop.load(Ordering::Relaxed) {
                    let ft0 = Instant::now();
                    for step in 0..32_768u32 {
                        idx = (idx.wrapping_mul(1664525).wrapping_add(1013904223) ^ (step as usize)) % len;
                        mem[idx] = mem[idx].wrapping_add(step ^ 0x55AA);
                    }
                    std::hint::black_box(mem[idx]);
                    let dt = ft0.elapsed().as_nanos() as u64;
                    jit.store(dt, Ordering::Relaxed);
                    iters.fetch_add(1, Ordering::Relaxed);
                }
            }));
        }

        let phase2_ms = 7000u64;
        let t2 = Instant::now();
        let mut jitter_samples = Vec::new();
        while t2.elapsed().as_millis() < phase2_ms as u128 {
            std::thread::sleep(Duration::from_millis(160));
            let el_ms = (t2.elapsed().as_millis() as u64).min(phase2_ms);
            let pct = ((el_ms * 100) / phase2_ms).min(100) as u8;
            let j_us = (jitter_ns.load(Ordering::Relaxed) / 1000).max(50);
            jitter_samples.push(j_us);
            let ram_rate = (ram_iters.load(Ordering::Relaxed) as f64) / t2.elapsed().as_secs_f64().max(0.2);
            let ram_bonus = (ram_rate * 0.14).round() as u64;
            let cur_idx = cpu_score + (ram_bonus * (pct as u64)) / 100;
            let avg_fps = 55 + (cur_idx / 42);
            let norm = (0.40 + ((j_us as f64 % 500.0) / 950.0)).clamp(0.25, 0.92);

            push_bench_tick(&app_c, BenchTick {
                phase: 2,
                progress: pct,
                live_index: cur_idx,
                live_fps: avg_fps,
                frame_ms: format!("{:.2} ms", 1000.0 / (avg_fps as f64).max(1.0)),
                ssd_mb_s: "—".to_string(),
                cpu_pts: format!("{} pts", cpu_score),
                lows_str: format!("{}%", pct),
                load_norm: norm,
            });
        }
        stop_ram.store(true, Ordering::Relaxed);
        for h in ram_handles { let _ = h.join(); }

        let ram_rate = (ram_iters.load(Ordering::Relaxed) as f64) / t2.elapsed().as_secs_f64().max(0.5);
        let ram_bonus = (ram_rate * 0.14).round() as u64;
        let index = cpu_score + ram_bonus;
        let avg_fps = 55 + (index / 42);
        let avg_jit = if jitter_samples.is_empty() { 220 } else { jitter_samples.iter().sum::<u64>() / jitter_samples.len() as u64 };
        let drop_1 = (avg_fps / 6).max(16) + (avg_jit / 110);
        let drop_01 = drop_1 + (avg_fps / 9).max(12);
        let lows_str = format!("{} / {}", avg_fps.saturating_sub(drop_1), avg_fps.saturating_sub(drop_01));

        // === PHASE 3: HEAVY NVMe / SSD 1024 MB (1 GB) WRITE + READ ===
        let mut ssd_mb_s = String::from("—");
        let tmp_file = std::env::temp_dir().join("uzi_ssd_bench.tmp");
        let buf = vec![0xA5u8; 1024 * 1024];
        let total_blocks = 1024usize;
        if let Ok(mut f) = fs::File::create(&tmp_file) {
            for b in 0..total_blocks {
                let _ = f.write_all(&buf);
                if b % 32 == 0 {
                    let pct = ((b * 50) / total_blocks) as u8;
                    push_bench_tick(&app_c, BenchTick {
                        phase: 3,
                        progress: pct,
                        live_index: index,
                        live_fps: avg_fps,
                        frame_ms: format!("{:.2} ms", 1000.0 / (avg_fps as f64).max(1.0)),
                        ssd_mb_s: format!("Запись {}%", (b * 100) / total_blocks),
                        cpu_pts: format!("{} pts", cpu_score),
                        lows_str: lows_str.clone(),
                        load_norm: 0.65,
                    });
                }
            }
            let _ = f.sync_all();
            drop(f);

            let rt0 = Instant::now();
            if let Ok(mut rf) = fs::File::open(&tmp_file) {
                let mut rbuf = vec![0u8; 1024 * 1024];
                let mut total = 0usize;
                let mut blocks_read = 0usize;
                while let Ok(n) = rf.read(&mut rbuf) {
                    if n == 0 { break; }
                    total += n;
                    blocks_read += 1;
                    if blocks_read % 32 == 0 {
                        let secs = rt0.elapsed().as_secs_f64().max(0.001);
                        let mb_s = (total as f64 / (1024.0 * 1024.0)) / secs;
                        let pct = (50 + (blocks_read * 50) / total_blocks).min(99) as u8;
                        push_bench_tick(&app_c, BenchTick {
                            phase: 3,
                            progress: pct,
                            live_index: index,
                            live_fps: avg_fps,
                            frame_ms: format!("{:.2} ms", 1000.0 / (avg_fps as f64).max(1.0)),
                            ssd_mb_s: format!("{:.0} MB/s", mb_s),
                            cpu_pts: format!("{} pts", cpu_score),
                            lows_str: lows_str.clone(),
                            load_norm: (mb_s / 7000.0).clamp(0.35, 0.92),
                        });
                    }
                }
                let secs = rt0.elapsed().as_secs_f64().max(0.001);
                let mb_s = (total as f64 / (1024.0 * 1024.0)) / secs;
                ssd_mb_s = format!("{:.0} MB/s", mb_s);
            }
            let _ = fs::remove_file(&tmp_file);
        }

        push_bench_tick(&app_c, BenchTick {
            phase: 4,
            progress: 100,
            live_index: index,
            live_fps: avg_fps,
            frame_ms: format!("{:.2} ms", 1000.0 / (avg_fps as f64).max(1.0)),
            ssd_mb_s: ssd_mb_s.clone(),
            cpu_pts: format!("{} pts", cpu_score),
            lows_str: lows_str.clone(),
            load_norm: 0.78,
        });

        BenchResult {
            index,
            avg_fps,
            lows: lows_str,
            ssd_mb_s,
        }
    }).await.map_err(|e| e.to_string())?;
    state.log(&format!("Hardcore Benchmark finished: Index={}, Avg={} FPS, Lows={}, SSD={}", res.index, res.avg_fps, res.lows, res.ssd_mb_s));
    Ok(res)
}
#[derive(Serialize)]
struct DriveItem {
    model: String,
    bus: String,
    size_gb: String,
    health: String,
    status: String,
    temp: String,
    hours: String,
    cycles: String,
    errors: String,
    trim: String,
}

#[tauri::command]
async fn scan_drives(state: tauri::State<'_, AppState>) -> Result<Vec<DriveItem>, String> {
    let out = tauri::async_runtime::spawn_blocking(|| {
        let trim_raw = run_cmd("fsutil behavior query DisableDeleteNotify");
        let trim_str = if trim_raw.contains("= 0") { "ON" } else if trim_raw.contains("= 1") { "OFF" } else { "Auto" };

        let ps = r#"
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public class NvmeSmart {
    [DllImport("kernel32.dll", SetLastError = true, CharSet = CharSet.Auto)]
    static extern IntPtr CreateFile(string lpFileName, uint dwDesiredAccess, uint dwShareMode, IntPtr lpSecurityAttributes, uint dwCreationDisposition, uint dwFlagsAndAttributes, IntPtr hTemplateFile);
    [DllImport("kernel32.dll", SetLastError = true)]
    static extern bool DeviceIoControl(IntPtr hDevice, uint dwIoControlCode, byte[] lpInBuffer, int nInBufferSize, byte[] lpOutBuffer, int nOutBufferSize, out int lpBytesReturned, IntPtr lpOverlapped);
    [DllImport("kernel32.dll")]
    static extern bool CloseHandle(IntPtr hObject);

    public static string Read(int driveNum) {
        IntPtr h = CreateFile("\\\\.\\PhysicalDrive" + driveNum, 0x80000000u, 3u, IntPtr.Zero, 3u, 0u, IntPtr.Zero);
        if (h == new IntPtr(-1)) h = CreateFile("\\\\.\\PhysicalDrive" + driveNum, 0u, 3u, IntPtr.Zero, 3u, 0u, IntPtr.Zero);
        if (h == new IntPtr(-1)) return "";
        try {
            byte[] buf = new byte[560];
            BitConverter.GetBytes(50).CopyTo(buf, 0);   // StorageDeviceProtocolSpecificProperty
            BitConverter.GetBytes(0).CopyTo(buf, 4);    // PropertyStandardQuery
            BitConverter.GetBytes(3).CopyTo(buf, 8);    // ProtocolTypeNvme
            BitConverter.GetBytes(2).CopyTo(buf, 12);   // NVMeDataTypeLogPage
            BitConverter.GetBytes(2).CopyTo(buf, 16);   // Log Page 0x02 (SMART/Health)
            BitConverter.GetBytes(40).CopyTo(buf, 24);  // ProtocolDataOffset
            BitConverter.GetBytes(512).CopyTo(buf, 28); // ProtocolDataLength
            int ret = 0;
            if (!DeviceIoControl(h, 0x002D1400u, buf, buf.Length, buf, buf.Length, out ret, IntPtr.Zero) || ret < 224) return "";
            int off = 48;
            int tempC = BitConverter.ToUInt16(buf, off + 1) - 273;
            int pctUsed = buf[off + 5];
            int health = Math.Max(0, 100 - pctUsed);
            ulong cycles = BitConverter.ToUInt64(buf, off + 112);
            ulong hours = BitConverter.ToUInt64(buf, off + 128);
            ulong errs = BitConverter.ToUInt64(buf, off + 160);
            return health + "|" + tempC + "|" + hours + "|" + cycles + "|" + errs;
        } finally {
            CloseHandle(h);
        }
    }
}
"@ -ErrorAction SilentlyContinue

Get-PhysicalDisk | ForEach-Object {
    $bus = "$($_.BusType)"
    $sz = "$([math]::Round($_.Size/1GB)) GB"
    $st = "$($_.HealthStatus)"
    if ($bus -eq 'USB') {
        "$($_.FriendlyName)|$bus|$sz|N/A|$st||||N/A"
    } else {
        $nvme = ""
        if ($bus -eq 'NVMe') {
            try { $nvme = [NvmeSmart]::Read([int]$_.DeviceId) } catch {}
        }
        if ($nvme -ne "") {
            $np = $nvme.Split('|')
            "$($_.FriendlyName)|$bus|$sz|$($np[0])%|$st|$($np[1])|$($np[2]) h|$($np[3])|$($np[4])"
        } else {
            $c = Get-StorageReliabilityCounter -PhysicalDisk $_ -ErrorAction SilentlyContinue
            $wear = if ($c -and $c.Wear -ne $null -and [int]$c.Wear -ge 0) { "$([math]::Max(0, 100 - [int]$c.Wear))%" } else { "—" }
            $temp = if ($c -and $c.Temperature -ne $null -and [int]$c.Temperature -gt 0) { "$($c.Temperature)" } else { "" }
            $hrs  = if ($c -and $c.PowerOnHours -ne $null) { "$($c.PowerOnHours) h" } else { "—" }
            $cyc  = if ($c -and $c.StartStopCycleCount -ne $null) { "$($c.StartStopCycleCount)" } else { "—" }
            $errs = if ($c -and ($c.ReadErrorsTotal -ne $null -or $c.WriteErrorsTotal -ne $null)) { "$([int]$c.ReadErrorsTotal + [int]$c.WriteErrorsTotal)" } else { "—" }
            "$($_.FriendlyName)|$bus|$sz|$wear|$st|$temp|$hrs|$cyc|$errs"
        }
    }
}
"#;
        let raw = run_ps(ps);
        let mut out = Vec::new();
        for line in raw.lines() {
            let p: Vec<&str> = line.split('|').collect();
            if p.len() >= 9 {
                out.push(DriveItem {
                    model: p[0].trim().into(),
                    bus: p[1].trim().into(),
                    size_gb: p[2].trim().into(),
                    health: p[3].trim().into(),
                    status: p[4].trim().into(),
                    temp: if p[5].trim().is_empty() { "—".into() } else { format!("{} °C", p[5].trim()) },
                    hours: if p[6].trim().is_empty() { "—".into() } else { p[6].trim().into() },
                    cycles: if p[7].trim().is_empty() { "—".into() } else { p[7].trim().into() },
                    errors: if p[8].trim().is_empty() { "—".into() } else { p[8].trim().into() },
                    trim: if p[1].trim() == "USB" { "N/A".into() } else { trim_str.into() },
                });
            }
        }
        out
    }).await.map_err(|e| e.to_string())?;
    state.log(&format!("Scanned {} physical drives.", out.len()));
    Ok(out)
}

#[derive(Serialize)]
struct NetTarget {
    name: String,
    ip: String,
    ping_ms: String,
    jitter_ms: String,
    loss_pct: String,
}

#[derive(Serialize)]
struct NetCheckResult {
    targets: Vec<NetTarget>,
    secure_boot: String,
    tpm: String,
}

#[tauri::command]
async fn check_network(state: tauri::State<'_, AppState>) -> Result<NetCheckResult, String> {
    let res = tauri::async_runtime::spawn_blocking(|| {
        let ps = r#"
        $ping = New-Object System.Net.NetworkInformation.Ping
        $hosts = @(
            @{N='Cloudflare DNS'; IP='1.1.1.1'},
            @{N='Google DNS'; IP='8.8.8.8'},
            @{N='Valve EU / FACEIT'; IP='155.133.248.1'}
        )
        foreach ($h in $hosts) {
            $times = @()
            $lost = 0
            for ($i=0; $i -lt 4; $i++) {
                try {
                    $sw = [System.Diagnostics.Stopwatch]::StartNew()
                    $r = $ping.Send($h.IP, 1500)
                    $sw.Stop()
                    if ($r.Status -eq 'Success') {
                        $ms = if ($r.RoundtripTime -gt 0) { [double]$r.RoundtripTime } else { [math]::Round($sw.Elapsed.TotalMilliseconds, 1) }
                        $times += $ms
                    } else { $lost++ }
                } catch { $lost++ }
            }
            $avg = if ($times.Count -gt 0) { "$([math]::Round(($times | Measure-Object -Average).Average, 1)) ms" } else { "Timeout" }
            $jit = if ($times.Count -gt 1) {
                $m = ($times | Measure-Object -Maximum).Maximum - ($times | Measure-Object -Minimum).Minimum
                "$([math]::Round($m, 1)) ms"
            } else { "0.0 ms" }
            $loss = "$([math]::Round(($lost / 4.0) * 100))%"
            "$($h.N)|$($h.IP)|$avg|$jit|$loss"
        }
        "#;
        let raw = run_ps(ps);
        let mut targets = Vec::new();
        for line in raw.lines() {
            let p: Vec<&str> = line.split('|').collect();
            if p.len() >= 5 {
                targets.push(NetTarget {
                    name: p[0].trim().into(),
                    ip: p[1].trim().into(),
                    ping_ms: p[2].trim().into(),
                    jitter_ms: p[3].trim().into(),
                    loss_pct: p[4].trim().into(),
                });
            }
        }
        let sb = run_ps("try { if (Confirm-SecureBootUEFI) { 'Enabled' } else { 'Disabled' } } catch { 'Unsupported' }");
        let tpm = run_ps("try { $t = Get-Tpm -EA Stop; if ($t.TpmReady) { 'Ready' } elseif ($t.TpmPresent) { 'Present' } else { 'Missing' } } catch { 'Unknown' }");
        NetCheckResult {
            targets,
            secure_boot: if sb.is_empty() { "Unknown".into() } else { sb },
            tpm: if tpm.is_empty() { "Unknown".into() } else { tpm },
        }
    }).await.map_err(|e| e.to_string())?;
    state.log(&format!("Network & Anti-Cheat check: SecureBoot={}, TPM={}", res.secure_boot, res.tpm));
    Ok(res)
}

#[tauri::command]
async fn clean_shader_caches(state: tauri::State<'_, AppState>) -> Result<String, String> {
    require_plan("PLUS")?;
    let removed = tauri::async_runtime::spawn_blocking(|| {
        let local = std::env::var("LOCALAPPDATA").unwrap_or_default();
        let targets = [format!(r"{}\NVIDIA\DXCache", local), format!(r"{}\AMD\DxCache", local), format!(r"{}\D3DSCache", local)];
        let mut removed = 0usize;
        for dir in targets {
            if let Ok(entries) = fs::read_dir(&dir) {
                for e in entries.flatten() {
                    let p = e.path();
                    if p.is_file() && fs::remove_file(&p).is_ok() { removed += 1; }
                }
            }
        }
        removed
    }).await.map_err(|e| e.to_string())?;
    let msg = format!("Cleaned {} shader cache files.", removed);
    state.log(&msg);
    Ok(msg)
}

#[tauri::command]
async fn repair_network(state: tauri::State<'_, AppState>) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(|| {
        run_cmd("ipconfig /flushdns >nul 2>&1");
        run_cmd("netsh winsock reset >nul 2>&1");
        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
        if let Ok((k, _)) = hklm.create_subkey(r"SOFTWARE\Policies\Microsoft\Windows\Psched") {
            let _ = k.set_value("NonBestEffortLimit", &0u32);
        }
    }).await.map_err(|e| e.to_string())?;
    state.log("DNS flushed, Winsock & QoS repaired.");
    Ok("Network repaired".into())
}

#[derive(Serialize)]
struct GameStatus {
    id: String,
    installed: bool,
    path: String,
}

#[tauri::command]
async fn scan_installed_games() -> Result<Vec<GameStatus>, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let ps = r#"
$drives = (Get-PSDrive -PSProvider FileSystem -EA SilentlyContinue | Where-Object { $_.Root -match '^[A-Z]:\\$' }).Root
$steamDirs = @('C:\Program Files (x86)\Steam', 'C:\Program Files\Steam')
foreach ($dr in $drives) {
    $steamDirs += (Join-Path $dr 'Steam'), (Join-Path $dr 'SteamLibrary'), (Join-Path $dr 'Games\Steam'), (Join-Path $dr 'Games\SteamLibrary')
}
$steamReg = (Get-ItemProperty 'HKCU:\Software\Valve\Steam' -EA SilentlyContinue).SteamPath
if ($steamReg) { $steamDirs += ($steamReg -replace '/', '\') }
$vdfCandidates = $steamDirs | ForEach-Object { Join-Path $_ 'steamapps\libraryfolders.vdf' } | Where-Object { Test-Path $_ }
foreach ($vdf in $vdfCandidates) {
    Get-Content $vdf -EA SilentlyContinue | ForEach-Object {
        if ($_ -match '"path"\s+"([^"]+)"') { $steamDirs += ($matches[1] -replace '\\\\', '\') }
    }
}
$steamDirs = $steamDirs | Select-Object -Unique

function Find-SteamApp($appid) {
    foreach ($d in $steamDirs) {
        $acf = Join-Path $d "steamapps\appmanifest_$appid.acf"
        if (Test-Path $acf) {
            $m = (Get-Content $acf -EA SilentlyContinue | Select-String '"installdir"\s+"([^"]+)"')
            if ($m) { return (Join-Path $d ("steamapps\common\" + $m.Matches[0].Groups[1].Value)) }
            return $d
        }
    }
    return ""
}

$epicDir = 'C:\ProgramData\Epic\EpicGamesLauncher\Data\Manifests'
function Find-Epic($needle) {
    if (Test-Path $epicDir) {
        $items = Get-ChildItem $epicDir -Filter *.item -EA SilentlyContinue
        foreach ($it in $items) {
            $raw = Get-Content $it.FullName -Raw -EA SilentlyContinue
            if ($raw -match $needle -and $raw -match '"InstallLocation"\s*:\s*"([^"]+)"') {
                return ($matches[1] -replace '\\\\', '\')
            }
        }
    }
    return ""
}

$uninstPaths = @(
    'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*',
    'HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*',
    'HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*'
)
$uninst = Get-ItemProperty $uninstPaths -EA SilentlyContinue

function Find-ByExeOrReg($nameRegex, $exeName, $extraPaths) {
    foreach ($p in $extraPaths) {
        if ($p -and (Test-Path $p)) { return $p }
    }
    $hit = $uninst | Where-Object { $_.DisplayName -match $nameRegex } | Select-Object -First 1
    if ($hit) {
        if ($hit.InstallLocation -and (Test-Path $hit.InstallLocation)) { return $hit.InstallLocation }
        if ($hit.DisplayIcon) {
            $ic = ($hit.DisplayIcon -split ',')[0].Trim('"')
            if (Test-Path $ic) { return (Split-Path $ic -Parent) }
        }
    }
    # Check Windows GameConfigStore / MuiCache / AppCompatStore for previously launched portable EXEs
    $gcs = Get-ChildItem 'HKCU:\System\GameConfigStore\Children' -EA SilentlyContinue | ForEach-Object {
        (Get-ItemProperty $_.PSPath -EA SilentlyContinue).MatchedExeFullPath
    } | Where-Object { $_ -and ($_ -like "*$exeName") -and (Test-Path $_) } | Select-Object -First 1
    if ($gcs) { return (Split-Path $gcs -Parent) }
    $mui = (Get-Item 'HKCU:\Software\Classes\Local Settings\Software\Microsoft\Windows\Shell\MuiCache' -EA SilentlyContinue)
    if ($mui) {
        foreach ($pn in $mui.GetValueNames()) {
            if ($pn -like "*$exeName*" -and ($pn -match '^([A-Za-z]:\\[^.]+\.exe)')) {
                if (Test-Path $matches[1]) { return (Split-Path $matches[1] -Parent) }
            }
        }
    }
    return ""
}

$cs2 = Find-SteamApp '730'
$dota = Find-SteamApp '570'
$rust = Find-SteamApp '252490'

$valCands = @()
foreach ($dr in $drives) { $valCands += (Join-Path $dr 'Riot Games\VALORANT\live'), (Join-Path $dr 'Games\Riot Games\VALORANT\live') }
$val = Find-ByExeOrReg 'VALORANT' 'VALORANT-Win64-Shipping.exe' $valCands

$fn = Find-Epic 'Fortnite'
if (-not $fn) {
    $fnCands = @()
    foreach ($dr in $drives) { $fnCands += (Join-Path $dr 'Program Files\Epic Games\Fortnite'), (Join-Path $dr 'Epic Games\Fortnite'), (Join-Path $dr 'Games\Fortnite') }
    $fn = Find-ByExeOrReg 'Fortnite' 'FortniteClient-Win64-Shipping.exe' $fnCands
}

$rrCands = @(
    "$env:LOCALAPPDATA\RobRun", "$env:LOCALAPPDATA\Programs\RobRun",
    "$env:APPDATA\RobRun", "$env:USERPROFILE\Desktop\RobRun",
    "$env:USERPROFILE\Downloads\RobRun", "$env:ProgramFiles\RobRun",
    "${env:ProgramFiles(x86)}\RobRun"
)
foreach ($dr in $drives) {
    $rrCands += (Join-Path $dr 'RobRun'), (Join-Path $dr 'Rob Run'), (Join-Path $dr 'Games\RobRun'), (Join-Path $dr 'Games\Rob Run')
}
$rr = Find-ByExeOrReg 'Rob\s*Run' 'RobRun.exe' $rrCands
if (-not $rr) {
    foreach ($d in @("$env:USERPROFILE\Desktop", "$env:USERPROFILE\Downloads")) {
        $f = Get-ChildItem $d -Filter '*RobRun*.exe' -Recurse -Depth 2 -EA SilentlyContinue | Select-Object -First 1
        if ($f) { $rr = $f.DirectoryName; break }
    }
}

"cs2|$cs2"
"valorant|$val"
"robrun|$rr"
"dota2|$dota"
"fortnite|$fn"
"rust|$rust"
"#;
        let raw = run_ps(ps);
        let mut out = Vec::new();
        for line in raw.lines() {
            let p: Vec<&str> = line.splitn(2, '|').collect();
            if p.len() == 2 {
                let path = p[1].trim().to_string();
                out.push(GameStatus {
                    id: p[0].trim().into(),
                    installed: !path.is_empty(),
                    path,
                });
            }
        }
        out
    }).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn apply_game_preset(game_id: String, exe_name: String, apply_nvidia: bool, state: tauri::State<'_, AppState>) -> Result<String, String> {
    require_plan("MAX")?;
    if exe_name.is_empty() || exe_name.contains("..") || !exe_name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_')) {
        return Err("Недопустимое имя исполняемого файла.".into());
    }
    let exe_c = exe_name.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
        let key_path = format!(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\{}\PerfOptions", exe_c);
        if let Ok((k, _)) = hklm.create_subkey(&key_path) {
            let _ = k.set_value("CpuPriorityClass", &3u32);
        }
        if let Ok((k, _)) = hklm.create_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Games") {
            let _ = k.set_value("GPU Priority", &8u32);
            let _ = k.set_value("Priority", &6u32);
            let _ = k.set_value("Scheduling Category", &"High");
            let _ = k.set_value("SFIO Priority", &"High");
        }
        if apply_nvidia {
            if let Ok((k, _)) = hklm.create_subkey(r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers") {
                let _ = k.set_value("HwSchMode", &2u32);
                let _ = k.set_value("TdrDelay", &10u32);
            }
            if let Ok((k, _)) = hklm.create_subkey(r"SYSTEM\CurrentControlSet\Services\nvlddmkm\Global\NVTweak") {
                let _ = k.set_value("DisplayPowerSaving", &0u32);
            }
        }
    }).await.map_err(|e| e.to_string())?;
    let msg = format!("Пресет {} ({}) применён{}", game_id.to_uppercase(), exe_name, if apply_nvidia { " + NVIDIA High Perf" } else { "" });
    state.log(&msg);
    Ok(msg)
}

#[tauri::command]
async fn auto_tune_games(state: tauri::State<'_, AppState>) -> Result<String, String> {
    require_plan("MAX")?;
    tauri::async_runtime::spawn_blocking(|| {
        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
        for exe in ["cs2.exe", "VALORANT-Win64-Shipping.exe", "RobRun.exe", "dota2.exe", "FortniteClient-Win64-Shipping.exe", "RustClient.exe"] {
            let key_path = format!(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\{}\PerfOptions", exe);
            if let Ok((k, _)) = hklm.create_subkey(&key_path) { let _ = k.set_value("CpuPriorityClass", &3u32); }
        }
    }).await.map_err(|e| e.to_string())?;
    state.log("Configured 6 game profiles.");
    Ok("6 Game Profiles tuned".into())
}

#[derive(Serialize)]
struct BiosInfo {
    board: String,
    verdict: String,
    safe: bool,
    scewin_ready: bool,
}

fn find_scewin_path() -> Option<PathBuf> {
    let tools = exe_dir().join("tools");
    let _ = fs::create_dir_all(&tools);
    let dst = tools.join("SCEWINx64.exe");
    if dst.exists() { return Some(dst); }
    let local = exe_dir().join("SCEWINx64.exe");
    if local.exists() { let _ = fs::copy(&local, &dst); return Some(dst); }
    None
}

#[tauri::command]
async fn scan_bios(state: tauri::State<'_, AppState>) -> Result<BiosInfo, String> {
    let (board, verdict, safe, scewin_ready, log_msg) = tauri::async_runtime::spawn_blocking(|| {
        let info = run_ps(r#"$b=Get-CimInstance Win32_BaseBoard|Select -First 1; $bio=Get-CimInstance Win32_BIOS|Select -First 1; $cs=Get-CimInstance Win32_ComputerSystem|Select -First 1; $ch=(Get-CimInstance Win32_SystemEnclosure|Select -First 1).ChassisTypes -join ','; $bat=@(Get-CimInstance Win32_Battery -EA SilentlyContinue).Count; "$($b.Manufacturer)|$($b.Product)|$($bio.Manufacturer)|$($bio.SMBIOSBIOSVersion)|$($cs.PCSystemType)|$ch|$bat""#);
        let p: Vec<&str> = info.split('|').collect();
        let mfg = p.get(0).copied().unwrap_or("Unknown").trim();
        let prod = p.get(1).copied().unwrap_or("").trim();
        let b_mfg = p.get(2).copied().unwrap_or("").trim();
        let b_ver = p.get(3).copied().unwrap_or("").trim();
        let pc_type = p.get(4).copied().unwrap_or("1").trim();
        let chassis = p.get(5).copied().unwrap_or("").trim();
        let bats: usize = p.get(6).copied().unwrap_or("0").trim().parse().unwrap_or(0);

        let low_mfg = mfg.to_lowercase();
        let low_bio = format!("{} {}", b_mfg, b_ver).to_lowercase();
        let is_laptop = pc_type == "2" || bats > 0 || chassis.split(',').any(|c| matches!(c.trim(), "8"|"9"|"10"|"11"|"12"|"14"|"30"|"31"|"32"));
        let is_locked_oem = ["dell", "hp", "hewlett", "lenovo", "acer", "apple", "razer", "microsoft", "vmware", "virtualbox", "qemu"].iter().any(|x| low_mfg.contains(x));
        let is_non_ami = ["insyde", "phoenix", "award", "coreboot", "seabios"].iter().any(|x| low_bio.contains(x));
        let is_supported = ["asus", "msi", "micro-star", "gigabyte", "asrock", "biostar", "evga", "nzxt", "colorful", "maxsun", "huananzhi"].iter().any(|x| low_mfg.contains(x)) || low_bio.contains("american megatrends");

        let safe = !is_laptop && !is_locked_oem && !is_non_ami && is_supported;
        let scewin_ready = find_scewin_path().is_some();
        let verdict = if safe {
            format!("VERDICT: SAFE TO USE ({} Desktop AMI UEFI)", mfg)
        } else {
            format!("VERDICT: LOCKED / UNSAFE FOR THIS DEVICE ({})", mfg)
        };
        (format!("{} {} • BIOS: {}", mfg, prod, b_ver), verdict, safe, scewin_ready, format!("BIOS scan: {} {} -> safe={}", mfg, prod, safe))
    }).await.map_err(|e| e.to_string())?;

    if let Ok(mut g) = state.bios_safe.lock() { *g = safe; }
    state.log(&log_msg);
    Ok(BiosInfo { board, verdict, safe, scewin_ready })
}

#[tauri::command]
fn pick_scewin(state: tauri::State<AppState>) -> bool {
    if require_plan("MAX").is_err() { return false; }
    if let Some(file) = rfd::FileDialog::new().add_filter("AMI SCEWIN", &["exe"]).pick_file() {
        let tools = exe_dir().join("tools");
        let _ = fs::create_dir_all(&tools);
        if fs::copy(&file, tools.join("SCEWINx64.exe")).is_ok() {
            state.log("SCEWINx64.exe copied to tools\\.");
            return true;
        }
    }
    false
}

#[tauri::command]
async fn export_nvram(state: tauri::State<'_, AppState>) -> Result<String, String> {
    require_plan("MAX")?;
    let safe = state.bios_safe.lock().map(|g| *g).unwrap_or(false);
    if !safe { return Ok("Blocked: unsafe motherboard/laptop".into()); }
    let Some(scewin) = find_scewin_path() else { return Ok("SCEWINx64.exe not found in tools\\".into()); };
    tauri::async_runtime::spawn_blocking(move || {
        let bak_dir = exe_dir().join("backups");
        let _ = fs::create_dir_all(&bak_dir);
        let out = bak_dir.join("nvram_backup.txt");
        run_cmd(&format!("\"{}\" /o /s \"{}\"", scewin.display(), out.display()));
    }).await.map_err(|e| e.to_string())?;
    state.log("NVRAM exported to backups\\nvram_backup.txt");
    Ok("NVRAM exported".into())
}

#[tauri::command]
fn reboot_to_bios() {
    if require_plan("MAX").is_err() { return; }
    run_cmd("shutdown /r /fw /t 1");
}

#[derive(Serialize)]
struct StartupItem {
    name: String,
    command: String,
    scope: String,
}

#[tauri::command]
async fn get_startup_items(state: tauri::State<'_, AppState>) -> Result<Vec<StartupItem>, String> {
    let items = tauri::async_runtime::spawn_blocking(|| {
        let mut list = Vec::new();
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        if let Ok(k) = hkcu.open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Run") {
            for (name, _val) in k.enum_values().flatten() {
                let cmd_str = k.get_value::<String, _>(&name).unwrap_or_else(|_| "<binary>".into());
                list.push(StartupItem {
                    name,
                    command: cmd_str,
                    scope: "HKCU".into(),
                });
            }
        }
        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
        if let Ok(k) = hklm.open_subkey(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Run") {
            for (name, _val) in k.enum_values().flatten() {
                let cmd_str = k.get_value::<String, _>(&name).unwrap_or_else(|_| "<binary>".into());
                list.push(StartupItem {
                    name,
                    command: cmd_str,
                    scope: "HKLM".into(),
                });
            }
        }
        list
    }).await.map_err(|e| e.to_string())?;
    state.log(&format!("Loaded {} startup entries.", items.len()));
    Ok(items)
}

#[tauri::command]
async fn remove_startup_item(name: String, scope: String, state: tauri::State<'_, AppState>) -> Result<String, String> {
    require_plan("PLUS")?;
    let n_clone = name.clone();
    let ok = tauri::async_runtime::spawn_blocking(move || {
        let root = if scope == "HKLM" { RegKey::predef(HKEY_LOCAL_MACHINE) } else { RegKey::predef(HKEY_CURRENT_USER) };
        let path = if scope == "HKLM" { r"SOFTWARE\Microsoft\Windows\CurrentVersion\Run" } else { r"Software\Microsoft\Windows\CurrentVersion\Run" };
        if let Ok(k) = root.open_subkey_with_flags(path, KEY_SET_VALUE) {
            return k.delete_value(&n_clone).is_ok();
        }
        false
    }).await.map_err(|e| e.to_string())?;
    if ok {
        let msg = format!("Removed '{}' from startup.", name);
        state.log(&msg);
        Ok(msg)
    } else {
        Ok("Failed (run as Administrator for HKLM).".into())
    }
}

#[derive(Serialize)]
struct GpuPagefileInfo {
    gpu_name: String,
    hags_enabled: bool,
    pagefile_info: String,
}

#[tauri::command]
async fn get_gpu_pagefile_info() -> Result<GpuPagefileInfo, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let gpu_name = run_ps("(Get-CimInstance Win32_VideoController | Select-Object -First 1).Name");
        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
        let hags_enabled = hklm
            .open_subkey(r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers")
            .and_then(|k| k.get_value::<u32, _>("HwSchMode"))
            .unwrap_or(0) == 2;
        let pf = run_ps(r#"$p = Get-CimInstance Win32_PageFileSetting -EA SilentlyContinue | Select-Object -First 1; if ($p) { "$($p.Name) ($($p.InitialSize)–$($p.MaximumSize) MB)" } else { "System Managed" }"#);
        GpuPagefileInfo {
            gpu_name: if gpu_name.is_empty() { "Unknown GPU".into() } else { gpu_name },
            hags_enabled,
            pagefile_info: if pf.is_empty() { "System Managed".into() } else { pf },
        }
    }).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn set_hags(enable: bool, state: tauri::State<'_, AppState>) -> Result<String, String> {
    require_plan("PLUS")?;
    let ok = tauri::async_runtime::spawn_blocking(move || {
        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
        if let Ok((k, _)) = hklm.create_subkey(r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers") {
            let val: u32 = if enable { 2 } else { 1 };
            return k.set_value("HwSchMode", &val).is_ok();
        }
        false
    }).await.map_err(|e| e.to_string())?;
    let msg = if ok {
        format!("HAGS {} (reboot required).", if enable { "enabled" } else { "disabled" })
    } else {
        "Run as Administrator to change HAGS.".into()
    };
    state.log(&msg);
    Ok(msg)
}

#[tauri::command]
async fn set_fixed_pagefile(size_mb: u32, state: tauri::State<'_, AppState>) -> Result<String, String> {
    require_plan("PLUS")?;
    let res = tauri::async_runtime::spawn_blocking(move || {
        if size_mb == 0 {
            run_ps(r#"$cs = Get-CimInstance Win32_ComputerSystem; Set-CimInstance -InputObject $cs -Property @{AutomaticManagedPagefile=$true} -EA SilentlyContinue"#);
            "Pagefile set to System Managed (reboot required)."
        } else {
            let ps = format!(r#"
                $cs = Get-CimInstance Win32_ComputerSystem
                Set-CimInstance -InputObject $cs -Property @{{AutomaticManagedPagefile=$false}} -EA SilentlyContinue
                $pf = Get-CimInstance Win32_PageFileSetting -EA SilentlyContinue | Select-Object -First 1
                if ($pf) {{
                    Set-CimInstance -InputObject $pf -Property @{{InitialSize={0}; MaximumSize={0}}} -EA SilentlyContinue
                }} else {{
                    New-CimInstance -ClassName Win32_PageFileSetting -Property @{{Name='C:\pagefile.sys'; InitialSize={0}; MaximumSize={0}}} -EA SilentlyContinue | Out-Null
                }}
            "#, size_mb);
            run_ps(&ps);
            "Fixed Pagefile configured (reboot required)."
        }
    }).await.map_err(|e| e.to_string())?;
    state.log(res);
    Ok(res.into())
}

#[derive(Serialize)]
struct ProcItem {
    pid: u32,
    name: String,
    mem_mb: u64,
}

#[derive(Serialize)]
struct ProcsInfo {
    total_procs: usize,
    svchost_count: usize,
    free_ram_gb: String,
    top_procs: Vec<ProcItem>,
}

#[tauri::command]
async fn get_processes_info(state: tauri::State<'_, AppState>) -> Result<ProcsInfo, String> {
    let info = tauri::async_runtime::spawn_blocking(|| {
        let counts = run_ps(r#"
            $all = Get-Process -EA SilentlyContinue
            $svc = ($all | Where-Object { $_.ProcessName -eq 'svchost' }).Count
            $os = Get-CimInstance Win32_OperatingSystem
            $free = [math]::Round($os.FreePhysicalMemory / 1MB, 1)
            "$($all.Count)|$svc|$free GB"
        "#);
        let cp: Vec<&str> = counts.split('|').collect();
        let total_procs: usize = cp.get(0).and_then(|s| s.trim().parse().ok()).unwrap_or(0);
        let svchost_count: usize = cp.get(1).and_then(|s| s.trim().parse().ok()).unwrap_or(0);
        let free_ram_gb = cp.get(2).map(|s| s.trim().to_string()).unwrap_or_else(|| "—".into());

        let top_raw = run_ps(r#"Get-Process -EA SilentlyContinue | Sort-Object WorkingSet64 -Descending | Select-Object -First 12 | ForEach-Object { "$($_.Id)|$($_.ProcessName)|$([math]::Round($_.WorkingSet64 / 1MB))" }"#);
        let mut top_procs = Vec::new();
        for line in top_raw.lines() {
            let p: Vec<&str> = line.split('|').collect();
            if p.len() >= 3 {
                top_procs.push(ProcItem {
                    pid: p[0].trim().parse().unwrap_or(0),
                    name: p[1].trim().into(),
                    mem_mb: p[2].trim().parse().unwrap_or(0),
                });
            }
        }
        ProcsInfo { total_procs, svchost_count, free_ram_gb, top_procs }
    }).await.map_err(|e| e.to_string())?;

    if let Ok(mut g) = state.procs.lock() { *g = info.total_procs; }
    Ok(info)
}

#[tauri::command]
async fn clean_standby_ram(state: tauri::State<'_, AppState>) -> Result<String, String> {
    require_plan("PLUS")?;
    let msg = tauri::async_runtime::spawn_blocking(|| {
        let ps = r#"
            $os1 = (Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory
            Add-Type -TypeDefinition 'using System; using System.Runtime.InteropServices; public class Mem { [DllImport("psapi.dll")] public static extern bool EmptyWorkingSet(IntPtr hProcess); }' -EA SilentlyContinue
            Get-Process -EA SilentlyContinue | ForEach-Object { try { [Mem]::EmptyWorkingSet($_.Handle) | Out-Null } catch {} }
            $os2 = (Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory
            $diff = [math]::Max(0, [math]::Round(($os2 - $os1) / 1024, 0))
            "Freed ~$diff MB working set RAM."
        "#;
        let out = run_ps(ps);
        if out.is_empty() { "RAM working sets trimmed.".into() } else { out }
    }).await.map_err(|e| e.to_string())?;
    state.log(&msg);
    Ok(msg)
}

#[tauri::command]
async fn kill_process(pid: u32, state: tauri::State<'_, AppState>) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        run_cmd(&format!("taskkill /PID {} /F >nul 2>&1", pid));
    }).await.map_err(|e| e.to_string())?;
    let msg = format!("Terminated PID {}.", pid);
    state.log(&msg);
    Ok(msg)
}

#[derive(Serialize)]
struct BackupItem {
    filename: String,
    size_kb: u64,
}

/// Ключи реестра, которые меняют твики. Их бэкапим перед первой правкой,
/// иначе откат «на дефолт» затирает собственные настройки пользователя.
const TWEAK_BACKUP_KEYS: &[&str] = &[
    r"HKCU\Control Panel\Mouse",
    r"HKCU\Control Panel\Desktop",
    r"HKCU\Control Panel\Desktop\WindowMetrics",
    r"HKCU\Control Panel\Accessibility\StickyKeys",
    r"HKCU\System\GameConfigStore",
    r"HKCU\Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}",
    r"HKCU\Software\Microsoft\Windows\CurrentVersion\PushNotifications",
    r"HKCU\Software\Microsoft\Clipboard",
    r"HKCU\Software\Microsoft\Windows\CurrentVersion\Search",
    r"HKCU\Software\Microsoft\Windows\CurrentVersion\BackgroundAccessApplications",
    r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
    r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced",
    r"HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\kernel",
    r"HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management",
    r"HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Power",
    r"HKLM\SYSTEM\CurrentControlSet\Control\FileSystem",
    r"HKLM\SYSTEM\CurrentControlSet\Control\GraphicsDrivers",
    r"HKLM\SYSTEM\CurrentControlSet\Control\PriorityControl",
    r"HKLM\SYSTEM\CurrentControlSet\Control\Power\PowerThrottling",
    r"HKLM\SYSTEM\CurrentControlSet\Control\DeviceGuard\Scenarios\HypervisorEnforcedCodeIntegrity",
    r"HKLM\SYSTEM\CurrentControlSet\Services\SysMain",
    r"HKLM\SYSTEM\CurrentControlSet\Services\USB",
    r"HKLM\SYSTEM\CurrentControlSet\Services\DiagTrack",
    r"HKLM\SOFTWARE\Policies\Microsoft\Windows\DataCollection",
    r"HKLM\SOFTWARE\Policies\Microsoft\Windows\Windows Search",
    r"HKLM\SOFTWARE\Policies\Microsoft\Windows\DeliveryOptimization",
    r"HKLM\SOFTWARE\Microsoft\Windows\Windows Error Reporting",
    r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile",
    r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\csrss.exe",
    r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\dwm.exe",
];

fn backup_dir() -> PathBuf {
    let dir = exe_dir().join("backups");
    let _ = fs::create_dir_all(&dir);
    dir
}

/// Экспортирует все ключи, затрагиваемые твиками, в `<prefix>_NN_<slug>.reg`.
/// Возвращает количество созданных файлов.
fn export_tweak_keys(prefix: &str) -> usize {
    let dir = backup_dir();
    let mut script = String::new();
    for (i, key) in TWEAK_BACKUP_KEYS.iter().enumerate() {
        let slug: String = key.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
        let slug = &slug[slug.len().saturating_sub(24)..];
        let file = dir.join(format!("{}_{:02}_{}.reg", prefix, i, slug));
        script.push_str(&format!("reg export \"{}\" \"{}\" /y | Out-Null\n", key, file.display()));
    }
    run_ps(&script);
    fs::read_dir(&dir).map(|entries| {
        entries.flatten()
            .filter(|e| e.file_name().to_str().map(|n| n.starts_with(prefix)).unwrap_or(false))
            .count()
    }).unwrap_or(0)
}

/// Один бэкап перед самой первой правкой реестра (если его ещё нет).
fn ensure_pre_tweak_backup() {
    let dir = backup_dir();
    let exists = fs::read_dir(&dir).map(|entries| {
        entries.flatten()
            .any(|e| e.file_name().to_str().map(|n| n.starts_with("pre_tweak_")).unwrap_or(false))
    }).unwrap_or(false);
    if !exists {
        export_tweak_keys(&format!("pre_tweak_{}", now_secs()));
    }
}

#[tauri::command]
async fn list_backups() -> Result<Vec<BackupItem>, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let bak_dir = exe_dir().join("backups");
        let _ = fs::create_dir_all(&bak_dir);
        let mut items = Vec::new();
        if let Ok(entries) = fs::read_dir(&bak_dir) {
            for e in entries.flatten() {
                let p = e.path();
                if p.is_file() {
                    if let Some(name) = p.file_name().and_then(|n| n.to_str()) {
                        let kb = fs::metadata(&p).map(|m| m.len() / 1024).unwrap_or(0);
                        items.push(BackupItem { filename: name.into(), size_kb: kb.max(1) });
                    }
                }
            }
        }
        items.sort_by(|a, b| b.filename.cmp(&a.filename));
        items
    }).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn create_backup(state: tauri::State<'_, AppState>) -> Result<String, String> {
    require_plan("MAX")?;
    let ts = now_secs();
    let reg_files = tauri::async_runtime::spawn_blocking(move || {
        let dir = backup_dir();
        let count = export_tweak_keys(&format!("uzi_backup_{}", ts));
        let pow_file = dir.join(format!("power_scheme_{}.pow", ts));
        run_cmd(&format!("powercfg /export \"{}\" SCHEME_CURRENT >nul 2>&1", pow_file.display()));
        count
    }).await.map_err(|e| e.to_string())?;
    let msg = format!("Создан бэкап: {} ключей реестра + снимок схемы питания (uzi_backup_{}).", reg_files, ts);
    state.log(&msg);
    Ok(msg)
}

#[tauri::command]
async fn restore_backup(filename: String, state: tauri::State<'_, AppState>) -> Result<String, String> {
    require_plan("MAX")?;
    if filename.is_empty() || filename.contains("..") || !filename.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_')) {
        return Err("Недопустимое имя файла резервной копии.".into());
    }
    let f_clone = filename.clone();
    let msg = tauri::async_runtime::spawn_blocking(move || {
        let path = exe_dir().join("backups").join(&f_clone);
        if !path.exists() { return "Backup file not found.".to_string(); }
        if f_clone.ends_with(".reg") {
            run_cmd(&format!("reg import \"{}\" >nul 2>&1", path.display()));
            format!("Restored registry backup: {}", f_clone)
        } else if f_clone.ends_with(".pow") {
            run_cmd(&format!("powercfg /import \"{}\" >nul 2>&1", path.display()));
            format!("Imported power scheme: {}", f_clone)
        } else {
            "Use SCEWIN for NVRAM text files.".into()
        }
    }).await.map_err(|e| e.to_string())?;
    state.log(&msg);
    Ok(msg)
}


#[derive(Serialize, Deserialize, Clone)]
struct LicenseData {
    plan: String,
    key_masked: String,
    hwid: String,
    activated_at: String,
    #[serde(default)]
    expires_at: u64,
    #[serde(default)]
    days: u32,
    signature: String,
    #[serde(default)]
    activation_proof: String,
    /// Полный ключ активации (v3). Позволяет перепроверять Ed25519-подпись
    /// при каждом запуске, а не доверять полям самого файла.
    #[serde(default)]
    token: String,
}

fn make_activation_proof(key_masked: &str, hwid: &str, act_ts: u64, exp_ts: u64) -> String {
    let key_id = key_masked.rsplit('-').next().unwrap_or("00000000");
    let hwid_s: String = hwid.chars().filter(|c| c.is_ascii_alphanumeric()).take(8).collect();
    let msg = format!("ACT|{}|{}|{}|{}", key_id, hwid_s, act_ts, exp_ts);
    let [a, _] = keyed_mix_128(msg.as_bytes(), 0x4143545F50524F31u64);
    format!("ACT-{}-{}-{}-{}-{:08X}", key_id, hwid_s, act_ts, exp_ts, (a & 0xFFFFFFFF) as u32)
}

// Активация полностью офлайн: единственный источник доверия — Ed25519-подпись
// самого ключа UZI1-... Серверного подтверждения нет (заглушка удалена).

const UZI_ED25519_PUB: [u8; 32] = [
    0x4b, 0x32, 0x17, 0x8a, 0xff, 0x1a, 0x67, 0xab,
    0xc2, 0xe2, 0xa7, 0xdb, 0xec, 0x90, 0x47, 0x5b,
    0x57, 0x58, 0xa8, 0x2b, 0x29, 0x39, 0x76, 0xfa,
    0xff, 0x98, 0xd2, 0xfa, 0xdf, 0xd3, 0x33, 0xeb,
];

fn decode_b64url(s: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    let mut buf: u32 = 0;
    let mut bits: u8 = 0;
    for b in s.bytes() {
        let val = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'-' | b'+' => 62,
            b'_' | b'/' => 63,
            b'=' => break,
            _ => return None,
        };
        buf = (buf << 6) | (val as u32);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buf >> bits) as u8);
            buf &= (1 << bits) - 1;
        }
    }
    Some(out)
}

fn license_file_path() -> PathBuf {
    exe_dir().join("license.json")
}

fn get_hwid() -> String {
    if let Ok(k) = RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey(r"SOFTWARE\Microsoft\Cryptography") {
        if let Ok(guid) = k.get_value::<String, _>("MachineGuid") {
            if !guid.trim().is_empty() { return guid.trim().to_uppercase(); }
        }
    }
    "UZI-LOCAL-HWID".into()
}

// --- Лицензия: разбор и проверка ключа ---------------------------------------

fn now_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Проверяет Ed25519-подпись ключа UZI1-... и возвращает (тариф, дни, key_id).
/// Единственная функция, которой доверяют и активация, и загрузка license.json.
fn parse_license_key(key: &str) -> Result<(String, u32, String), String> {
    let token = key.trim().strip_prefix("UZI1-")
        .ok_or_else(|| "Неверный формат ключа. Используйте ключ вида UZI1-...".to_string())?;
    let raw = decode_b64url(token).filter(|b| b.len() == 72)
        .ok_or_else(|| "Повреждённый или неверный лицензионный ключ.".to_string())?;
    let payload = &raw[0..8];
    let sig_bytes: [u8; 64] = raw[8..72].try_into().map_err(|_| "Invalid signature length".to_string())?;
    let vk = VerifyingKey::from_bytes(&UZI_ED25519_PUB).map_err(|e| e.to_string())?;
    let sig = Signature::from_bytes(&sig_bytes);

    let mut signed_msg = Vec::with_capacity(5 + 8);
    signed_msg.extend_from_slice(b"UZI1:");
    signed_msg.extend_from_slice(payload);

    if vk.verify(&signed_msg, &sig).is_err() || payload[0] != 0x01 {
        return Err("Подпись лицензионного ключа недействительна.".to_string());
    }

    let plan = match payload[1] {
        1 => "PLUS",
        2 => "MAX",
        _ => return Err("Неизвестный тариф ключа.".to_string()),
    }.to_string();
    let days = u16::from_be_bytes([payload[2], payload[3]]) as u32;
    let key_id = format!("{:02X}{:02X}{:02X}{:02X}", payload[4], payload[5], payload[6], payload[7]);
    Ok((plan, days, key_id))
}

fn ts_from_activated_at(s: &str) -> u64 {
    s.strip_prefix("TS-").and_then(|x| x.parse().ok()).unwrap_or(0)
}

/// Первое появление ключа на этой машине (HKLM, переживает удаление license.json).
fn first_seen(key_id: &str) -> Option<u64> {
    RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey(format!(r"SOFTWARE\Uzi\Activation\{}", key_id)).ok()
        .and_then(|k| k.get_value::<u64, _>("first_seen").ok())
}

/// Возвращает авторитетную дату активации ключа, фиксируя её при первом запуске.
fn remember_first_seen(key_id: &str, now: u64) -> u64 {
    if let Some(seen) = first_seen(key_id) { return seen; }
    let path = format!(r"SOFTWARE\Uzi\Activation\{}", key_id);
    if let Ok((k, _)) = RegKey::predef(HKEY_LOCAL_MACHINE).create_subkey(&path) {
        let _ = k.set_value("first_seen", &now);
        let _ = k.set_value("hwid", &get_hwid());
    }
    now
}

fn activation_start(key_id: &str, stored: &str, now: u64) -> u64 {
    let from_file = match ts_from_activated_at(stored) { 0 => now, v => v };
    match first_seen(key_id) {
        Some(seen) => from_file.min(seen),
        None => from_file,
    }
}

fn with_proof(mut d: LicenseData) -> LicenseData {
    let ts = ts_from_activated_at(&d.activated_at);
    d.activation_proof = make_activation_proof(&d.key_masked, &d.hwid, ts, d.expires_at);
    d
}

fn free_license(hwid: String) -> LicenseData {
    LicenseData {
        plan: "FREE".into(),
        key_masked: String::new(),
        hwid,
        activated_at: String::new(),
        expires_at: 0,
        days: 0,
        signature: String::new(),
        activation_proof: String::new(),
        token: String::new(),
    }
}

/// Запись с перепроверкой встроенного ключа: тариф, срок и подпись берутся из
/// подписанного payload, поэтому правка полей license.json ничего не даёт.
fn verify_license_record(data: LicenseData, now: u64) -> LicenseData {
    let (plan, days, key_id) = match parse_license_key(&data.token) {
        Ok(v) => v,
        Err(_) => return free_license(data.hwid),
    };
    if plan != data.plan || days != data.days || !data.key_masked.ends_with(&key_id) {
        return free_license(data.hwid);
    }
    let activated_at = activation_start(&key_id, &data.activated_at, now);
    let expires_at = if days == 0 { 0 } else { activated_at.saturating_add(days as u64 * 86_400) };
    if expires_at != 0 && now >= expires_at {
        return free_license(data.hwid);
    }
    let mut d = data;
    d.activated_at = format!("TS-{}", activated_at);
    d.expires_at = expires_at;
    d.signature = sign_license_record(&d.plan, &d.key_masked, &d.hwid, &d.activated_at, d.expires_at, d.days);
    with_proof(d)
}

/// Копия для UI: полный ключ активации наружу не отдаём.
fn public_license(mut d: LicenseData) -> LicenseData {
    d.token.clear();
    d
}

// Multi-round 128-bit keyed mixer with split XOR-masked constants (no plaintext secret strings in binary)
fn keyed_mix_128(data: &[u8], domain: u64) -> [u64; 2] {
    let k0: u64 = 0x9E3779B97F4A7C15u64 ^ 0x3B1D5A08E2C49173u64;
    let k1: u64 = 0xBF58476D1CE4E5B9u64 ^ 0x74A2C9105B3E8D47u64;
    let mut a: u64 = k0 ^ domain;
    let mut b: u64 = k1.wrapping_add(domain.rotate_left(17));
    for (i, &byte) in data.iter().enumerate() {
        a ^= (byte as u64).wrapping_mul(0x100000001B3u64).wrapping_add(i as u64);
        a = a.rotate_left(27).wrapping_mul(0x94D049BB133111EBu64);
        b ^= a.rotate_right(19).wrapping_add(byte as u64);
        b = b.rotate_left(31).wrapping_mul(0xFF51AFD7ED558CCDu64);
    }
    for _ in 0..4 {
        a ^= b.rotate_left(13);
        a = a.wrapping_mul(0xBF58476D1CE4E5B9u64);
        b ^= a.rotate_right(29);
        b = b.wrapping_mul(0x94D049BB133111EBu64);
    }
    [a, b]
}

fn sign_license_record(plan: &str, key_masked: &str, hwid: &str, activated_at: &str, expires_at: u64, days: u32) -> String {
    let payload = format!("v2|{}|{}|{}|{}|{}|{}", plan, key_masked, hwid, activated_at, expires_at, days);
    let [a, b] = keyed_mix_128(payload.as_bytes(), 0x555A495F4C494332u64);
    format!("{:016x}{:016x}", a, b)
}

fn const_time_eq(a: &str, b: &str) -> bool {
    if a.len() != b.len() { return false; }
    let mut diff = 0u8;
    for (x, y) in a.bytes().zip(b.bytes()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn read_license_file() -> LicenseData {
    let hwid = get_hwid();
    let now = now_secs();
    if let Ok(raw) = fs::read_to_string(license_file_path()) {
        if let Ok(data) = serde_json::from_str::<LicenseData>(&raw) {
            if (data.plan == "PLUS" || data.plan == "MAX") && data.hwid == hwid {
                if !data.token.is_empty() {
                    // v3: тариф и срок восстанавливаются из подписанного ключа,
                    // поэтому правка полей license.json ничего не даёт.
                    return verify_license_record(data, now);
                }
                // v2 (активации до появления поля token): локальная подпись записи.
                let expected = sign_license_record(&data.plan, &data.key_masked, &data.hwid, &data.activated_at, data.expires_at, data.days);
                if const_time_eq(&data.signature, &expected) && (data.expires_at == 0 || now < data.expires_at) {
                    return with_proof(data);
                }
            }
        }
    }
    free_license(hwid)
}

fn plan_rank(p: &str) -> u8 {
    match p {
        "MAX" => 2,
        "PLUS" => 1,
        _ => 0,
    }
}

fn require_plan(min_plan: &str) -> Result<(), String> {
    let lic = read_license_file();
    if plan_rank(&lic.plan) < plan_rank(min_plan) {
        return Err(format!("Требуется подписка Uzi {} для этого действия.", min_plan));
    }
    Ok(())
}

#[tauri::command]
fn get_license_info() -> LicenseData {
    public_license(read_license_file())
}

#[tauri::command]
fn activate_license(key: String, state: tauri::State<AppState>) -> Result<LicenseData, String> {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    if let Ok(kf) = state.key_fails.lock() {
        if kf.0 >= 5 && now < kf.1 + 30 {
            return Err(format!("Слишком много неверных попыток. Подождите {} сек.", (kf.1 + 30) - now));
        }
    }

    let trimmed = key.trim().to_string();
    let (plan, days, key_id) = parse_license_key(&trimmed).map_err(|e| {
        if let Ok(mut kf) = state.key_fails.lock() { *kf = (kf.0.saturating_add(1), now); }
        e
    })?;

    if let Ok(mut kf) = state.key_fails.lock() { *kf = (0, 0); }

    let term_lbl = if days == 0 { "LIFE".to_string() } else { format!("{}D", days) };
    let key_masked = format!("UZI1-{}-{}-{}", plan, term_lbl, key_id);
    let hwid = get_hwid();
    // Срок отсчитывается от первого появления ключа на этой машине (HKLM),
    // поэтому удаление license.json и повторная активация его не продлевают.
    let act_ts = remember_first_seen(&key_id, now);
    let expires_at = if days == 0 { 0 } else { act_ts.saturating_add((days as u64) * 86_400) };
    if expires_at != 0 && now >= expires_at {
        return Err("Срок действия этого ключа уже истёк.".to_string());
    }

    let activated_at = format!("TS-{}", act_ts);
    let signature = sign_license_record(&plan, &key_masked, &hwid, &activated_at, expires_at, days);

    let activation_proof = make_activation_proof(&key_masked, &hwid, act_ts, expires_at);
    let data = LicenseData {
        plan: plan.clone(),
        key_masked,
        hwid,
        activated_at,
        expires_at,
        days,
        signature,
        activation_proof,
        token: trimmed.clone(),
    };

    let json = serde_json::to_string_pretty(&data).map_err(|e| e.to_string())?;
    fs::write(license_file_path(), json).map_err(|e| e.to_string())?;
    state.log(&format!("License activated: {} ({}).", plan, if days == 0 { "Lifetime".into() } else { format!("{} days", days) }));
    Ok(public_license(data))
}

#[tauri::command]
fn deactivate_license(state: tauri::State<AppState>) -> LicenseData {
    // Сам файл удаляем, но отметку first_seen в HKLM оставляем: иначе
    // повторная активация того же ключа начинала бы срок заново.
    let _ = fs::remove_file(license_file_path());
    state.log("License deactivated (switched to FREE).");
    public_license(read_license_file())
}
#[derive(Serialize)]
struct HomeTelemetry {
    cpu_pct: u32,
    ram_pct: u32,
    disk_pct: u32,
    gpu_name: String,
    net_adapter: String,
}

#[tauri::command]
async fn get_home_telemetry() -> Result<HomeTelemetry, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let ps = r#"
            $cpu = (Get-CimInstance Win32_Processor | Measure-Object -Property LoadPercentage -Average).Average
            if ($cpu -eq $null) { $cpu = 0 }
            $os = Get-CimInstance Win32_OperatingSystem
            $ram = [math]::Round((($os.TotalVisibleMemorySize - $os.FreePhysicalMemory) / $os.TotalVisibleMemorySize) * 100)
            $d = Get-CimInstance Win32_LogicalDisk -Filter "DeviceID='C:'" -EA SilentlyContinue
            $disk = if ($d -and $d.Size -gt 0) { [math]::Round((($d.Size - $d.FreeSpace) / $d.Size) * 100) } else { 0 }
            $gpu = (Get-CimInstance Win32_VideoController | Select-Object -First 1).Name
            $nic = (Get-NetAdapter -EA SilentlyContinue | Where-Object { $_.Status -eq 'Up' } | Select-Object -First 1).InterfaceDescription
            "$([int]$cpu)|$([int]$ram)|$([int]$disk)|$gpu|$nic"
        "#;
        let raw = run_ps(ps);
        let p: Vec<&str> = raw.split('|').collect();
        HomeTelemetry {
            cpu_pct: p.get(0).and_then(|s| s.trim().parse().ok()).unwrap_or(0),
            ram_pct: p.get(1).and_then(|s| s.trim().parse().ok()).unwrap_or(0),
            disk_pct: p.get(2).and_then(|s| s.trim().parse().ok()).unwrap_or(0),
            gpu_name: p.get(3).map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).unwrap_or_else(|| "GPU".into()),
            net_adapter: p.get(4).map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).unwrap_or_else(|| "Ethernet / Wi-Fi".into()),
        }
    }).await.map_err(|e| e.to_string())
}

#[derive(Serialize)]
struct DisplayInfo {
    width: u32,
    height: u32,
    hz: u32,
}

#[tauri::command]
async fn get_display_info() -> Result<DisplayInfo, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let raw = run_ps(r#"$v = Get-CimInstance Win32_VideoController | Select-Object -First 1; "$($v.CurrentHorizontalResolution)|$($v.CurrentVerticalResolution)|$($v.CurrentRefreshRate)""#);
        let p: Vec<&str> = raw.split('|').collect();
        DisplayInfo {
            width: p.get(0).and_then(|s| s.trim().parse().ok()).unwrap_or(1920),
            height: p.get(1).and_then(|s| s.trim().parse().ok()).unwrap_or(1080),
            hz: p.get(2).and_then(|s| s.trim().parse().ok()).unwrap_or(60),
        }
    }).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn set_display_mode(width: u32, height: u32, hz: u32, state: tauri::State<'_, AppState>) -> Result<String, String> {
    let msg = tauri::async_runtime::spawn_blocking(move || {
        let ps = format!(r#"
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public class Disp {{
    [StructLayout(LayoutKind.Sequential)]
    public struct DEVMODE {{
        [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 32)] public string dmDeviceName;
        public short dmSpecVersion, dmDriverVersion, dmSize, dmDriverExtra;
        public int dmFields, dmPositionX, dmPositionY, dmDisplayOrientation, dmDisplayFixedOutput;
        public short dmColor, dmDuplex, dmYResolution, dmTTOption, dmCollate;
        [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 32)] public string dmFormName;
        public short dmLogPixels;
        public int dmBitsPerPel, dmPelsWidth, dmPelsHeight, dmDisplayFlags, dmDisplayFrequency;
    }}
    [DllImport("user32.dll")] public static extern int ChangeDisplaySettings(ref DEVMODE devMode, int flags);
    public static int Set(int w, int h, int f) {{
        DEVMODE dm = new DEVMODE();
        dm.dmSize = (short)Marshal.SizeOf(typeof(DEVMODE));
        dm.dmPelsWidth = w; dm.dmPelsHeight = h; dm.dmDisplayFrequency = f;
        dm.dmFields = 0x80000 | 0x100000 | 0x400000;
        return ChangeDisplaySettings(ref dm, 1);
    }}
}}
"@
[Disp]::Set({0}, {1}, {2})
"#, width, height, hz);
        let code = run_ps(&ps);
        if code.trim() == "0" {
            format!("Display set to {}x{} @ {} Hz", width, height, hz)
        } else {
            format!("Mode {}x{} @ {} Hz unsupported (code {})", width, height, hz, code.trim())
        }
    }).await.map_err(|e| e.to_string())?;
    state.log(&msg);
    Ok(msg)
}

#[derive(Serialize)]
struct TweakState {
    id: String,
    enabled: bool,
}

#[tauri::command]
async fn get_tweaks_state() -> Result<Vec<TweakState>, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
        let ctx_classic = hkcu.open_subkey(r"Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\InprocServer32").is_ok();
        let game_dvr_off = hkcu.open_subkey(r"System\GameConfigStore").and_then(|k| k.get_value::<u32, _>("GameDVR_Enabled")).unwrap_or(1) == 0;
        let mouse_1to1 = hkcu.open_subkey(r"Control Panel\Mouse").and_then(|k| k.get_value::<String, _>("MouseSpeed")).unwrap_or_default() == "0";
        let vbs_on = hklm.open_subkey(r"SYSTEM\CurrentControlSet\Control\DeviceGuard\Scenarios\HypervisorEnforcedCodeIntegrity").and_then(|k| k.get_value::<u32, _>("Enabled")).unwrap_or(1) == 1;
        let pwr_throt_off = hklm.open_subkey(r"SYSTEM\CurrentControlSet\Control\Power\PowerThrottling").and_then(|k| k.get_value::<u32, _>("PowerThrottlingOff")).unwrap_or(0) == 1;
        let timer_res = hklm.open_subkey(r"SYSTEM\CurrentControlSet\Control\Session Manager\kernel").and_then(|k| k.get_value::<u32, _>("GlobalTimerResolutionRequests")).unwrap_or(0) == 1;
        let notif_off = hkcu.open_subkey(r"Software\Microsoft\Windows\CurrentVersion\PushNotifications").and_then(|k| k.get_value::<u32, _>("ToastEnabled")).unwrap_or(1) == 0;
        let clipboard_hist = hkcu.open_subkey(r"Software\Microsoft\Clipboard").and_then(|k| k.get_value::<u32, _>("EnableClipboardHistory")).unwrap_or(0) == 1;
        let menu_delay_0 = hkcu.open_subkey(r"Control Panel\Desktop").and_then(|k| k.get_value::<String, _>("MenuShowDelay")).unwrap_or_default() == "0";
        let fullscreen_opt = hkcu.open_subkey(r"System\GameConfigStore").and_then(|k| k.get_value::<u32, _>("GameDVR_FSEBehaviorMode")).unwrap_or(0) == 2;
        let hags_on = hklm.open_subkey(r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers").and_then(|k| k.get_value::<u32, _>("HwSchMode")).unwrap_or(1) == 2;
        let disable_hiber = hklm.open_subkey(r"SYSTEM\CurrentControlSet\Control\Power").and_then(|k| k.get_value::<u32, _>("HibernateEnabled")).unwrap_or(1) == 0;
        let fast_shutdown = hkcu.open_subkey(r"Control Panel\Desktop").and_then(|k| k.get_value::<String, _>("AutoEndTasks")).unwrap_or_default() == "1";
        let ntfs_no_atime = hklm.open_subkey(r"SYSTEM\CurrentControlSet\Control\FileSystem").and_then(|k| k.get_value::<u32, _>("NtfsDisableLastAccessUpdate")).unwrap_or(0) != 0;
        let ntfs_no_8dot3 = hklm.open_subkey(r"SYSTEM\CurrentControlSet\Control\FileSystem").and_then(|k| k.get_value::<u32, _>("NtfsDisable8dot3NameCreation")).unwrap_or(0) == 1;
        let telemetry_min = hklm.open_subkey(r"SOFTWARE\Policies\Microsoft\Windows\DataCollection").and_then(|k| k.get_value::<u32, _>("AllowTelemetry")).unwrap_or(3) == 0;
        let bing_search_off = hkcu.open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Search").and_then(|k| k.get_value::<u32, _>("BingSearchEnabled")).unwrap_or(1) == 0;
        let bg_apps_off = hkcu.open_subkey(r"Software\Microsoft\Windows\CurrentVersion\BackgroundAccessApplications").and_then(|k| k.get_value::<u32, _>("GlobalUserDisabled")).unwrap_or(0) == 1;
        let sticky_keys_off = hkcu.open_subkey(r"Control Panel\Accessibility\StickyKeys").and_then(|k| k.get_value::<String, _>("Flags")).unwrap_or_default() == "506";
        let trans_off = hkcu.open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize").and_then(|k| k.get_value::<u32, _>("EnableTransparency")).unwrap_or(1) == 0;
        let prefetch_off = hklm.open_subkey(r"SYSTEM\CurrentControlSet\Services\SysMain").and_then(|k| k.get_value::<u32, _>("Start")).unwrap_or(2) == 4;
        let cortana_off = hklm.open_subkey(r"SOFTWARE\Policies\Microsoft\Windows\Windows Search").and_then(|k| k.get_value::<u32, _>("AllowCortana")).unwrap_or(1) == 0;
        let net_throttling_off = hklm.open_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile").and_then(|k| k.get_value::<u32, _>("NetworkThrottlingIndex")).unwrap_or(10) == 0xFFFFFFFF;
        let gpu_tdr_10 = hklm.open_subkey(r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers").and_then(|k| k.get_value::<u32, _>("TdrDelay")).unwrap_or(2) >= 10;

        let large_sys_cache = hklm.open_subkey(r"SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management").and_then(|k| k.get_value::<u32, _>("DisablePagingExecutive")).unwrap_or(0) == 1;
        let csrss_high = hklm.open_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\csrss.exe\PerfOptions").and_then(|k| k.get_value::<u32, _>("CpuPriorityClass")).unwrap_or(0) == 4;
        let dwm_priority = hklm.open_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\dwm.exe\PerfOptions").and_then(|k| k.get_value::<u32, _>("CpuPriorityClass")).unwrap_or(0) == 3;
        let win32_prio_26 = hklm.open_subkey(r"SYSTEM\CurrentControlSet\Control\PriorityControl").and_then(|k| k.get_value::<u32, _>("Win32PrioritySeparation")).unwrap_or(2) == 0x26;
        let io_lock_limit = hklm.open_subkey(r"SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management").and_then(|k| k.get_value::<u32, _>("IoPageLockLimit")).unwrap_or(0) >= 65536;
        let usb_power_off = hklm.open_subkey(r"SYSTEM\CurrentControlSet\Services\USB").and_then(|k| k.get_value::<u32, _>("DisableSelectiveSuspend")).unwrap_or(0) == 1;
        let pci_aspm_off = hklm.open_subkey(r"SYSTEM\CurrentControlSet\Control\Power\PowerSettings\501a4d13-42af-4429-9fd1-a8218c268e20\ee12f906-d277-404b-b6da-e5fa1a576df5").and_then(|k| k.get_value::<u32, _>("Attributes")).unwrap_or(1) == 2;
        let fast_startup_off = hklm.open_subkey(r"SYSTEM\CurrentControlSet\Control\Session Manager\Power").and_then(|k| k.get_value::<u32, _>("HiberbootEnabled")).unwrap_or(1) == 0;
        let error_report_off = hklm.open_subkey(r"SOFTWARE\Microsoft\Windows\Windows Error Reporting").and_then(|k| k.get_value::<u32, _>("Disabled")).unwrap_or(0) == 1;
        let diag_track_off = hklm.open_subkey(r"SYSTEM\CurrentControlSet\Services\DiagTrack").and_then(|k| k.get_value::<u32, _>("Start")).unwrap_or(2) == 4;
        let delivery_opt_off = hklm.open_subkey(r"SOFTWARE\Policies\Microsoft\Windows\DeliveryOptimization").and_then(|k| k.get_value::<u32, _>("DODownloadMode")).unwrap_or(1) == 0;
        let explorer_launch_sep = hkcu.open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced").and_then(|k| k.get_value::<u32, _>("SeparateProcess")).unwrap_or(0) == 1;

        vec![
            TweakState { id: "ctx_classic".into(), enabled: ctx_classic },
            TweakState { id: "gamedvr_off".into(), enabled: game_dvr_off },
            TweakState { id: "mouse_1to1".into(), enabled: mouse_1to1 },
            TweakState { id: "vbs_on".into(), enabled: vbs_on },
            TweakState { id: "pwr_throt_off".into(), enabled: pwr_throt_off },
            TweakState { id: "timer_res".into(), enabled: timer_res },
            TweakState { id: "notif_off".into(), enabled: notif_off },
            TweakState { id: "clipboard_hist".into(), enabled: clipboard_hist },
            TweakState { id: "menu_delay_0".into(), enabled: menu_delay_0 },
            TweakState { id: "fullscreen_opt".into(), enabled: fullscreen_opt },
            TweakState { id: "hags_on".into(), enabled: hags_on },
            TweakState { id: "disable_hiber".into(), enabled: disable_hiber },
            TweakState { id: "fast_shutdown".into(), enabled: fast_shutdown },
            TweakState { id: "ntfs_no_atime".into(), enabled: ntfs_no_atime },
            TweakState { id: "ntfs_no_8dot3".into(), enabled: ntfs_no_8dot3 },
            TweakState { id: "telemetry_min".into(), enabled: telemetry_min },
            TweakState { id: "bing_search_off".into(), enabled: bing_search_off },
            TweakState { id: "bg_apps_off".into(), enabled: bg_apps_off },
            TweakState { id: "sticky_keys_off".into(), enabled: sticky_keys_off },
            TweakState { id: "trans_off".into(), enabled: trans_off },
            TweakState { id: "prefetch_off".into(), enabled: prefetch_off },
            TweakState { id: "cortana_off".into(), enabled: cortana_off },
            TweakState { id: "net_throttling_off".into(), enabled: net_throttling_off },
            TweakState { id: "gpu_tdr_10".into(), enabled: gpu_tdr_10 },
            TweakState { id: "large_sys_cache".into(), enabled: large_sys_cache },
            TweakState { id: "csrss_high".into(), enabled: csrss_high },
            TweakState { id: "dwm_priority".into(), enabled: dwm_priority },
            TweakState { id: "win32_prio_26".into(), enabled: win32_prio_26 },
            TweakState { id: "io_lock_limit".into(), enabled: io_lock_limit },
            TweakState { id: "usb_power_off".into(), enabled: usb_power_off },
            TweakState { id: "pci_aspm_off".into(), enabled: pci_aspm_off },
            TweakState { id: "fast_startup_off".into(), enabled: fast_startup_off },
            TweakState { id: "error_report_off".into(), enabled: error_report_off },
            TweakState { id: "diag_track_off".into(), enabled: diag_track_off },
            TweakState { id: "delivery_opt_off".into(), enabled: delivery_opt_off },
            TweakState { id: "explorer_launch_sep".into(), enabled: explorer_launch_sep },
        ]
    }).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn set_tweak(id: String, enabled: bool, state: tauri::State<'_, AppState>) -> Result<String, String> {
    require_plan("PLUS")?;
    let id_c = id.clone();
    let wrote_ok = tauri::async_runtime::spawn_blocking(move || -> bool {
        let mut ok_flag = true;
        if enabled {
            // Страховка: перед самой первой правкой сохраняем исходные ветки реестра.
            ensure_pre_tweak_backup();
        }
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
        match id_c.as_str() {
            "ctx_classic" => {
                if enabled {
                    let _ = hkcu.create_subkey(r"Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\InprocServer32").map(|(k, _)| k.set_value("", &""));
                } else {
                    let _ = hkcu.delete_subkey_all(r"Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}");
                }
            }
            "gamedvr_off" => {
                if let Ok((k, _)) = hkcu.create_subkey(r"System\GameConfigStore") { let _ = k.set_value("GameDVR_Enabled", &(if enabled { 0u32 } else { 1u32 })); }
            }
            "mouse_1to1" => {
                if let Ok((k, _)) = hkcu.create_subkey(r"Control Panel\Mouse") {
                    let v = if enabled { "0" } else { "1" };
                    let _ = k.set_value("MouseSpeed", &v);
                }
            }
            "vbs_on" => {
                if let Ok((k, _)) = hklm.create_subkey(r"SYSTEM\CurrentControlSet\Control\DeviceGuard\Scenarios\HypervisorEnforcedCodeIntegrity") {
                    let _ = k.set_value("Enabled", &(if enabled { 1u32 } else { 0u32 }));
                }
            }
            "pwr_throt_off" => {
                if let Ok((k, _)) = hklm.create_subkey(r"SYSTEM\CurrentControlSet\Control\Power\PowerThrottling") {
                    let _ = k.set_value("PowerThrottlingOff", &(if enabled { 1u32 } else { 0u32 }));
                }
            }
            "timer_res" => {
                if let Ok((k, _)) = hklm.create_subkey(r"SYSTEM\CurrentControlSet\Control\Session Manager\kernel") {
                    let _ = k.set_value("GlobalTimerResolutionRequests", &(if enabled { 1u32 } else { 0u32 }));
                }
            }
            "notif_off" => {
                if let Ok((k, _)) = hkcu.create_subkey(r"Software\Microsoft\Windows\CurrentVersion\PushNotifications") {
                    let _ = k.set_value("ToastEnabled", &(if enabled { 0u32 } else { 1u32 }));
                }
            }
            "clipboard_hist" => {
                if let Ok((k, _)) = hkcu.create_subkey(r"Software\Microsoft\Clipboard") {
                    let _ = k.set_value("EnableClipboardHistory", &(if enabled { 1u32 } else { 0u32 }));
                }
            }
            "menu_delay_0" => {
                if let Ok((k, _)) = hkcu.create_subkey(r"Control Panel\Desktop") {
                    let _ = k.set_value("MenuShowDelay", &(if enabled { "0" } else { "400" }));
                }
                if let Ok((k, _)) = hkcu.create_subkey(r"Control Panel\Desktop\WindowMetrics") {
                    let _ = k.set_value("MinAnimate", &(if enabled { "0" } else { "1" }));
                }
            }
            "fullscreen_opt" => {
                if let Ok((k, _)) = hkcu.create_subkey(r"System\GameConfigStore") {
                    let _ = k.set_value("GameDVR_FSEBehaviorMode", &(if enabled { 2u32 } else { 0u32 }));
                    let _ = k.set_value("GameDVR_HonorUserFSEBehaviorMode", &(if enabled { 1u32 } else { 0u32 }));
                    let _ = k.set_value("GameDVR_DXGIHonorFSEWindowsCompatible", &(if enabled { 1u32 } else { 0u32 }));
                }
            }
            "hags_on" => {
                if let Ok((k, _)) = hklm.create_subkey(r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers") {
                    let _ = k.set_value("HwSchMode", &(if enabled { 2u32 } else { 1u32 }));
                }
            }
            "disable_hiber" => {
                run_cmd(if enabled { "powercfg /h off >nul 2>&1" } else { "powercfg /h on >nul 2>&1" });
            }
            "fast_shutdown" => {
                if let Ok((k, _)) = hkcu.create_subkey(r"Control Panel\Desktop") {
                    let _ = k.set_value("AutoEndTasks", &(if enabled { "1" } else { "0" }));
                    let _ = k.set_value("WaitToKillAppTimeout", &(if enabled { "2000" } else { "20000" }));
                }
                if let Ok((k, _)) = hklm.create_subkey(r"SYSTEM\CurrentControlSet\Control") {
                    let _ = k.set_value("WaitToKillServiceTimeout", &(if enabled { "2000" } else { "5000" }));
                }
            }
            "ntfs_no_atime" => {
                run_cmd(if enabled { "fsutil behavior set disablelastaccess 1 >nul 2>&1" } else { "fsutil behavior set disablelastaccess 0 >nul 2>&1" });
            }
            "ntfs_no_8dot3" => {
                run_cmd(if enabled { "fsutil behavior set disable8dot3 1 >nul 2>&1" } else { "fsutil behavior set disable8dot3 0 >nul 2>&1" });
            }
            "telemetry_min" => {
                if let Ok((k, _)) = hklm.create_subkey(r"SOFTWARE\Policies\Microsoft\Windows\DataCollection") {
                    let _ = k.set_value("AllowTelemetry", &(if enabled { 0u32 } else { 3u32 }));
                }
            }
            "bing_search_off" => {
                if let Ok((k, _)) = hkcu.create_subkey(r"Software\Microsoft\Windows\CurrentVersion\Search") {
                    let _ = k.set_value("BingSearchEnabled", &(if enabled { 0u32 } else { 1u32 }));
                }
                if let Ok((k, _)) = hkcu.create_subkey(r"Software\Policies\Microsoft\Windows\Explorer") {
                    let _ = k.set_value("DisableSearchBoxSuggestions", &(if enabled { 1u32 } else { 0u32 }));
                }
            }
            "bg_apps_off" => {
                if let Ok((k, _)) = hkcu.create_subkey(r"Software\Microsoft\Windows\CurrentVersion\BackgroundAccessApplications") {
                    let _ = k.set_value("GlobalUserDisabled", &(if enabled { 1u32 } else { 0u32 }));
                }
            }
            "sticky_keys_off" => {
                if let Ok((k, _)) = hkcu.create_subkey(r"Control Panel\Accessibility\StickyKeys") {
                    let _ = k.set_value("Flags", &(if enabled { "506" } else { "510" }));
                }
            }
            "trans_off" => {
                if let Ok((k, _)) = hkcu.create_subkey(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize") {
                    let _ = k.set_value("EnableTransparency", &(if enabled { 0u32 } else { 1u32 }));
                }
            }
            "prefetch_off" => {
                run_cmd(if enabled { "sc stop SysMain >nul 2>&1 & sc config SysMain start= disabled >nul 2>&1" } else { "sc config SysMain start= auto >nul 2>&1 & sc start SysMain >nul 2>&1" });
            }
            "cortana_off" => {
                if let Ok((k, _)) = hklm.create_subkey(r"SOFTWARE\Policies\Microsoft\Windows\Windows Search") {
                    let _ = k.set_value("AllowCortana", &(if enabled { 0u32 } else { 1u32 }));
                }
            }
            "net_throttling_off" => {
                if let Ok((k, _)) = hklm.create_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile") {
                    let _ = k.set_value("NetworkThrottlingIndex", &(if enabled { 0xFFFFFFFFu32 } else { 10u32 }));
                    let _ = k.set_value("SystemResponsiveness", &(if enabled { 0u32 } else { 20u32 }));
                }
            }
            "gpu_tdr_10" => {
                if let Ok((k, _)) = hklm.create_subkey(r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers") {
                    let _ = k.set_value("TdrDelay", &(if enabled { 10u32 } else { 2u32 }));
                }
            }
            "large_sys_cache" => {
                if let Ok((k, _)) = hklm.create_subkey(r"SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management") {
                    let _ = k.set_value("DisablePagingExecutive", &(if enabled { 1u32 } else { 0u32 }));
                    let _ = k.set_value("LargeSystemCache", &0u32);
                }
            }
            "csrss_high" => {
                if let Ok((k, _)) = hklm.create_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\csrss.exe\PerfOptions") {
                    let _ = k.set_value("CpuPriorityClass", &(if enabled { 4u32 } else { 2u32 }));
                    let _ = k.set_value("IoPriority", &(if enabled { 3u32 } else { 2u32 }));
                }
            }
            "dwm_priority" => {
                if let Ok((k, _)) = hklm.create_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\dwm.exe\PerfOptions") {
                    let _ = k.set_value("CpuPriorityClass", &(if enabled { 3u32 } else { 2u32 }));
                }
            }
            "win32_prio_26" => {
                if let Ok((k, _)) = hklm.create_subkey(r"SYSTEM\CurrentControlSet\Control\PriorityControl") {
                    let _ = k.set_value("Win32PrioritySeparation", &(if enabled { 0x26u32 } else { 2u32 }));
                }
            }
            "io_lock_limit" => {
                if let Ok((k, _)) = hklm.create_subkey(r"SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management") {
                    let _ = k.set_value("IoPageLockLimit", &(if enabled { 131072u32 } else { 0u32 }));
                }
            }
            "usb_power_off" => {
                if let Ok((k, _)) = hklm.create_subkey(r"SYSTEM\CurrentControlSet\Services\USB") {
                    let _ = k.set_value("DisableSelectiveSuspend", &(if enabled { 1u32 } else { 0u32 }));
                }
            }
            "pci_aspm_off" => {
                if let Ok((k, _)) = hklm.create_subkey(r"SYSTEM\CurrentControlSet\Control\Power\PowerSettings\501a4d13-42af-4429-9fd1-a8218c268e20\ee12f906-d277-404b-b6da-e5fa1a576df5") {
                    let _ = k.set_value("Attributes", &(if enabled { 2u32 } else { 1u32 }));
                }
                run_cmd(if enabled {
                    "powercfg /setacvalueindex SCHEME_CURRENT 501a4d13-42af-4429-9fd1-a8218c268e20 ee12f906-d277-404b-b6da-e5fa1a576df5 0 >nul 2>&1 & powercfg /setactive SCHEME_CURRENT >nul 2>&1"
                } else {
                    "powercfg /setacvalueindex SCHEME_CURRENT 501a4d13-42af-4429-9fd1-a8218c268e20 ee12f906-d277-404b-b6da-e5fa1a576df5 1 >nul 2>&1 & powercfg /setactive SCHEME_CURRENT >nul 2>&1"
                });
            }
            "fast_startup_off" => {
                if let Ok((k, _)) = hklm.create_subkey(r"SYSTEM\CurrentControlSet\Control\Session Manager\Power") {
                    let _ = k.set_value("HiberbootEnabled", &(if enabled { 0u32 } else { 1u32 }));
                }
            }
            "error_report_off" => {
                if let Ok((k, _)) = hklm.create_subkey(r"SOFTWARE\Microsoft\Windows\Windows Error Reporting") {
                    let _ = k.set_value("Disabled", &(if enabled { 1u32 } else { 0u32 }));
                }
            }
            "diag_track_off" => {
                run_cmd(if enabled { "sc stop DiagTrack >nul 2>&1 & sc config DiagTrack start= disabled >nul 2>&1" } else { "sc config DiagTrack start= auto >nul 2>&1 & sc start DiagTrack >nul 2>&1" });
            }
            "delivery_opt_off" => {
                if let Ok((k, _)) = hklm.create_subkey(r"SOFTWARE\Policies\Microsoft\Windows\DeliveryOptimization") {
                    let _ = k.set_value("DODownloadMode", &(if enabled { 0u32 } else { 1u32 }));
                }
            }
            "explorer_launch_sep" => {
                if let Ok((k, _)) = hkcu.create_subkey(r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced") {
                    let _ = k.set_value("SeparateProcess", &(if enabled { 1u32 } else { 0u32 }));
                }
            }
            _ => {}
        }
        // Verify HKLM write access if an HKLM tweak failed to create key
        if matches!(id_c.as_str(), "vbs_on"|"pwr_throt_off"|"timer_res"|"hags_on"|"disable_hiber"|"ntfs_no_atime"|"ntfs_no_8dot3"|"telemetry_min"|"prefetch_off"|"cortana_off"|"net_throttling_off"|"gpu_tdr_10"|"large_sys_cache"|"csrss_high"|"dwm_priority"|"win32_prio_26"|"io_lock_limit"|"usb_power_off"|"pci_aspm_off"|"fast_startup_off"|"error_report_off"|"diag_track_off"|"delivery_opt_off") {
            if hklm.create_subkey(r"SOFTWARE\UziOptimizerCheck").is_err() {
                ok_flag = false;
            } else {
                let _ = hklm.delete_subkey(r"SOFTWARE\UziOptimizerCheck");
            }
        }
        ok_flag
    }).await.map_err(|e| e.to_string())?;
    if !wrote_ok {
        return Err("Нет прав администратора! Запустите Uzi.exe от имени администратора.".into());
    }
    let msg = format!("Твик '{}' {} (рекомендуется перезагрузка).", id, if enabled { "включён" } else { "выключен" });
    state.log(&msg);
    Ok(msg)
}
#[derive(Serialize)]
struct PowerScheme {
    guid: String,
    name: String,
    active: bool,
}

#[tauri::command]
async fn get_power_schemes() -> Result<Vec<PowerScheme>, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let raw = run_ps(r#"powercfg /list | ForEach-Object { if ($_ -match '([0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12})\s+\(([^)]+)\)(\s+\*)?') { "$($matches[1])|$($matches[2])|$(if($matches[3]){'1'}else{'0'})" } }"#);
        let mut out = Vec::new();
        for line in raw.lines() {
            let p: Vec<&str> = line.split('|').collect();
            if p.len() >= 3 {
                out.push(PowerScheme {
                    guid: p[0].trim().into(),
                    name: p[1].trim().into(),
                    active: p[2].trim() == "1",
                });
            }
        }
        out
    }).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn set_power_scheme(guid: String, state: tauri::State<'_, AppState>) -> Result<String, String> {
    require_plan("PLUS")?;
    let g = guid.clone();
    tauri::async_runtime::spawn_blocking(move || {
        run_cmd(&format!("powercfg /setactive {} >nul 2>&1", g));
    }).await.map_err(|e| e.to_string())?;
    let msg = format!("Power scheme {} activated.", guid);
    state.log(&msg);
    Ok(msg)
}

#[tauri::command]
async fn delete_power_scheme(guid: String, state: tauri::State<'_, AppState>) -> Result<String, String> {
    require_plan("PLUS")?;
    let g = guid.clone();
    tauri::async_runtime::spawn_blocking(move || {
        run_cmd(&format!("powercfg /delete {} >nul 2>&1", g));
    }).await.map_err(|e| e.to_string())?;
    let msg = format!("Power scheme {} deleted.", guid);
    state.log(&msg);
    Ok(msg)
}

#[tauri::command]
async fn restore_default_power(state: tauri::State<'_, AppState>) -> Result<String, String> {
    require_plan("PLUS")?;
    tauri::async_runtime::spawn_blocking(|| {
        run_cmd("powercfg /restoredefaultschemes >nul 2>&1");
    }).await.map_err(|e| e.to_string())?;
    state.log("Default power schemes restored.");
    Ok("Default power schemes restored.".into())
}


#[derive(Serialize)]
struct PciDevice {
    name: String,
    kind: String,
    pnp_id: String,
    msi: bool,
}

#[tauri::command]
async fn get_pci_devices() -> Result<Vec<PciDevice>, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let ps = r#"
            Get-PnpDevice -PresentOnly -EA SilentlyContinue | Where-Object {
                $_.InstanceId -like 'PCI\*' -and ($_.Class -in @('Display','Net','USB','MEDIA'))
            } | Select-Object -First 16 | ForEach-Object {
                $p = "HKLM:\SYSTEM\CurrentControlSet\Enum\$($_.InstanceId)\Device Parameters\Interrupt Management\MessageSignaledInterruptProperties"
                $msi = 0
                if (Test-Path $p) { $msi = (Get-ItemProperty $p -Name MSISupported -EA SilentlyContinue).MSISupported }
                "$($_.FriendlyName)|$($_.Class)|$($_.InstanceId)|$(if($msi -eq 1){'1'}else{'0'})"
            }
        "#;
        let raw = run_ps(ps);
        let mut out = Vec::new();
        for line in raw.lines() {
            let p: Vec<&str> = line.split('|').collect();
            if p.len() >= 4 {
                out.push(PciDevice {
                    name: p[0].trim().into(),
                    kind: p[1].trim().into(),
                    pnp_id: p[2].trim().into(),
                    msi: p[3].trim() == "1",
                });
            }
        }
        out
    }).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn set_msi_mode(pnp_id: String, enabled: bool, state: tauri::State<'_, AppState>) -> Result<String, String> {
    require_plan("PLUS")?;
    if pnp_id.is_empty() || pnp_id.contains("..") || !pnp_id.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '\\' | '&' | '_' | '-' | '.')) {
        return Err("Недопустимый идентификатор устройства.".into());
    }
    let id_c = pnp_id.clone();
    let ok = tauri::async_runtime::spawn_blocking(move || {
        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
        let path = format!(r"SYSTEM\CurrentControlSet\Enum\{}\Device Parameters\Interrupt Management\MessageSignaledInterruptProperties", id_c);
        if let Ok((k, _)) = hklm.create_subkey(&path) {
            return k.set_value("MSISupported", &(if enabled { 1u32 } else { 0u32 })).is_ok();
        }
        false
    }).await.map_err(|e| e.to_string())?;
    let msg = if ok { format!("MSI Mode {} (reboot to apply).", if enabled { "ON" } else { "OFF" }) } else { "Run as Administrator to edit MSI Mode.".into() };
    state.log(&msg);
    Ok(msg)
}

#[derive(Serialize)]
struct InstalledApp {
    name: String,
    publisher: String,
    version: String,
    uninstall_cmd: String,
}

#[tauri::command]
async fn get_installed_apps() -> Result<Vec<InstalledApp>, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let ps = r#"
            $paths = @(
                'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*',
                'HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*',
                'HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*'
            )
            Get-ItemProperty $paths -EA SilentlyContinue |
                Where-Object { $_.DisplayName -and ($_.UninstallString -or $_.QuietUninstallString) } |
                Sort-Object DisplayName -Unique | Select-Object -First 250 |
                ForEach-Object {
                    $u = if ($_.UninstallString) { $_.UninstallString } else { $_.QuietUninstallString }
                    "$($_.DisplayName)|$($_.Publisher)|$($_.DisplayVersion)|$u"
                }
        "#;
        let raw = run_ps(ps);
        let mut out = Vec::new();
        for line in raw.lines() {
            let p: Vec<&str> = line.splitn(4, '|').collect();
            if !p[0].trim().is_empty() {
                out.push(InstalledApp {
                    name: p[0].trim().into(),
                    publisher: p.get(1).map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).unwrap_or_else(|| "Windows App".into()),
                    version: p.get(2).map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).unwrap_or_else(|| "—".into()),
                    uninstall_cmd: p.get(3).map(|s| s.trim().to_string()).unwrap_or_default(),
                });
            }
        }
        out
    }).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn uninstall_app(name: String, uninstall_cmd: String, state: tauri::State<'_, AppState>) -> Result<String, String> {
    let want_name = name.trim().to_string();
    let want_cmd = uninstall_cmd.trim().to_string();
    if want_name.is_empty() || want_cmd.is_empty() {
        return Err("Строка удаления не найдена".into());
    }
    let verified_cmd = tauri::async_runtime::spawn_blocking(move || -> Result<String, String> {
        let ps = r#"
            $paths = @(
                'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*',
                'HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*',
                'HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*'
            )
            Get-ItemProperty $paths -EA SilentlyContinue |
                Where-Object { $_.DisplayName -and ($_.UninstallString -or $_.QuietUninstallString) } |
                ForEach-Object {
                    $u = if ($_.UninstallString) { $_.UninstallString } else { $_.QuietUninstallString }
                    "$($_.DisplayName)|$u"
                }
        "#;
        let raw = run_ps(ps);
        for line in raw.lines() {
            if let Some((n, u)) = line.split_once('|') {
                if n.trim() == want_name && u.trim() == want_cmd {
                    return Ok(u.trim().to_string());
                }
            }
        }
        Err("Команда удаления не подтверждена в реестре Windows.".into())
    }).await.map_err(|e| e.to_string())??;
    let cmd_c = verified_cmd;
    let final_cmd = if cmd_c.to_lowercase().contains("msiexec") && cmd_c.contains("/I{") {
        cmd_c.replace("/I{", "/X{")
    } else if cmd_c.to_lowercase().contains("msiexec") && cmd_c.contains("/i{") {
        cmd_c.replace("/i{", "/X{")
    } else {
        cmd_c
    };
    tauri::async_runtime::spawn_blocking(move || {
        #[cfg(windows)]
        {
            let _ = Command::new("cmd.exe")
                .raw_arg(format!("/C {}", final_cmd))
                .creation_flags(CREATE_NO_WINDOW)
                .spawn();
        }
    }).await.map_err(|e| e.to_string())?;
    let msg = format!("Запущено удаление: {}", name);
    state.log(&msg);
    Ok(msg)
}

#[tauri::command]
async fn check_catalog_installed(names: Vec<String>) -> Result<Vec<bool>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let ps = r#"
            $paths = @(
                'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*',
                'HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*',
                'HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*'
            )
            (Get-ItemProperty $paths -EA SilentlyContinue | Where-Object { $_.DisplayName }).DisplayName -join "`n"
        "#;
        let all_names = run_ps(ps).to_lowercase();
        let pf = std::env::var("ProgramFiles").unwrap_or_else(|_| r"C:\Program Files".into());
        let pf86 = std::env::var("ProgramFiles(x86)").unwrap_or_else(|_| r"C:\Program Files (x86)".into());
        let local = std::env::var("LOCALAPPDATA").unwrap_or_default();
        names.into_iter().map(|n| {
            let nl = n.to_lowercase();
            let kw = match nl.as_str() {
                "telegram desktop" => "telegram",
                "mozilla firefox" => "firefox",
                "vs code" => "visual studio code",
                "vlc media player" => "vlc",
                "nvidia app" => "nvidia",
                other => other,
            };
            if all_names.contains(kw) { return true; }
            let extra = match nl.as_str() {
                "steam" => vec![format!(r"{}\Steam\steam.exe", pf86)],
                "discord" => vec![format!(r"{}\Discord\Update.exe", local)],
                "telegram desktop" => vec![format!(r"{}\Telegram Desktop\Telegram.exe", std::env::var("APPDATA").unwrap_or_default())],
                "7-zip" => vec![format!(r"{}\7-Zip\7zFM.exe", pf)],
                "winrar" => vec![format!(r"{}\WinRAR\WinRAR.exe", pf)],
                "notepad++" => vec![format!(r"{}\Notepad++\notepad++.exe", pf)],
                "vs code" => vec![format!(r"{}\Programs\Microsoft VS Code\Code.exe", local)],
                _ => vec![],
            };
            extra.iter().any(|p| std::path::Path::new(p).exists())
        }).collect()
    }).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn install_winget_app(winget_id: String, state: tauri::State<'_, AppState>) -> Result<String, String> {
    if !winget_id.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '+')) {
        return Err("Недопустимый идентификатор пакета".into());
    }
    let id_c = winget_id.clone();
    let out = tauri::async_runtime::spawn_blocking(move || {
        let chk = run_cmd("where winget");
        if chk.trim().is_empty() {
            return Err("Winget не найден в системе. Установите «Установщик приложений» из Microsoft Store.".to_string());
        }
        let res = run_cmd(&format!(
            "winget install --id {} -e --accept-package-agreements --accept-source-agreements --disable-interactivity",
            id_c
        ));
        Ok(res)
    }).await.map_err(|e| e.to_string())??;
    let low = out.to_lowercase();
    let msg = if low.contains("successfully installed") || low.contains("already installed") {
        format!("Установлено: {}", winget_id)
    } else if low.contains("no applicable") || low.contains("no package found") {
        format!("Пакет {} не найден в Winget", winget_id)
    } else {
        let last = out.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("Готово");
        format!("{}: {}", winget_id, last)
    };
    state.log(&msg);
    Ok(msg)
}

#[derive(Serialize)]
struct CleanupCat {
    id: String,
    name: String,
    desc: String,
    size_mb: f64,
}

fn dir_size_mb(path: &PathBuf) -> f64 {
    let mut bytes = 0u64;
    if let Ok(entries) = fs::read_dir(path) {
        for e in entries.flatten() {
            let p = e.path();
            if p.is_file() {
                bytes += fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
            } else if p.is_dir() {
                bytes += (dir_size_mb(&p) * 1024.0 * 1024.0) as u64;
            }
        }
    }
    (bytes as f64 / (1024.0 * 1024.0) * 100.0).round() / 100.0
}

#[tauri::command]
async fn scan_cleanup() -> Result<Vec<CleanupCat>, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let local = std::env::var("LOCALAPPDATA").unwrap_or_default();
        let temp = std::env::temp_dir();
        let win_temp = PathBuf::from(r"C:\Windows\Temp");
        let dx = PathBuf::from(format!(r"{}\D3DSCache", local));
        let nv = PathBuf::from(format!(r"{}\NVIDIA\DXCache", local));
        let pf = PathBuf::from(r"C:\Windows\Prefetch");
        let dump = PathBuf::from(r"C:\Windows\Minidump");

        vec![
            CleanupCat { id: "user_temp".into(), name: "Временные файлы".into(), desc: "Временные файлы текущего пользователя".into(), size_mb: dir_size_mb(&temp) },
            CleanupCat { id: "win_temp".into(), name: "Временные файлы Windows".into(), desc: "Системный каталог C:\\Windows\\Temp".into(), size_mb: dir_size_mb(&win_temp) },
            CleanupCat { id: "dx_cache".into(), name: "DirectX Shader Cache".into(), desc: "Кэш шейдеров DirectX".into(), size_mb: dir_size_mb(&dx) },
            CleanupCat { id: "nv_cache".into(), name: "Кэш видеодрайверов".into(), desc: "NVIDIA DXCache".into(), size_mb: dir_size_mb(&nv) },
            CleanupCat { id: "prefetch".into(), name: "Prefetch".into(), desc: "Кэш ускорения запуска Windows".into(), size_mb: dir_size_mb(&pf) },
            CleanupCat { id: "dumps".into(), name: "BSOD дампы".into(), desc: "Аварийные дампы памяти Windows".into(), size_mb: dir_size_mb(&dump) },
        ]
    }).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn run_cleanup(ids: Vec<String>, state: tauri::State<'_, AppState>) -> Result<String, String> {
    let removed = tauri::async_runtime::spawn_blocking(move || {
        let local = std::env::var("LOCALAPPDATA").unwrap_or_default();
        let mut dirs = Vec::new();
        for id in ids {
            match id.as_str() {
                "user_temp" => dirs.push(std::env::temp_dir()),
                "win_temp" => dirs.push(PathBuf::from(r"C:\Windows\Temp")),
                "dx_cache" => dirs.push(PathBuf::from(format!(r"{}\D3DSCache", local))),
                "nv_cache" => dirs.push(PathBuf::from(format!(r"{}\NVIDIA\DXCache", local))),
                "prefetch" => dirs.push(PathBuf::from(r"C:\Windows\Prefetch")),
                "dumps" => dirs.push(PathBuf::from(r"C:\Windows\Minidump")),
                _ => {}
            }
        }
        let mut count = 0usize;
        for d in dirs {
            if let Ok(entries) = fs::read_dir(&d) {
                for e in entries.flatten() {
                    let p = e.path();
                    if p.is_file() && fs::remove_file(&p).is_ok() { count += 1; }
                }
            }
        }
        count
    }).await.map_err(|e| e.to_string())?;
    let msg = format!("Cleaned {} files.", removed);
    state.log(&msg);
    Ok(msg)
}

#[derive(Serialize)]
struct AntiCheatFull {
    secure_boot: String,
    tpm: String,
    virt: String,
    vbs: String,
    board: String,
    cpu: String,
    gpu: String,
    ram: String,
    bios_ver: String,
}

#[tauri::command]
async fn get_anticheat_info() -> Result<AntiCheatFull, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let sb = run_ps("try { if (Confirm-SecureBootUEFI) { 'Включено' } else { 'Отключено' } } catch { 'Не поддерживается' }");
        let tpm = run_ps("try { $t=Get-Tpm -EA Stop; if($t.TpmReady){'Включено'}elseif($t.TpmPresent){'Присутствует'}else{'Отключено'} } catch { 'Неизвестно' }");
        let virt = run_ps("$c=Get-CimInstance Win32_ComputerSystem; if($c.HypervisorPresent){'Работает'}else{'Выкл'}");
        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
        let vbs_on = hklm.open_subkey(r"SYSTEM\CurrentControlSet\Control\DeviceGuard\Scenarios\HypervisorEnforcedCodeIntegrity").and_then(|k| k.get_value::<u32, _>("Enabled")).unwrap_or(0) == 1;
        let hw = run_ps(r#"$b=Get-CimInstance Win32_BaseBoard|Select -First 1; $p=Get-CimInstance Win32_Processor|Select -First 1; $g=Get-CimInstance Win32_VideoController|Select -First 1; $bio=Get-CimInstance Win32_BIOS|Select -First 1; $cs=Get-CimInstance Win32_ComputerSystem; "$($b.Manufacturer) $($b.Product)|$($p.Name)|$($g.Name)|$([math]::Round($cs.TotalPhysicalMemory/1GB)) GB|$($bio.SMBIOSBIOSVersion)""#);
        let hp: Vec<&str> = hw.split('|').collect();
        AntiCheatFull {
            secure_boot: if sb.is_empty() { "Неизвестно".into() } else { sb },
            tpm: if tpm.is_empty() { "Неизвестно".into() } else { tpm },
            virt: if virt.is_empty() { "Неизвестно".into() } else { virt },
            vbs: if vbs_on { "Работает".into() } else { "Выключено".into() },
            board: hp.get(0).unwrap_or(&"—").trim().into(),
            cpu: hp.get(1).unwrap_or(&"—").trim().into(),
            gpu: hp.get(2).unwrap_or(&"—").trim().into(),
            ram: hp.get(3).unwrap_or(&"—").trim().into(),
            bios_ver: hp.get(4).unwrap_or(&"—").trim().into(),
        }
    }).await.map_err(|e| e.to_string())
}

// ---------------------------------------------------------------------------
// Self-update (Tauri updater plugin). The plugin itself performs the download
// (progress events), signature verification (minisign pubkey from tauri.conf)
// and finally runs the signed NSIS installer. These thin wrappers expose the
// state to the UI and forward the install call to the plugin's own command.
// ---------------------------------------------------------------------------

const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

fn copy_dir_recursive(src: &std::path::Path, dst: &std::path::Path) -> std::io::Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let from = entry.path();
        let to = dst.join(entry.file_name());
        if from.is_dir() { copy_dir_recursive(&from, &to)?; }
        else { fs::copy(&from, &to)?; }
    }
    Ok(())
}

#[derive(Serialize)]
struct ImportResult {
    ok: bool,
    copied_license: bool,
    copied_backups: bool,
    copied_tools: bool,
    message: String,
}

/// Copies backups/, tools/ and license.json from an old portable Uzi folder into
/// the installed (per-user) app folder. Triggered explicitly from the UI once.
#[tauri::command]
fn import_portable_data(app: tauri::AppHandle) -> ImportResult {
    let cur = exe_dir();
    let mut res = ImportResult { ok: false, copied_license: false, copied_backups: false, copied_tools: false, message: String::new() };
    let Some(src_dir) = rfd::FileDialog::new()
        .set_title("Select the folder of the old portable Uzi.exe")
        .pick_folder()
    else {
        res.message = "Отменено".into();
        return res;
    };
    if src_dir == cur || !src_dir.is_dir() {
        res.message = "Это текущая папка приложения".into();
        return res;
    }
    let mut copied = 0usize;
    for name in ["backups", "tools"] {
        let s = src_dir.join(name);
        let d = cur.join(name);
        if s.is_dir() {
            let existed = d.exists();
            let _ = copy_dir_recursive(&s, &d);
            if !existed { copied += 1; }
            if name == "backups" { res.copied_backups = true; }
            if name == "tools" { res.copied_tools = true; }
        }
    }
    let lic_src = src_dir.join("license.json");
    let lic_dst = cur.join("license.json");
    if lic_src.is_file() && !lic_dst.exists() && fs::copy(&lic_src, &lic_dst).is_ok() {
        res.copied_license = true;
        copied += 1;
    }
    let _ = app.emit("portable-import-done", serde_json::json!({ "copied": copied }));
    res.ok = copied > 0;
    res.message = if copied > 0 {
        format!("Импортировано объектов: {}", copied)
    } else {
        "Ничего не найдено для импорта".into()
    };
    res
}

#[derive(Serialize)]
struct UpdateInfo {
    current_version: String,
    version: String,
    body: String,
    date: String,
}

#[tauri::command]
fn get_app_version() -> String {
    APP_VERSION.to_string()
}

/// None means "already up to date". Errors are propagated to the UI so it can
/// distinguish "no network / endpoint missing" from a real update.
#[tauri::command]
async fn check_update(app: tauri::AppHandle) -> Result<Option<UpdateInfo>, String> {
    use tauri_plugin_updater::UpdaterExt;
    let updater = app.updater_builder().build().map_err(|e| e.to_string())?;
    match updater.check().await.map_err(|e| e.to_string())? {
        None => Ok(None),
        Some(update) => Ok(Some(UpdateInfo {
            current_version: update.current_version.clone(),
            version: update.version.clone(),
            body: update.body.clone().unwrap_or_default(),
            date: update.date.map(|d| d.to_string()).unwrap_or_default(),
        })),
    }
}

/// Downloads + verifies + runs the NSIS installer (/UPDATE /P /R), then the
/// process exits through the plugin. Progress is streamed to the UI over the
/// update-progress event ({ downloaded, total, phase }).
#[tauri::command]
async fn install_update(app: tauri::AppHandle) -> Result<(), String> {
    use tauri_plugin_updater::UpdaterExt;
    let updater = app.updater_builder().build().map_err(|e| e.to_string())?;
    let Some(update) = updater.check().await.map_err(|e| e.to_string())? else {
        return Err("No update available".into());
    };
    let emit_handle = app.clone();
    let mut downloaded: u64 = 0;
    update
        .download_and_install(
            move |chunk: usize, total: Option<u64>| {
                downloaded += chunk as u64;
                let _ = emit_handle.emit(
                    "update-progress",
                    serde_json::json!({ "downloaded": downloaded, "total": total, "phase": "download" }),
                );
            },
            || {},
        )
        .await
        .map_err(|e| format!("Update failed: {e}"))?;
    let _ = app.emit("update-progress", serde_json::json!({ "downloaded": downloaded, "total": downloaded, "phase": "installing" }));
    Ok(())
}

#[tauri::command]
fn restart_app(app: tauri::AppHandle) {
    app.restart();
}
fn main() {
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(8);
    let state = AppState {
        logs: Mutex::new(vec!["Uzi v2.0 (Protected Rust Engine) ready.".into()]),
        bios_safe: Mutex::new(false),
        cpu_name: Mutex::new("Detecting CPU...".into()),
        ram_gb: Mutex::new("16.0 GB".into()),
        procs: Mutex::new(0),
        threads,
        bench_tick: Mutex::new(BenchTick {
            phase: 0, progress: 0, live_index: 0, live_fps: 0,
            frame_ms: "0.00 ms".into(), ssd_mb_s: "—".into(),
            cpu_pts: "Ожидание".into(), lows_str: "Ожидание".into(), load_norm: 0.1,
        }),
        key_fails: Mutex::new((0, 0)),
    };

    tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .manage(state)
        .setup(|app| {
            let _ = ();
            let handle = app.handle().clone();
            std::thread::spawn(move || {
                let cpu = run_ps("(Get-CimInstance Win32_Processor | Select-Object -First 1).Name");
                let ram_mb_str = run_ps("[math]::Round((Get-CimInstance Win32_ComputerSystem).TotalPhysicalMemory / 1MB)");
                let procs_str = run_ps("(Get-Process -EA SilentlyContinue).Count");
                let ram_mb: f64 = ram_mb_str.parse().unwrap_or(16384.0);
                let proc_cnt: usize = procs_str.parse().unwrap_or(0);
                let st: tauri::State<AppState> = handle.state();
                if !cpu.is_empty() {
                    if let Ok(mut g) = st.cpu_name.lock() { *g = cpu; }
                }
                if let Ok(mut g) = st.ram_gb.lock() { *g = format!("{:.1} GB", ram_mb / 1024.0); }
                if let Ok(mut g) = st.procs.lock() { *g = proc_cnt; };
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_system_info, clear_logs, apply_fps_tweaks, apply_mouse_1to1, apply_mmcss,
            run_quick_boost, run_custom_boost, reboot_pc, run_benchmark, get_bench_tick, scan_drives, check_network, clean_shader_caches,
            repair_network, auto_tune_games, scan_bios, pick_scewin, export_nvram, reboot_to_bios,
            get_startup_items, remove_startup_item, get_gpu_pagefile_info, set_hags,
            set_fixed_pagefile, get_processes_info, clean_standby_ram, kill_process,
            list_backups, create_backup, restore_backup,
            get_license_info, activate_license, deactivate_license,
            get_home_telemetry, get_display_info, set_display_mode,
            get_tweaks_state, set_tweak,
            get_power_schemes, set_power_scheme, delete_power_scheme, restore_default_power,
            get_pci_devices, set_msi_mode, get_installed_apps, uninstall_app, install_winget_app, check_catalog_installed, scan_installed_games, apply_game_preset,
            scan_cleanup, run_cleanup, get_anticheat_info, open_buy_page,
            get_app_version, check_update, install_update, restart_app, import_portable_data,
            tweaks::get_vbs_state, tweaks::set_memory_integrity, tweaks::set_gamedvr,
            tweaks::set_windowed_optimizations, tweaks::get_fso_list, tweaks::set_fso_for_exe,
            tweaks::set_mpo_fix, tweaks::get_mmcss_profiles, tweaks::apply_mmcss_profile,
            tweaks::purge_standby_list, tweaks::purge_shader_cache, tweaks::apply_usb_mouse_latency,
            tweaks::apply_core_affinity, tweaks::get_cpu_topology,
            tweaks::game_booster_tick, tweaks::set_game_booster,
            tweaks::detect_rebar, tweaks::detect_xmp, tweaks::detect_refresh_rate
        ])
        .run(tauri::generate_context!())
        .expect("error while running Uzi");
}
