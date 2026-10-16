# SpotSearch Professional Windows Installer
param (
    [switch]$AutoUpdate,
    [switch]$NonInteractive,
    [switch]$AddToStartup,
    [switch]$NoDesktopShortcut,
    [switch]$Launch,
    [switch]$Build,
    [switch]$ForceBuild
)

$ErrorActionPreference = "Stop"

Write-Host "==========================================================" -ForegroundColor Cyan
Write-Host "            SpotSearch Windows Pro Installer              " -ForegroundColor Cyan
Write-Host "==========================================================" -ForegroundColor Cyan
Write-Host ""

$CurrentDir = (Get-Location).Path
$ExeSource = $null

# 1. Check if a precompiled binary already exists
$CandidatePaths = @(
    (Join-Path $CurrentDir "src-tauri\target\release\spotsearch.exe"),
    (Join-Path $CurrentDir "spotsearch.exe"),
    (Join-Path $CurrentDir "target\release\spotsearch.exe")
)

foreach ($candidate in $CandidatePaths) {
    if (Test-Path $candidate) {
        $ExeSource = $candidate
        break
    }
}

if (-not $ExeSource) {
    $ReleaseDir = Join-Path $CurrentDir "src-tauri\target\release"
    if (Test-Path $ReleaseDir) {
        $found = Get-ChildItem -Path $ReleaseDir -Filter "*.exe" -Exclude "*.pdb","*.d" | Select-Object -First 1
        if ($found) {
            $ExeSource = $found.FullName
        }
    }
}

# Determine if rebuild is necessary or requested
$NeedsBuild = $false
if ($Build -or $ForceBuild) {
    $NeedsBuild = $true
} elseif ($ExeSource) {
    $ExeTime = (Get-Item $ExeSource).LastWriteTime
    $SourceFiles = @(Get-ChildItem -Path (Join-Path $CurrentDir "src"), (Join-Path $CurrentDir "src-tauri\src") -Recurse -File -ErrorAction SilentlyContinue)
    $ConfFile = Join-Path $CurrentDir "src-tauri\tauri.conf.json"
    if (Test-Path $ConfFile) { $SourceFiles += (Get-Item $ConfFile) }

    $NewestSource = $SourceFiles | Sort-Object LastWriteTime -Descending | Select-Object -First 1
    if ($NewestSource -and $NewestSource.LastWriteTime -gt $ExeTime) {
        Write-Host "• Detected newer source file '$($NewestSource.Name)' modified on $($NewestSource.LastWriteTime)." -ForegroundColor Yellow
        Write-Host "  Existing binary was built on $ExeTime. Rebuilding to apply all optimizations..." -ForegroundColor Yellow
        $NeedsBuild = $true
    }
} else {
    $NeedsBuild = $true
}

if ($NeedsBuild) {
    Write-Host "Preparing to compile SpotSearch release binary..." -ForegroundColor Yellow

    if (-not (Get-Command npm -ErrorAction SilentlyContinue)) {
        Write-Host "Error: Node.js and npm are required to build SpotSearch. Please install Node.js." -ForegroundColor Red
        exit 1
    }

    if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
        Write-Host "Error: Rust and cargo are required to build SpotSearch. Please install Rust from https://rustup.rs" -ForegroundColor Red
        exit 1
    }

    if (-not $AutoUpdate -and -not $NonInteractive -and -not $Build -and -not $ForceBuild) {
        $response = Read-Host "Build and install SpotSearch for Windows? [Y/n]"
        if ($response -and $response -notmatch '^[Yy]') {
            Write-Host "Installation cancelled by user." -ForegroundColor Red
            exit 0
        }
    }

    Write-Host "• Installing frontend dependencies..." -ForegroundColor Yellow
    npm install

    Write-Host "• Compiling SpotSearch release binary with Cargo/Tauri..." -ForegroundColor Yellow
    npm run tauri build

    $ExeSource = Join-Path $CurrentDir "src-tauri\target\release\spotsearch.exe"
    if (-not (Test-Path $ExeSource)) {
        Write-Host "Error: Could not locate built binary in src-tauri\target\release" -ForegroundColor Red
        exit 1
    }
} else {
    Write-Host "• Found up-to-date SpotSearch binary at $ExeSource" -ForegroundColor Green
    if (-not $AutoUpdate -and -not $NonInteractive) {
        $response = Read-Host "Proceed with installing SpotSearch to your system? [Y/n]"
        if ($response -and $response -notmatch '^[Yy]') {
            Write-Host "Installation cancelled." -ForegroundColor Red
            exit 0
        }
    }
}

# 2. Stop running SpotSearch processes to release file locks
$running = Get-Process -Name "spotsearch" -ErrorAction SilentlyContinue
if ($running) {
    Write-Host "• Stopping active SpotSearch process..." -ForegroundColor Yellow
    $running | Stop-Process -Force -ErrorAction SilentlyContinue
    Start-Sleep -Milliseconds 600
}

# 3. Destination directory: standard per-user Programs location
$TargetDir = Join-Path $env:LOCALAPPDATA "Programs\SpotSearch"
if (-not (Test-Path $TargetDir)) {
    New-Item -ItemType Directory -Force -Path $TargetDir | Out-Null
}

Write-Host "• Installing SpotSearch files to $TargetDir..." -ForegroundColor Yellow
Copy-Item -Path $ExeSource -Destination (Join-Path $TargetDir "spotsearch.exe") -Force

# Copy icon for clean shortcut rendering
$IconSource = Join-Path $CurrentDir "src-tauri\icons\icon.ico"
$TargetIcon = Join-Path $TargetDir "icon.ico"
if (Test-Path $IconSource) {
    Copy-Item -Path $IconSource -Destination $TargetIcon -Force
}

# Copy uninstall script into installation folder
$UninstallerSource = Join-Path $CurrentDir "uninstall.ps1"
if (Test-Path $UninstallerSource) {
    Copy-Item -Path $UninstallerSource -Destination (Join-Path $TargetDir "uninstall.ps1") -Force
}

# Save version and repo path metadata
Set-Content -Path (Join-Path $TargetDir "version") -Value "1.2.0" -NoNewline
Set-Content -Path (Join-Path $TargetDir "repo_path") -Value $CurrentDir -NoNewline

# 4. Add to User PATH
$UserPath = [Environment]::GetEnvironmentVariable("PATH", "User")
$NormalizedTarget = $TargetDir.TrimEnd('\', '/')
$Parts = ($UserPath -split ';') | Where-Object { $_.Trim() }
if ($Parts -notcontains $NormalizedTarget -and $Parts -notcontains "$NormalizedTarget\") {
    Write-Host "• Adding SpotSearch to User PATH..." -ForegroundColor Yellow
    [Environment]::SetEnvironmentVariable("PATH", "$UserPath;$TargetDir", "User")
}

# 5. Create Start Menu Shortcuts with custom icon
Write-Host "• Creating Start Menu shortcuts..." -ForegroundColor Yellow
$StartMenuDir = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs"
$WshShell = New-Object -ComObject WScript.Shell

$ShortcutPath = Join-Path $StartMenuDir "SpotSearch.lnk"
$Shortcut = $WshShell.CreateShortcut($ShortcutPath)
$Shortcut.TargetPath = Join-Path $TargetDir "spotsearch.exe"
$Shortcut.WorkingDirectory = $TargetDir
$Shortcut.Description = "SpotSearch Desktop Launcher"
if (Test-Path $TargetIcon) {
    $Shortcut.IconLocation = "$TargetIcon,0"
}
$Shortcut.Save()

$SettingsShortcutPath = Join-Path $StartMenuDir "SpotSearch Settings.lnk"
$SettingsShortcut = $WshShell.CreateShortcut($SettingsShortcutPath)
$SettingsShortcut.TargetPath = Join-Path $TargetDir "spotsearch.exe"
$SettingsShortcut.Arguments = "--settings"
$SettingsShortcut.WorkingDirectory = $TargetDir
$SettingsShortcut.Description = "SpotSearch Settings"
if (Test-Path $TargetIcon) {
    $SettingsShortcut.IconLocation = "$TargetIcon,0"
}
$SettingsShortcut.Save()

# 6. Desktop Shortcut
if (-not $NoDesktopShortcut) {
    $DesktopDir = [Environment]::GetFolderPath("Desktop")
    if (Test-Path $DesktopDir) {
        Write-Host "• Creating Desktop shortcut..." -ForegroundColor Yellow
        $DesktopShortcutPath = Join-Path $DesktopDir "SpotSearch.lnk"
        $DesktopShortcut = $WshShell.CreateShortcut($DesktopShortcutPath)
        $DesktopShortcut.TargetPath = Join-Path $TargetDir "spotsearch.exe"
        $DesktopShortcut.WorkingDirectory = $TargetDir
        $DesktopShortcut.Description = "SpotSearch Launcher"
        if (Test-Path $TargetIcon) {
            $DesktopShortcut.IconLocation = "$TargetIcon,0"
        }
        $DesktopShortcut.Save()
    }
}

# 7. Register in Windows Settings -> Apps -> Installed apps (Programs & Features)
Write-Host "• Registering in Windows Installed Apps..." -ForegroundColor Yellow
$UninstallRegPath = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\SpotSearch"
if (-not (Test-Path $UninstallRegPath)) {
    New-Item -Path $UninstallRegPath -Force | Out-Null
}

Set-ItemProperty -Path $UninstallRegPath -Name "DisplayName" -Value "SpotSearch"
Set-ItemProperty -Path $UninstallRegPath -Name "DisplayVersion" -Value "1.2.0"
Set-ItemProperty -Path $UninstallRegPath -Name "Publisher" -Value "SpotSearch"
Set-ItemProperty -Path $UninstallRegPath -Name "DisplayIcon" -Value (Join-Path $TargetDir "spotsearch.exe")
Set-ItemProperty -Path $UninstallRegPath -Name "InstallLocation" -Value $TargetDir
Set-ItemProperty -Path $UninstallRegPath -Name "UninstallString" -Value "powershell.exe -ExecutionPolicy Bypass -NoProfile -File `"$TargetDir\uninstall.ps1`""
Set-ItemProperty -Path $UninstallRegPath -Name "QuietUninstallString" -Value "powershell.exe -ExecutionPolicy Bypass -NoProfile -File `"$TargetDir\uninstall.ps1`" -NonInteractive -Purge"
Set-ItemProperty -Path $UninstallRegPath -Name "NoModify" -Value 1 -Type DWord
Set-ItemProperty -Path $UninstallRegPath -Name "NoRepair" -Value 1 -Type DWord
Set-ItemProperty -Path $UninstallRegPath -Name "EstimatedSize" -Value 28000 -Type DWord

# 8. Optional Startup Registration
if ($AddToStartup) {
    Write-Host "• Registering SpotSearch for automatic launch on Windows login..." -ForegroundColor Yellow
    $RunRegPath = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Run"
    Set-ItemProperty -Path $RunRegPath -Name "SpotSearch" -Value "`"$TargetDir\spotsearch.exe`""
}

Write-Host ""
Write-Host "==========================================================" -ForegroundColor Green
Write-Host " SpotSearch successfully installed and registered!        " -ForegroundColor Green
Write-Host "==========================================================" -ForegroundColor Green
Write-Host "• Launch via Start Menu, Desktop, or command 'spotsearch' " -ForegroundColor Gray
Write-Host "• Default toggle shortcut: Alt+Shift+Space                " -ForegroundColor Gray
Write-Host "• Manage or uninstall anytime via Windows Settings -> Apps" -ForegroundColor Gray
Write-Host ""

if ($Launch -or (-not $NonInteractive -and (Read-Host "Launch SpotSearch now? [Y/n]") -match '^[Yy]?$')) {
    Start-Process (Join-Path $TargetDir "spotsearch.exe")
}
