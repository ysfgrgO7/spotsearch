# SpotSearch Professional Windows Uninstaller
param (
    [switch]$Purge,
    [switch]$NonInteractive,
    [switch]$Force
)

$ErrorActionPreference = "Stop"

Write-Host "==========================================================" -ForegroundColor Cyan
Write-Host "            SpotSearch Windows Uninstaller                " -ForegroundColor Cyan
Write-Host "==========================================================" -ForegroundColor Cyan
Write-Host ""

if (-not $NonInteractive -and -not $Force) {
    $response = Read-Host "Are you sure you want to uninstall SpotSearch? [Y/n]"
    if ($response -and $response -notmatch '^[Yy]') {
        Write-Host "Uninstallation cancelled by user." -ForegroundColor Red
        exit 0
    }

    if (-not $Purge) {
        $purgeResponse = Read-Host "Also remove all user configuration and search indexes? [y/N]"
        if ($purgeResponse -and $purgeResponse -match '^[Yy]') {
            $Purge = $true
        }
    }
}

# 1. Stop running SpotSearch processes
$running = Get-Process -Name "spotsearch" -ErrorAction SilentlyContinue
if ($running) {
    Write-Host "• Stopping active SpotSearch process..." -ForegroundColor Yellow
    $running | Stop-Process -Force -ErrorAction SilentlyContinue
    Start-Sleep -Milliseconds 600
}

# 2. Remove Windows Installed Apps Registry Key
Write-Host "• Removing Windows Uninstall registration..." -ForegroundColor Yellow
$UninstallRegPath = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\SpotSearch"
if (Test-Path $UninstallRegPath) {
    Remove-Item -Path $UninstallRegPath -Recurse -Force -ErrorAction SilentlyContinue
}

# 3. Remove Startup entry if registered
$RunRegPath = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Run"
$existingRun = Get-ItemProperty -Path $RunRegPath -Name "SpotSearch" -ErrorAction SilentlyContinue
if ($existingRun) {
    Write-Host "• Removing from Windows Startup..." -ForegroundColor Yellow
    Remove-ItemProperty -Path $RunRegPath -Name "SpotSearch" -ErrorAction SilentlyContinue
}

# 4. Remove Start Menu and Desktop Shortcuts
Write-Host "• Removing shortcuts..." -ForegroundColor Yellow
$StartMenuDir = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs"
$DesktopDir = [Environment]::GetFolderPath("Desktop")

$Shortcuts = @(
    (Join-Path $StartMenuDir "SpotSearch.lnk"),
    (Join-Path $StartMenuDir "SpotSearch Settings.lnk"),
    (Join-Path $DesktopDir "SpotSearch.lnk")
)

foreach ($shortcut in $Shortcuts) {
    if (Test-Path $shortcut) {
        Remove-Item -Path $shortcut -Force -ErrorAction SilentlyContinue
    }
}

# 5. Remove Target App Directories (both modern and legacy locations)
$TargetDirs = @(
    (Join-Path $env:LOCALAPPDATA "Programs\SpotSearch"),
    (Join-Path $env:LOCALAPPDATA "spotsearch")
)

foreach ($dir in $TargetDirs) {
    if (Test-Path $dir) {
        Write-Host "• Removing application directory: $dir..." -ForegroundColor Yellow
        Remove-Item -Path $dir -Recurse -Force -ErrorAction SilentlyContinue
    }
}

# 6. Remove from User PATH
$UserPath = [Environment]::GetEnvironmentVariable("PATH", "User")
if ($UserPath) {
    $NormalizedTargets = $TargetDirs | ForEach-Object { $_.TrimEnd('\', '/') }
    $NewParts = @()
    $Changed = $false

    foreach ($part in ($UserPath -split ';')) {
        $trimmed = $part.Trim()
        if (-not $trimmed) { continue }
        $normPart = $trimmed.TrimEnd('\', '/')
        if ($NormalizedTargets -contains $normPart) {
            $Changed = $true
        } else {
            $NewParts += $trimmed
        }
    }

    if ($Changed) {
        Write-Host "• Removing SpotSearch from User PATH..." -ForegroundColor Yellow
        $NewPath = $NewParts -join ';'
        [Environment]::SetEnvironmentVariable("PATH", $NewPath, "User")
    }
}

# Update current session PATH as well
if ($env:PATH) {
    $NormalizedTargets = $TargetDirs | ForEach-Object { $_.TrimEnd('\', '/') }
    $CurrentParts = ($env:PATH -split ';') | Where-Object {
        $t = $_.Trim().TrimEnd('\', '/')
        $t -and ($NormalizedTargets -notcontains $t)
    }
    $env:PATH = $CurrentParts -join ';'
}

# 7. Remove User Configuration, Search Index, and App Caches if requested
if ($Purge) {
    Write-Host "• Purging configuration and index database..." -ForegroundColor Yellow

    $ConfigDir = Join-Path $env:APPDATA "spotsearch"
    if (Test-Path $ConfigDir) {
        Remove-Item -Path $ConfigDir -Recurse -Force -ErrorAction SilentlyContinue
    }

    $IndexDir = Join-Path $env:APPDATA "launcher"
    if (Test-Path $IndexDir) {
        Remove-Item -Path $IndexDir -Recurse -Force -ErrorAction SilentlyContinue
    }

    $AppDataDir = Join-Path $env:LOCALAPPDATA "com.ysf.spotsearch"
    if (Test-Path $AppDataDir) {
        Remove-Item -Path $AppDataDir -Recurse -Force -ErrorAction SilentlyContinue
    }
} else {
    Write-Host "• Configuration and database preserved." -ForegroundColor Gray
    Write-Host "  (To completely remove all data, run .\uninstall.ps1 -Purge)" -ForegroundColor Gray
}

Write-Host ""
Write-Host "==========================================================" -ForegroundColor Green
Write-Host " SpotSearch has been completely uninstalled from Windows! " -ForegroundColor Green
Write-Host "==========================================================" -ForegroundColor Green
