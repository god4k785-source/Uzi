<#
.SYNOPSIS
  Публикатор обновлений Uzi.

.DESCRIPTION
  Берёт обновлённый исходник (main.rs / index.html / папку / zip), кладёт его на место,
  поднимает версию в Cargo.toml + tauri.conf.json + Cargo.lock, проверяет сборку,
  коммитит, ставит тег vX.Y.Z и пушит в GitHub.
  Тег запускает .github/workflows/release.yml: CI собирает NSIS-установщик,
  подписывает его и публикует релиз + latest.json, откуда приложение обновляется само.

.EXAMPLE
  .\UziPublisher.ps1
  Открывает окно: перетащить файл, выбрать версию, нажать «Опубликовать».

.EXAMPLE
  .\UziPublisher.ps1 -NoGui -Source .\main.rs -Bump patch
  Без окна: положить src\main.rs, поднять patch-версию и опубликовать.

.EXAMPLE
  .\UziPublisher.ps1 -NoGui -Source .\ui\index.html -Bump minor -DryRun
  Прогон без коммита и пуша: показать, что было бы сделано.
#>
[CmdletBinding()]
param(
    [string]$Source,
    [ValidateSet('patch', 'minor', 'major', 'none')]
    [string]$Bump = 'patch',
    [string]$Version,
    [switch]$DryRun,
    [switch]$NoPush,
    [switch]$NoBuild,
    [switch]$NoGui
)

$ErrorActionPreference = 'Stop'

# --- Пути и состояние --------------------------------------------------------

$script:ScriptDir = if ($PSScriptRoot) { $PSScriptRoot } else { (Get-Location).Path }
$script:RepoRoot = Split-Path -Parent $script:ScriptDir
$script:LogBox = $null
$script:LogText = ''
$script:Busy = $false

$script:KnownTargets = @{
    'src\main.rs'                 = 'main.rs'
    'ui\index.html'               = 'index.html'
    'ui\i18n-en.js'               = 'i18n-en.js'
    'build.rs'                    = 'build.rs'
    'tauri.conf.json'             = 'tauri.conf.json'
    'capabilities\default.json'   = 'default.json'
}

$script:ReleasesUrl = 'https://github.com/god4k785-source/Uzi/releases'

# --- Логирование -------------------------------------------------------------

function Write-Step {
    param([string]$Message, [string]$Level = 'info')

    $prefix = switch ($Level) {
        'ok'    { '[ OK ]' }
        'warn'  { '[ !! ]' }
        'error' { '[ERR ]' }
        default { '[ .. ]' }
    }
    $line = '{0} {1}' -f $prefix, $Message
    $script:LogText += $line + [Environment]::NewLine

    if ($script:LogBox) {
        $script:LogBox.AppendText($line + [Environment]::NewLine)
        $script:LogBox.SelectionStart = $script:LogBox.TextLength
        $script:LogBox.ScrollToCaret()
        [System.Windows.Forms.Application]::DoEvents()
    } else {
        $color = switch ($Level) {
            'ok'    { 'Green' }
            'warn'  { 'Yellow' }
            'error' { 'Red' }
            default { 'Gray' }
        }
        Write-Host $line -ForegroundColor $color
    }
}

# --- Версия ------------------------------------------------------------------

function Get-CurrentVersion {
    $cargoPath = Join-Path $script:RepoRoot 'Cargo.toml'
    $match = [regex]::Match((Get-Content -LiteralPath $cargoPath -Raw), '(?m)^version = "([^"]+)"')
    if (-not $match.Success) { throw 'Не удалось прочитать version из Cargo.toml' }
    $match.Groups[1].Value
}

function Get-NextVersion {
    param([string]$Current, [string]$Kind, [string]$Explicit)

    if ($Kind -eq 'none') {
        if (-not $Explicit) { throw 'При -Bump none нужно указать -Version' }
        if ($Explicit -notmatch '^\d+\.\d+\.\d+$') { throw "Версия должна быть вида X.Y.Z, получено: $Explicit" }
        return $Explicit
    }
    if ($Current -notmatch '^(\d+)\.(\d+)\.(\d+)$') { throw "Текущая версия не в формате X.Y.Z: $Current" }

    $major = [int]$Matches[1]
    $minor = [int]$Matches[2]
    $patch = [int]$Matches[3]

    switch ($Kind) {
        'major' { $major++; $minor = 0; $patch = 0 }
        'minor' { $minor++; $patch = 0 }
        default { $patch++ }
    }
    '{0}.{1}.{2}' -f $major, $minor, $patch
}

function Set-ProjectVersion {
    param([string]$NewVersion)

    $cargoPath = Join-Path $script:RepoRoot 'Cargo.toml'
    $cargo = Get-Content -LiteralPath $cargoPath -Raw
    $cargo = [regex]::Replace($cargo, '(?m)^version = "[^"]+"', ('version = "' + $NewVersion + '"'), 1)
    [System.IO.File]::WriteAllText($cargoPath, $cargo)

    $confPath = Join-Path $script:RepoRoot 'tauri.conf.json'
    $conf = Get-Content -LiteralPath $confPath -Raw
    $conf = [regex]::Replace($conf, '"version": "[^"]+"', ('"version": "' + $NewVersion + '"'), 1)
    [System.IO.File]::WriteAllText($confPath, $conf)

    $lockPath = Join-Path $script:RepoRoot 'Cargo.lock'
    if (Test-Path -LiteralPath $lockPath) {
        $lock = Get-Content -LiteralPath $lockPath -Raw
        $lock = [regex]::Replace($lock, '(name = "uzi"\r?\nversion = ")[^"]+(")', ('${1}' + $NewVersion + '${2}'))
        [System.IO.File]::WriteAllText($lockPath, $lock)
    }

    Write-Step "Версия записана: $NewVersion (Cargo.toml, tauri.conf.json, Cargo.lock)" 'ok'
}
# --- Исходник: что куда кладём -----------------------------------------------

function Get-CanonicalTarget {
    param([string]$RelativePath)

    $normalized = $RelativePath.Replace('/', '\').TrimStart('\')
    foreach ($known in $script:KnownTargets.Keys) {
        if ($normalized -ieq $known) { return $known }
        if ($normalized -like ('*\' + $known)) {
            # zip/папка с корневой папкой внутри: «UziOptim\src\main.rs»
            return $known
        }
    }
    # одиночный файл без пути
    foreach ($known in $script:KnownTargets.Keys) {
        if ($normalized -ieq $script:KnownTargets[$known]) { return $known }
    }
    return $null
}

function Expand-SourceArchive {
    param([string]$ArchivePath)

    $tempDir = Join-Path ([System.IO.Path]::GetTempPath()) ('uzi_pub_' + [Guid]::NewGuid().ToString('N'))
    New-Item -ItemType Directory -Path $tempDir -Force | Out-Null
    Expand-Archive -LiteralPath $ArchivePath -DestinationPath $tempDir -Force
    return $tempDir
}

function Resolve-SourceFiles {
    <#  Возвращает список @{ Source = <полный путь>; Target = <путь в репозитории> }  #>
    param([string]$Path)

    if ([string]::IsNullOrWhiteSpace($Path)) { throw 'Не указан исходник.' }
    if (-not (Test-Path -LiteralPath $Path)) { throw "Файл или папка не найдены: $Path" }

    $full = (Resolve-Path -LiteralPath $Path).Path
    $result = New-Object System.Collections.ArrayList
    $cleanup = @()

    if (Test-Path -LiteralPath $full -PathType Leaf) {
        $extension = [System.IO.Path]::GetExtension($full).ToLowerInvariant()
        if ($extension -eq '.zip') {
            $temp = Expand-SourceArchive -ArchivePath $full
            $cleanup += $temp
            $baseDir = $temp
        } else {
            $target = Get-CanonicalTarget -RelativePath ([System.IO.Path]::GetFileName($full))
            if (-not $target) {
                throw ("Не знаю, куда положить «{0}». Поддерживаются: main.rs, index.html, i18n-en.js, build.rs, tauri.conf.json, capabilities/default.json, .zip или папка." -f [System.IO.Path]::GetFileName($full))
            }
            $null = $result.Add([pscustomobject]@{ Source = $full; Target = $target })
            return [pscustomobject]@{ Files = $result; Cleanup = $cleanup }
        }
    } else {
        $baseDir = $full
    }

    foreach ($file in (Get-ChildItem -LiteralPath $baseDir -Recurse -File)) {
        $relative = $file.FullName.Substring($baseDir.Length).TrimStart('\', '/')
        $target = Get-CanonicalTarget -RelativePath $relative
        if ($target) {
            $null = $result.Add([pscustomobject]@{ Source = $file.FullName; Target = $target })
        }
    }

    if ($result.Count -eq 0) {
        throw 'В указанном источнике не найдено ни одного знакомого файла (src\main.rs, ui\index.html, ui\i18n-en.js...).'
    }
    return [pscustomobject]@{ Files = $result; Cleanup = $cleanup }
}

function Copy-SourceFiles {
    param($Resolved)

    foreach ($item in $Resolved.Files) {
        $destination = Join-Path $script:RepoRoot $item.Target
        $destinationDir = Split-Path -Parent $destination
        if (-not (Test-Path -LiteralPath $destinationDir)) {
            New-Item -ItemType Directory -Path $destinationDir -Force | Out-Null
        }
        Copy-Item -LiteralPath $item.Source -Destination $destination -Force
        $sizeKb = [math]::Round((Get-Item -LiteralPath $destination).Length / 1KB, 1)
        Write-Step ("{0} -> {1} ({2} КБ)" -f [System.IO.Path]::GetFileName($item.Source), $item.Target, $sizeKb) 'ok'
    }
}

# --- Проверка сборки ----------------------------------------------------------

function Invoke-ProcessLogged {
    <#  Запускает процесс, построчно выводит его stdout в лог. Возвращает код выхода.  #>
    param([string]$FilePath, [string[]]$Arguments, [string]$WorkingDirectory)

    $outFile = Join-Path ([System.IO.Path]::GetTempPath()) ('uzi_out_' + [Guid]::NewGuid().ToString('N') + '.log')
    $errFile = Join-Path ([System.IO.Path]::GetTempPath()) ('uzi_err_' + [Guid]::NewGuid().ToString('N') + '.log')

    $processArgs = @{
        FilePath               = $FilePath
        ArgumentList           = $Arguments
        WorkingDirectory       = $WorkingDirectory
        RedirectStandardOutput = $outFile
        RedirectStandardError  = $errFile
        NoNewWindow            = $true
        PassThru               = $true
    }
    $process = Start-Process @processArgs

    $reported = 0
    while (-not $process.HasExited) {
        Start-Sleep -Milliseconds 250
        if ($script:LogBox) { [System.Windows.Forms.Application]::DoEvents() }
        if (Test-Path -LiteralPath $outFile) {
            $lines = @(Get-Content -LiteralPath $outFile -ErrorAction SilentlyContinue)
            for ($i = $reported; $i -lt $lines.Count; $i++) {
                Write-Step $lines[$i]
            }
            $reported = $lines.Count
        }
    }
    $process.WaitForExit()

    if (Test-Path -LiteralPath $outFile) {
        $lines = @(Get-Content -LiteralPath $outFile -ErrorAction SilentlyContinue)
        for ($i = $reported; $i -lt $lines.Count; $i++) { Write-Step $lines[$i] }
    }
    if (Test-Path -LiteralPath $errFile) {
        $errLines = @(Get-Content -LiteralPath $errFile -ErrorAction SilentlyContinue | Where-Object { $_.Trim() })
        foreach ($line in $errLines) { Write-Step $line 'warn' }
    }

    Remove-Item -LiteralPath $outFile, $errFile -Force -ErrorAction SilentlyContinue
    return $process.ExitCode
}

function Test-ProjectBuild {
    Write-Step 'cargo check (проверка, что новый исходник компилируется)...'
    $code = Invoke-ProcessLogged -FilePath 'cmd.exe' -Arguments @('/c', 'cargo check --message-format short 2>&1') -WorkingDirectory $script:RepoRoot
    if ($code -ne 0) {
        throw "cargo check завершился с кодом $code — публикация остановлена, в репозитории ничего не закоммичено."
    }
    Write-Step 'Сборка проходит.' 'ok'
}

# --- Git ---------------------------------------------------------------------

function Invoke-GitRaw {
    <#  Запускает git и возвращает код выхода вместе с текстом вывода.
        stderr переводится в строки: git пишет туда прогресс, и при
        $ErrorActionPreference = 'Stop' это иначе выглядело бы как ошибка.  #>
    param([string[]]$Arguments)

    $previous = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    try {
        $lines = & git -C $script:RepoRoot @Arguments 2>&1 | ForEach-Object { $_.ToString() }
        $code = $LASTEXITCODE
    } finally {
        $ErrorActionPreference = $previous
    }
    return [pscustomobject]@{ Code = $code; Lines = @($lines) }
}

function Invoke-Git {
    param([string[]]$Arguments)

    $result = Invoke-GitRaw -Arguments $Arguments
    foreach ($line in $result.Lines) {
        if ($line -and $line.Trim()) { Write-Step ('git ' + $Arguments[0] + ': ' + $line.Trim()) }
    }
    if ($result.Code -ne 0) {
        throw ("git {0} завершился с кодом {1}" -f ($Arguments -join ' '), $result.Code)
    }
    return $result.Lines
}

function Assert-GitReady {
    if (-not (Test-Path -LiteralPath (Join-Path $script:RepoRoot '.git'))) {
        throw "В папке нет git-репозитория: $script:RepoRoot"
    }
    if ((Invoke-GitRaw -Arguments @('rev-parse', '--is-inside-work-tree')).Code -ne 0) {
        throw 'git не видит рабочий каталог.'
    }

    $remoteResult = Invoke-GitRaw -Arguments @('remote', 'get-url', 'origin')
    $remote = ($remoteResult.Lines -join '').Trim()
    if ($remoteResult.Code -ne 0 -or -not $remote) { throw 'Не настроен remote origin.' }
    Write-Step "Репозиторий: $remote" 'ok'
}

function Test-TagExists {
    param([string]$TagName)
    $result = Invoke-GitRaw -Arguments @('rev-parse', '--verify', '--quiet', ('refs/tags/' + $TagName))
    return ($result.Code -eq 0)
}
# --- Публикация ---------------------------------------------------------------

function Invoke-Publish {
    param(
        [string]$SourcePath,
        [string]$BumpKind,
        [string]$ExplicitVersion,
        [bool]$DryRunMode,
        [bool]$SkipBuild,
        [bool]$SkipPush
    )

    $resolved = Resolve-SourceFiles -Path $SourcePath
    try {
        Assert-GitReady

        $current = Get-CurrentVersion
        $next = Get-NextVersion -Current $current -Kind $BumpKind -Explicit $ExplicitVersion
        $tag = 'v' + $next
        Write-Step "Версия: $current -> $next, тег $tag"

        if (Test-TagExists -TagName $tag) {
            throw "Тег $tag уже существует. Поднимите версию другим шагом (minor/major) или укажите свою."
        }

        Write-Step 'Файлы к замене:'
        foreach ($item in $resolved.Files) { Write-Step ("  {0}  ->  {1}" -f $item.Source, $item.Target) }

        if ($DryRunMode) {
            Write-Step 'DRY RUN: файлы не копировались, версия не менялась, git не трогали.' 'warn'
            return
        }

        Copy-SourceFiles -Resolved $resolved
        Set-ProjectVersion -NewVersion $next

        if (-not $SkipBuild) { Test-ProjectBuild }
        else { Write-Step 'cargo check пропущен (-NoBuild).' 'warn' }

        $status = (Invoke-GitRaw -Arguments @('status', '--porcelain')).Lines -join "`n"
        if (-not $status.Trim()) {
            throw 'Изменений нет: исходник совпадает с тем, что уже лежит в репозитории. Версию всё равно не трогаем.'
        }

        Invoke-Git -Arguments @('add', '-A') | Out-Null
        $message = "Release $tag" + "`n`n" + "Обновлён исходник, версия поднята до $next."
        Invoke-Git -Arguments @('commit', '-m', $message) | Out-Null
        Invoke-Git -Arguments @('tag', $tag) | Out-Null

        if ($SkipPush) {
            Write-Step "Готово локально. Отправить вручную:" 'warn'
            Write-Step "  git push origin main" 'warn'
            Write-Step "  git push origin $tag" 'warn'
            return
        }

        Invoke-Git -Arguments @('push', 'origin', 'main') | Out-Null
        Invoke-Git -Arguments @('push', 'origin', $tag) | Out-Null

        Write-Step "Тег $tag отправлен на GitHub." 'ok'
        Write-Step "CI соберёт и опубликует релиз за ~10 минут: $script:ReleasesUrl" 'ok'
    } finally {
        foreach ($tempDir in $resolved.Cleanup) {
            Remove-Item -LiteralPath $tempDir -Recurse -Force -ErrorAction SilentlyContinue
        }
    }
}

# --- Окно --------------------------------------------------------------------

function Show-PublisherGui {
    Add-Type -AssemblyName System.Windows.Forms
    Add-Type -AssemblyName System.Drawing

    $bg = [System.Drawing.Color]::FromArgb(15, 16, 20)
    $panelBg = [System.Drawing.Color]::FromArgb(22, 23, 30)
    $textColor = [System.Drawing.Color]::FromArgb(232, 233, 240)
    $mutedColor = [System.Drawing.Color]::FromArgb(140, 145, 160)
    $accent = [System.Drawing.Color]::FromArgb(61, 220, 132)
    $accentDark = [System.Drawing.Color]::FromArgb(24, 121, 78)

    $form = New-Object System.Windows.Forms.Form
    $form.Text = 'Uzi — публикация обновления'
    $form.Size = New-Object System.Drawing.Size(780, 660)
    $form.StartPosition = 'CenterScreen'
    $form.BackColor = $bg
    $form.ForeColor = $textColor
    $form.FormBorderStyle = 'FixedSingle'
    $form.MaximizeBox = $false
    $form.AllowDrop = $true
    $form.Font = New-Object System.Drawing.Font('Segoe UI', 9)

    $title = New-Object System.Windows.Forms.Label
    $title.Text = 'Публикация обновления Uzi'
    $title.Font = New-Object System.Drawing.Font('Segoe UI', 15, [System.Drawing.FontStyle]::Bold)
    $title.ForeColor = $textColor
    $title.Location = New-Object System.Drawing.Point(20, 16)
    $title.AutoSize = $true
    $form.Controls.Add($title)

    $subtitle = New-Object System.Windows.Forms.Label
    $subtitle.Text = "Репозиторий: $script:RepoRoot"
    $subtitle.Font = New-Object System.Drawing.Font('Segoe UI', 8)
    $subtitle.ForeColor = $mutedColor
    $subtitle.Location = New-Object System.Drawing.Point(22, 48)
    $subtitle.AutoSize = $true
    $form.Controls.Add($subtitle)

    $dropZone = New-Object System.Windows.Forms.Panel
    $dropZone.Location = New-Object System.Drawing.Point(20, 76)
    $dropZone.Size = New-Object System.Drawing.Size(724, 96)
    $dropZone.BackColor = $panelBg
    $dropZone.AllowDrop = $true
    $dropZone.BorderStyle = 'FixedSingle'
    $form.Controls.Add($dropZone)

    $dropLabel = New-Object System.Windows.Forms.Label
    $dropLabel.Text = "Перетащите сюда обновлённый исходник`nmain.rs · index.html · i18n-en.js · папку · .zip"
    $dropLabel.Font = New-Object System.Drawing.Font('Segoe UI', 10)
    $dropLabel.ForeColor = $mutedColor
    $dropLabel.TextAlign = 'MiddleCenter'
    $dropLabel.Dock = 'Fill'
    $dropLabel.AllowDrop = $true
    $dropZone.Controls.Add($dropLabel)

    $sourceBox = New-Object System.Windows.Forms.TextBox
    $sourceBox.Location = New-Object System.Drawing.Point(20, 182)
    $sourceBox.Size = New-Object System.Drawing.Size(560, 24)
    $sourceBox.ReadOnly = $true
    $sourceBox.BackColor = $panelBg
    $sourceBox.ForeColor = $textColor
    $sourceBox.BorderStyle = 'FixedSingle'
    $form.Controls.Add($sourceBox)

    $fileButton = New-Object System.Windows.Forms.Button
    $fileButton.Text = 'Файл...'
    $fileButton.Location = New-Object System.Drawing.Point(588, 181)
    $fileButton.Size = New-Object System.Drawing.Size(74, 26)
    $fileButton.FlatStyle = 'Flat'
    $fileButton.BackColor = $panelBg
    $fileButton.ForeColor = $textColor
    $form.Controls.Add($fileButton)

    $folderButton = New-Object System.Windows.Forms.Button
    $folderButton.Text = 'Папка...'
    $folderButton.Location = New-Object System.Drawing.Point(668, 181)
    $folderButton.Size = New-Object System.Drawing.Size(76, 26)
    $folderButton.FlatStyle = 'Flat'
    $folderButton.BackColor = $panelBg
    $folderButton.ForeColor = $textColor
    $form.Controls.Add($folderButton)

    $versionLabel = New-Object System.Windows.Forms.Label
    $versionLabel.Text = "Текущая версия: $(Get-CurrentVersion). Новая:"
    $versionLabel.Location = New-Object System.Drawing.Point(20, 218)
    $versionLabel.AutoSize = $true
    $versionLabel.ForeColor = $mutedColor
    $form.Controls.Add($versionLabel)

    $radioPatch = New-Object System.Windows.Forms.RadioButton
    $radioPatch.Text = 'патч'
    $radioPatch.Location = New-Object System.Drawing.Point(250, 215)
    $radioPatch.AutoSize = $true
    $radioPatch.Checked = $true
    $radioPatch.ForeColor = $textColor
    $form.Controls.Add($radioPatch)

    $radioMinor = New-Object System.Windows.Forms.RadioButton
    $radioMinor.Text = 'минор'
    $radioMinor.Location = New-Object System.Drawing.Point(320, 215)
    $radioMinor.AutoSize = $true
    $radioMinor.ForeColor = $textColor
    $form.Controls.Add($radioMinor)

    $radioMajor = New-Object System.Windows.Forms.RadioButton
    $radioMajor.Text = 'мажор'
    $radioMajor.Location = New-Object System.Drawing.Point(396, 215)
    $radioMajor.AutoSize = $true
    $radioMajor.ForeColor = $textColor
    $form.Controls.Add($radioMajor)

    $radioCustom = New-Object System.Windows.Forms.RadioButton
    $radioCustom.Text = 'своя:'
    $radioCustom.Location = New-Object System.Drawing.Point(478, 215)
    $radioCustom.AutoSize = $true
    $radioCustom.ForeColor = $textColor
    $form.Controls.Add($radioCustom)

    $customBox = New-Object System.Windows.Forms.TextBox
    $customBox.Location = New-Object System.Drawing.Point(546, 214)
    $customBox.Size = New-Object System.Drawing.Size(90, 24)
    $customBox.BackColor = $panelBg
    $customBox.ForeColor = $textColor
    $customBox.BorderStyle = 'FixedSingle'
    $customBox.Enabled = $false
    $form.Controls.Add($customBox)

    $buildCheck = New-Object System.Windows.Forms.CheckBox
    $buildCheck.Text = 'Проверять сборку (cargo check) перед публикацией'
    $buildCheck.Location = New-Object System.Drawing.Point(20, 250)
    $buildCheck.AutoSize = $true
    $buildCheck.Checked = $true
    $buildCheck.ForeColor = $textColor
    $form.Controls.Add($buildCheck)

    $localOnlyCheck = New-Object System.Windows.Forms.CheckBox
    $localOnlyCheck.Text = 'Только локально, без push'
    $localOnlyCheck.Location = New-Object System.Drawing.Point(430, 250)
    $localOnlyCheck.AutoSize = $true
    $localOnlyCheck.ForeColor = $textColor
    $form.Controls.Add($localOnlyCheck)

    $publishButton = New-Object System.Windows.Forms.Button
    $publishButton.Text = 'Опубликовать'
    $publishButton.Location = New-Object System.Drawing.Point(20, 282)
    $publishButton.Size = New-Object System.Drawing.Size(180, 38)
    $publishButton.FlatStyle = 'Flat'
    $publishButton.BackColor = $accentDark
    $publishButton.ForeColor = [System.Drawing.Color]::White
    $publishButton.Font = New-Object System.Drawing.Font('Segoe UI', 10, [System.Drawing.FontStyle]::Bold)
    $form.Controls.Add($publishButton)

    $releasesButton = New-Object System.Windows.Forms.Button
    $releasesButton.Text = 'Открыть релизы'
    $releasesButton.Location = New-Object System.Drawing.Point(212, 282)
    $releasesButton.Size = New-Object System.Drawing.Size(150, 38)
    $releasesButton.FlatStyle = 'Flat'
    $releasesButton.BackColor = $panelBg
    $releasesButton.ForeColor = $textColor
    $form.Controls.Add($releasesButton)

    $logBox = New-Object System.Windows.Forms.TextBox
    $logBox.Location = New-Object System.Drawing.Point(20, 332)
    $logBox.Size = New-Object System.Drawing.Size(724, 276)
    $logBox.Multiline = $true
    $logBox.ReadOnly = $true
    $logBox.ScrollBars = 'Vertical'
    $logBox.BackColor = [System.Drawing.Color]::FromArgb(10, 11, 14)
    $logBox.ForeColor = $textColor
    $logBox.BorderStyle = 'FixedSingle'
    $logBox.Font = New-Object System.Drawing.Font('Consolas', 9)
    $form.Controls.Add($logBox)

    $script:LogBox = $logBox

    Write-Step "Готов к работе. Репозиторий: $script:RepoRoot"
    Write-Step 'Перетащите обновлённый исходник в верхнюю область.'

    $applySource = {
        param([string]$path)
        if ([string]::IsNullOrWhiteSpace($path)) { return }
        $sourceBox.Text = $path
        $name = Split-Path -Leaf $path
        Write-Step "Выбран источник: $name"
        $script:LogBox = $logBox
    }

    $handleDrop = {
        param($sender, $e)
        if ($e.Data.GetDataPresent([System.Windows.Forms.DataFormats]::FileDrop)) {
            $items = $e.Data.GetData([System.Windows.Forms.DataFormats]::FileDrop)
            if ($items -and $items.Count -gt 0) {
                & $applySource $items[0]
            }
        }
    }

    $handleDragEnter = {
        param($sender, $e)
        if ($e.Data.GetDataPresent([System.Windows.Forms.DataFormats]::FileDrop)) {
            $e.Effect = [System.Windows.Forms.DragDropEffects]::Copy
        }
    }

    foreach ($target in @($form, $dropZone, $dropLabel)) {
        $target.AllowDrop = $true
        $target.Add_DragEnter($handleDragEnter)
        $target.Add_DragDrop($handleDrop)
    }

    $fileButton.Add_Click({
        $dialog = New-Object System.Windows.Forms.OpenFileDialog
        $dialog.Title = 'Выберите обновлённый исходник'
        $dialog.Filter = 'Исходники Uzi (*.rs;*.html;*.js;*.json;*.zip)|*.rs;*.html;*.js;*.json;*.zip|Все файлы (*.*)|*.*'
        if ($dialog.ShowDialog() -eq 'OK') { & $applySource $dialog.FileName }
    })

    $folderButton.Add_Click({
        $dialog = New-Object System.Windows.Forms.FolderBrowserDialog
        $dialog.Description = 'Выберите папку с обновлёнными src/ui'
        if ($dialog.ShowDialog() -eq 'OK') { & $applySource $dialog.SelectedPath }
    })

    $radioCustom.Add_CheckedChanged({ $customBox.Enabled = $radioCustom.Checked })

    $releasesButton.Add_Click({ Start-Process $script:ReleasesUrl })

    $publishButton.Add_Click({
        if ($script:Busy) { return }
        if (-not $sourceBox.Text) {
            [System.Windows.Forms.MessageBox]::Show('Сначала перетащите или выберите исходник.', 'Uzi', 'OK', 'Warning') | Out-Null
            return
        }

        $kind = if ($radioCustom.Checked) { 'none' } elseif ($radioMinor.Checked) { 'minor' } elseif ($radioMajor.Checked) { 'major' } else { 'patch' }
        if ($radioCustom.Checked) {
            if ($customBox.Text -notmatch '^\d+\.\d+\.\d+$') {
                [System.Windows.Forms.MessageBox]::Show('Своя версия должна быть вида 2.1.0', 'Uzi', 'OK', 'Warning') | Out-Null
                return
            }
        }

        $script:Busy = $true
        $publishButton.Enabled = $false
        $publishButton.Text = 'Публикую...'
        $logBox.Clear()

        try {
            Invoke-Publish -SourcePath $sourceBox.Text -BumpKind $kind -ExplicitVersion $customBox.Text `
                -DryRunMode $false -SkipBuild (-not $buildCheck.Checked) -SkipPush ([bool]$localOnlyCheck.Checked)
            [System.Windows.Forms.MessageBox]::Show('Готово. Смотрите лог и вкладку Releases.', 'Uzi', 'OK', 'Information') | Out-Null
        } catch {
            Write-Step $_.Exception.Message 'error'
            [System.Windows.Forms.MessageBox]::Show($_.Exception.Message, 'Ошибка публикации', 'OK', 'Error') | Out-Null
        } finally {
            $script:Busy = $false
            $publishButton.Enabled = $true
            $publishButton.Text = 'Опубликовать'
        }
    })

    [void]$form.ShowDialog()
    $form.Dispose()
}

# --- Точка входа --------------------------------------------------------------

if ($NoGui) {
    if (-not $Source) { throw 'Укажите -Source <файл|папка|zip>' }
    Invoke-Publish -SourcePath $Source -BumpKind $Bump -ExplicitVersion $Version `
        -DryRunMode ([bool]$DryRun) -SkipBuild ([bool]$NoBuild) -SkipPush ([bool]$NoPush)
} else {
    Show-PublisherGui
}
