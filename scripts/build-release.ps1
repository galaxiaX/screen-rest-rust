[CmdletBinding()]
param([string]$Configuration = 'release')

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$cargo = Get-Command cargo -ErrorAction SilentlyContinue
if ($cargo) {
    $cargoExe = $cargo.Source
} else {
    $fallback = Join-Path $env:USERPROFILE '.cargo\bin\cargo.exe'
    if (-not (Test-Path $fallback)) { throw 'cargo.exe was not found on PATH or in %USERPROFILE%\.cargo\bin.' }
    $cargoExe = $fallback
}

Push-Location $root
try {
    & $cargoExe build --release --color never
    if ($LASTEXITCODE -ne 0) { throw 'cargo build failed.' }

    $out = Join-Path $root 'artifacts\release'
    New-Item -ItemType Directory $out -Force | Out-Null
    $exe = Join-Path $out 'ScreenRestRust.exe'
    Copy-Item (Join-Path $root 'target\release\ScreenRestRust.exe') $exe -Force

    foreach ($doc in 'README.md', 'LICENSE', 'THIRD_PARTY_NOTICES.md') {
        Copy-Item (Join-Path $root $doc) $out -Force
    }
    $licenses = Join-Path $out 'licenses'
    New-Item -ItemType Directory $licenses -Force | Out-Null
    Copy-Item (Join-Path $root 'assets\fonts\Inter-OFL.txt') $licenses -Force
    Copy-Item (Join-Path $root 'assets\fonts\Sarabun-OFL.txt') $licenses -Force

    $scriptsOut = Join-Path $out 'scripts'
    New-Item -ItemType Directory $scriptsOut -Force | Out-Null
    Copy-Item (Join-Path $root 'scripts\install.ps1') $scriptsOut -Force
    Copy-Item (Join-Path $root 'scripts\uninstall.ps1') $scriptsOut -Force

    $docsSource = Join-Path $root 'docs'
    $docsOut = Join-Path $out 'docs'
    if (Test-Path $docsOut) { Remove-Item $docsOut -Recurse -Force }
    New-Item -ItemType Directory $docsOut -Force | Out-Null

    & $exe --render-preview (Join-Path $docsSource 'preview-en.png') --lang en --lid
    & $exe --render-preview (Join-Path $docsSource 'preview-th.png') --lang th --lid
    & $exe --render-preview (Join-Path $docsSource 'preview-en-compact.png') --lang en
    & $exe --render-preview (Join-Path $docsSource 'preview-en-popup.png') --lang en --lid --popup
    Copy-Item (Join-Path $docsSource '*.png') $docsOut -Force

    Write-Host ''
    Get-ChildItem $out -Recurse -File | Select-Object @{n = 'File'; e = { $_.FullName.Substring($out.Length + 1) } }, @{n = 'KB'; e = { [math]::Round($_.Length / 1KB, 1) } } | Format-Table -AutoSize
} finally {
    Pop-Location
}
