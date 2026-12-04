@echo off
chcp 65001 >nul
cd /d "%~dp0"
where cargo >nul 2>&1
if errorlevel 1 (
    echo [OSHIBKA] Ne naiden Rust / Cargo! Ustanovite https://rustup.rs/ i VS C++ Build Tools.
    pause
    exit /b 1
)
echo [1/2] Proverka tauri-cli...
cargo tauri --version >nul 2>&1
if errorlevel 1 cargo install tauri-cli
echo [2/2] Sborka Uzi.exe (Rust + Tauri Release)...
cargo tauri build --no-bundle
if errorlevel 1 (
    pause
    exit /b 1
)
copy /y "target\release\uzi.exe" "Uzi.exe" >nul
echo [OK] Gotovo! Zapusk Uzi.exe...
start "" "Uzi.exe"
