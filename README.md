# Uzi v1.9 — System Optimizer for Windows 10 / 11

A native system optimizer and diagnostics suite built with **Rust + Tauri**.

## Key features

### Core functionality (FREE)
- **Performance benchmark** — multithreaded stress test of CPU, RAM bandwidth and NVMe/SSD.
- **Disk health** — monitoring of SMART, temperature, remaining life and TRIM status.
- **Anti-Cheat check** — diagnostics of TPM 2.0, Secure Boot and VBS/HVCI.
- **Monitoring and utilities** — processes, display, network diagnostics/reset, "Mouse 1:1", software catalog (Winget) and an uninstall manager.

### Advanced optimization (PLUS)
- **36 safe Windows tweaks** — scheduler, input lag, DWM, USB/PCIe power, NTFS and telemetry disabling without risks to networking or Windows Update.
- **HAGS GPU and page file** — hardware-accelerated GPU scheduling management and a fixed pagefile size.
- **Power and interrupts** — manage `powercfg` schemes and MSI Mode for GPU/NIC/USB.
- **Startup and cleanup** — manage startup entries, clean Standby RAM, shader cache and temporary files.

### Esports and system (MAX)
- **6 game profiles** — auto-detect installed games (CS2, Valorant, RobRun, Dota 2, Fortnite, Rust), NVIDIA 3D presets and launch parameters.
- **BIOS / UEFI NVRAM (`SCEWIN`)** — export and edit NVRAM on supported desktop AMI boards (with automatic protection against running on laptops and OEM PCs).
- **Backups** — create and restore registry and power scheme snapshots.

## Installation and launch
1. Go to the **[Releases](../../releases)** section and download the latest `Uzi.exe`.
2. Run `Uzi.exe` as administrator.
3. On first launch, Windows SmartScreen may warn about an unsigned file — click **"More info" → "Run anyway"**.

## Requirements
- **OS:** Windows 10 (x64) / Windows 11 (x64)
- **WebView2:** included in Windows 11 and most Windows 10 builds (install it from [Microsoft's website](https://developer.microsoft.com/en-us/microsoft-edge/webview2/) if needed).
- NVRAM features require the external `SCEWINx64.exe` utility (not bundled).

## License
This project is distributed under the MIT License. See [LICENSE](LICENSE).
