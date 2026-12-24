[CmdletBinding()]
param(
    [switch]$RemoveSettings
)

$ErrorActionPreference = 'Stop'
$installDir = Join-Path $env:LOCALAPPDATA 'Programs\ScreenRestRust'
$dataDir = Join-Path $env:LOCALAPPDATA 'ScreenRestRust'
$settingsPath = Join-Path $dataDir 'settings.json'

# If lid prevention was left on, put the previous lid-close action back before removing the app.
if (Test-Path $settingsPath) {
    try {
        $settings = Get-Content -LiteralPath $settingsPath -Raw | ConvertFrom-Json
        if ($settings.LidPrevented) {
            $ac = [int]$settings.LidPreviousAc
            $dc = [int]$settings.LidPreviousDc
            if ($ac -lt 1 -or $ac -gt 4) { $ac = 1 }
            if ($dc -lt 1 -or $dc -gt 4) { $dc = 1 }
            powercfg /setacvalueindex SCHEME_CURRENT SUB_BUTTONS LIDACTION $ac | Out-Null
            powercfg /setdcvalueindex SCHEME_CURRENT SUB_BUTTONS LIDACTION $dc | Out-Null
            powercfg /setactive SCHEME_CURRENT | Out-Null
            Write-Host 'Restored the previous lid-close action.'
        }
    }
    catch {
        Write-Warning "Could not restore the lid-close action automatically: $($_.Exception.Message)"
    }
}

# Stop only the ScreenRestRust process.
Get-Process ScreenRestRust -ErrorAction SilentlyContinue | Stop-Process -Force
Start-Sleep -Milliseconds 500

$runKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
if (Get-ItemProperty -Path $runKey -Name 'ScreenRestRust' -ErrorAction SilentlyContinue) {
    Remove-ItemProperty -Path $runKey -Name 'ScreenRestRust'
}

$shortcutPath = Join-Path ([Environment]::GetFolderPath('Programs')) 'Screen Rest Rust.lnk'
if (Test-Path $shortcutPath) { Remove-Item -LiteralPath $shortcutPath -Force }

# Remove only tray settings that belong to this installed executable.
Get-ChildItem 'HKCU:\Control Panel\NotifyIconSettings' -ErrorAction SilentlyContinue | ForEach-Object {
    $entry = Get-ItemProperty $_.PSPath -ErrorAction SilentlyContinue
    if ($entry.ExecutablePath -and $entry.ExecutablePath.StartsWith($installDir, [StringComparison]::OrdinalIgnoreCase)) {
        Remove-Item $_.PSPath -Recurse -Force
    }
}

if (Test-Path $installDir) { Remove-Item -LiteralPath $installDir -Recurse -Force }
if ($RemoveSettings -and (Test-Path $dataDir)) {
    Remove-Item -LiteralPath $dataDir -Recurse -Force
    Write-Host 'Removed settings and logs.'
}
else {
    Write-Host "Kept settings and logs in $dataDir. Use -RemoveSettings to delete them too."
}

Write-Host 'Screen Rest Rust has been uninstalled.'
