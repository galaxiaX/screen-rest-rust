[CmdletBinding()]
param(
    [string]$SourceDir = '',
    [switch]$NoLaunch,
    [switch]$EnableStartup
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot

if (-not $SourceDir) {
    foreach ($candidate in @((Join-Path $root 'artifacts\release'), (Join-Path $root 'artifacts'), $root, (Join-Path $root 'dist'))) {
        if (Test-Path (Join-Path $candidate 'ScreenRestRust.exe')) {
            $SourceDir = $candidate
            break
        }
    }
}
if (-not $SourceDir -or -not (Test-Path (Join-Path $SourceDir 'ScreenRestRust.exe'))) {
    throw 'ScreenRestRust.exe not found. Run scripts/build-release.ps1 first or pass -SourceDir pointing at the release files.'
}

$installDir = Join-Path $env:LOCALAPPDATA 'Programs\ScreenRestRust'
$dataDir = Join-Path $env:LOCALAPPDATA 'ScreenRestRust'
New-Item -ItemType Directory -Path $installDir -Force | Out-Null
Get-Process ScreenRestRust -ErrorAction SilentlyContinue | Stop-Process -Force
Start-Sleep -Milliseconds 500

$exe = Join-Path $installDir 'ScreenRestRust.exe'
Copy-Item -LiteralPath (Join-Path $SourceDir 'ScreenRestRust.exe') -Destination $exe -Force

# Create the Start Menu shortcut.
$programs = [Environment]::GetFolderPath('Programs')
$shortcutPath = Join-Path $programs 'Screen Rest Rust.lnk'
$shell = New-Object -ComObject WScript.Shell
$shortcut = $shell.CreateShortcut($shortcutPath)
$shortcut.TargetPath = $exe
$shortcut.WorkingDirectory = $installDir
$shortcut.Description = 'Screen Rest Rust - native display and sleep timeout tray'
$shortcut.IconLocation = "$exe,0"
$shortcut.Save()

# Sign-in startup is opt-in and uses its own Run value.
$startupNote = 'off by default (the in-app switch is off unless it was already enabled; re-run with -EnableStartup to turn it on)'
if ($EnableStartup) {
    $runKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
    Set-ItemProperty -Path $runKey -Name 'ScreenRestRust' -Value ('"' + $exe + '" --startup') -Type String
    New-Item -ItemType Directory -Path $dataDir -Force | Out-Null
    $settingsPath = Join-Path $dataDir 'settings.json'
    $settings = $null
    if (Test-Path $settingsPath) {
        try { $settings = Get-Content -LiteralPath $settingsPath -Raw | ConvertFrom-Json } catch { $settings = $null }
    }
    if ($null -eq $settings) {
        $settings = [pscustomobject]@{
            StartWithWindows = $true
            LastCustomMinutes = 1
            SleepMinutes = 15
            Language = 'en'
            LidPreviousAc = 1
            LidPreviousDc = 1
            LidPrevented = $false
        }
    }
    else {
        $settings | Add-Member -NotePropertyName StartWithWindows -NotePropertyValue $true -Force
    }
    $settings | ConvertTo-Json | Set-Content -LiteralPath $settingsPath -Encoding utf8
    $startupNote = 'enabled'
}

if (-not $NoLaunch) {
    Start-Process -FilePath $exe
}

Write-Host "Installed Screen Rest Rust to $installDir"
Write-Host "Start Menu shortcut: $shortcutPath"
Write-Host "Start with Windows: $startupNote"
