param([string]$Version)
$ErrorActionPreference = 'Stop'
Set-Location -LiteralPath $PSScriptRoot

function Fail($m){ Write-Host "[ОШИБКА] $m" -ForegroundColor Red; exit 1 }

Write-Host "============================================" -ForegroundColor Cyan
Write-Host "  Uzi — выпуск новой версии" -ForegroundColor Cyan
Write-Host "============================================" -ForegroundColor Cyan

if (-not $Version) { $Version = Read-Host "Новая версия (например 2.1.0)" }
if ($Version -notmatch '^\d+\.\d+\.\d+$') { Fail "Версия должна быть в формате X.Y.Z (например 2.1.0)" }

Write-Host "`n[1/5] Запись версии $Version в Cargo.toml / tauri.conf.json / Cargo.lock..."
$cargo = Get-Content -LiteralPath Cargo.toml -Raw
$cargo = [regex]::Replace($cargo, '(?m)^version = "[^"]+"', ('version = "' + $Version + '"'), 1)
Set-Content -LiteralPath Cargo.toml -Value $cargo -NoNewline

$conf = Get-Content -LiteralPath tauri.conf.json -Raw
$conf = [regex]::Replace($conf, '"version": "[^"]+"', ('"version": "' + $Version + '"'), 1)
Set-Content -LiteralPath tauri.conf.json -Value $conf -NoNewline

$lock = Get-Content -LiteralPath Cargo.lock -Raw
$lock = [regex]::Replace($lock, '(name = "uzi"\r?\nversion = ")[^"]+(")', ('${1}' + $Version + '${2}'))
Set-Content -LiteralPath Cargo.lock -Value $lock -NoNewline

Write-Host "[2/5] Проверка совпадения версий..."
$a = ([regex]::Match((Get-Content Cargo.toml -Raw), '(?m)^version = "([^"]+)"')).Groups[1].Value
$b = (Get-Content tauri.conf.json -Raw | ConvertFrom-Json).version
if ($a -ne $b) { Fail "Cargo.toml=$a, tauri.conf.json=$b — версии не совпадают" }
Write-Host "      OK: $a" -ForegroundColor Green

Write-Host "[3/5] cargo check..."
cargo check --quiet
if ($LASTEXITCODE -ne 0) { Fail "cargo check не прошёл" }

Write-Host "[4/5] Коммит и тег v$Version..."
git add -A
git commit -m "Bump version to $Version"
if ($LASTEXITCODE -ne 0) { Fail "git commit не удался" }
git tag "v$Version"
if ($LASTEXITCODE -ne 0) { Fail "не удалось создать тег v$Version (возможно, уже существует)" }

Write-Host "[5/5] Пуш в GitHub (запустит CI)..."
git push origin main
if ($LASTEXITCODE -ne 0) { Fail "git push main не удался" }
git push origin "v$Version"
if ($LASTEXITCODE -ne 0) { Fail "git push тега не удался" }

Write-Host "`n============================================" -ForegroundColor Green
Write-Host "  ГОТОВО! Отправлен тег v$Version" -ForegroundColor Green
Write-Host "  CI соберёт релиз ~10 минут:" -ForegroundColor Green
Write-Host "  https://github.com/god4k785-source/Uzi/releases" -ForegroundColor Green
Write-Host "============================================" -ForegroundColor Green
