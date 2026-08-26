# SpotSearch PowerShell Installer for Windows
param (
    [switch]$AutoUpdate,
    [switch]$NonInteractive
)

$ErrorActionPreference = "Stop"

Write-Host "===============================================" -ForegroundColor Blue
Write-Host "        SpotSearch Windows Installer           " -ForegroundColor Blue
Write-Host "===============================================" -ForegroundColor Blue

# Check node & npm
if (-not (Get-Command npm -ErrorAction SilentlyContinue)) {
    Write-Host "Error: Node.js and npm are required to build SpotSearch. Please install Node.js." -ForegroundColor Red
    exit 1
}

# Check rust & cargo
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    Write-Host "Error: Rust and cargo are required to build SpotSearch. Please install Rust from https://rustup.rs" -ForegroundColor Red
    exit 1
}

if (-not $AutoUpdate -and -not $NonInteractive) {
    $response = Read-Host "Do you want to proceed with the SpotSearch installation? [Y/n]"
    if ($response -and $response -notmatch '^[Yy]') {
        Write-Host "Installation cancelled by user." -ForegroundColor Red
        exit 0
    }
}

Write-Host "• Installing npm dependencies..." -ForegroundColor Yellow
npm install

Write-Host "• Building SpotSearch binary for Windows..." -ForegroundColor Yellow
npm run tauri build

$TargetDir = Join-Path $env:LOCALAPPDATA "spotsearch"
if (-not (Test-Path $TargetDir)) {
    New-Item -ItemType Directory -Force -Path $TargetDir | Out-Null
}

$ConfigExampleSource = "src-tauri\src\config.rs.example"
if (Test-Path $ConfigExampleSource) {
    Copy-Item -Path $ConfigExampleSource -Destination (Join-Path $TargetDir "config.rs.example") -Force
}


$ExeSource = "src-tauri\target\release\spotsearch.exe"
if (-not (Test-Path $ExeSource)) {
    # Fallback check for tauri-app.exe or spotsearch.exe
    $ExeSource = Get-ChildItem -Path "src-tauri\target\release" -Filter "*.exe" | Select-Object -First 1 -ExpandProperty FullName
}

if (-not $ExeSource -or -not (Test-Path $ExeSource)) {
    Write-Host "Error: Could not locate built binary in src-tauri\target\release" -ForegroundColor Red
    exit 1
}

Write-Host "• Copying binary to $TargetDir..." -ForegroundColor Yellow
Copy-Item -Path $ExeSource -Destination (Join-Path $TargetDir "spotsearch.exe") -Force

$WinSettingsSource = "src-tauri\target\release\spotsearch-settings-win.exe"
if (Test-Path $WinSettingsSource) {
    Copy-Item -Path $WinSettingsSource -Destination (Join-Path $TargetDir "spotsearch-settings-win.exe") -Force
}

# Save version and repo path metadata for updates
Set-Content -Path (Join-Path $TargetDir "version") -Value "1.1.0" -NoNewline
Set-Content -Path (Join-Path $TargetDir "repo_path") -Value (Get-Location).Path -NoNewline

# Add to User PATH if not present
$UserPath = [Environment]::GetEnvironmentVariable("PATH", "User")
if ($UserPath -notlike "*$TargetDir*") {
    Write-Host "• Adding $TargetDir to User PATH..." -ForegroundColor Yellow
    [Environment]::SetEnvironmentVariable("PATH", "$UserPath;$TargetDir", "User")
}

# Create Start Menu shortcut
$StartMenuDir = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs"
$ShortcutPath = Join-Path $StartMenuDir "SpotSearch.lnk"
$WshShell = New-Object -ComObject WScript.Shell
$Shortcut = $WshShell.CreateShortcut($ShortcutPath)
$Shortcut.TargetPath = Join-Path $TargetDir "spotsearch.exe"
$Shortcut.WorkingDirectory = $TargetDir
$Shortcut.Description = "SpotSearch Desktop Launcher"
$Shortcut.Save()

Write-Host ""
Write-Host "===============================================" -ForegroundColor Green
Write-Host " SpotSearch successfully installed on Windows! " -ForegroundColor Green
Write-Host " Launch it from Start Menu or run 'spotsearch' " -ForegroundColor Green
Write-Host "===============================================" -ForegroundColor Green
