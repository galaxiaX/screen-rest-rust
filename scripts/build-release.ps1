[CmdletBinding()]
param([string]$Configuration = 'release', [string]$Version = '')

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
if (-not $Version) {
    $manifest = Get-Content -LiteralPath (Join-Path $root 'Cargo.toml') -Raw
    if ($manifest -match '(?m)^version\s*=\s*"([^"]+)"') { $Version = $Matches[1] } else { throw 'Could not read package version from Cargo.toml.' }
}

Push-Location $root
try {
    & $cargoExe test --locked
    if ($LASTEXITCODE -ne 0) { throw 'cargo test failed.' }
    & $cargoExe build --release --locked
    if ($LASTEXITCODE -ne 0) { throw 'cargo build failed.' }

    $out = Join-Path $root 'artifacts\release'
    New-Item -ItemType Directory $out -Force | Out-Null
    $exe = Join-Path $out 'ScreenRestRust.exe'
    Copy-Item (Join-Path $root 'target\release\ScreenRestRust.exe') $exe -Force

    foreach ($doc in 'README.md', 'README.th.md', 'CHANGELOG.md', 'LICENSE', 'THIRD_PARTY_NOTICES.md') {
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

    $dist = Join-Path $root 'dist'
    New-Item -ItemType Directory -Path $dist -Force | Out-Null
    $name = "screen-rest-rust-v$Version-windows-x64"
    $stage = Join-Path $dist "stage\$name"
    if (Test-Path $stage) { Remove-Item -LiteralPath $stage -Recurse -Force }
    New-Item -ItemType Directory -Path $stage -Force | Out-Null
    foreach ($item in 'ScreenRestRust.exe', 'README.md', 'README.th.md', 'CHANGELOG.md', 'LICENSE', 'THIRD_PARTY_NOTICES.md', 'scripts', 'licenses', 'docs') {
        Copy-Item (Join-Path $out $item) $stage -Recurse -Force
    }
    $zip = Join-Path $dist "$name.zip"
    if (Test-Path $zip) { Remove-Item -LiteralPath $zip -Force }
    Compress-Archive -Path (Join-Path $stage '*') -DestinationPath $zip

    $iscc = Get-Command iscc -ErrorAction SilentlyContinue
    if (-not $iscc) {
        $candidates = @(
            (Join-Path $env:LOCALAPPDATA 'Programs\Inno Setup 6\ISCC.exe'),
            (Join-Path ${env:ProgramFiles(x86)} 'Inno Setup 6\ISCC.exe'),
            (Join-Path $env:ProgramFiles 'Inno Setup 6\ISCC.exe')
        )
        $found = $candidates | Where-Object { $_ -and (Test-Path $_) } | Select-Object -First 1
        if ($found) { $iscc = Get-Item $found }
    }
    if (-not $iscc) { throw 'Inno Setup 6 (ISCC.exe) was not found. Install it from https://jrsoftware.org/isinfo.php.' }
    $isccExe = if ($iscc -is [System.Management.Automation.CommandInfo]) { $iscc.Source } else { $iscc.FullName }
    & $isccExe "/DAppVersion=$Version" (Join-Path $root 'installer\screen-rest.iss')
    if ($LASTEXITCODE -ne 0) { throw 'ISCC failed.' }

    $files = @($zip, (Join-Path $dist "ScreenRestRust-Setup-$Version.exe"))
    $lines = foreach ($file in $files) {
        $hash = (Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash.ToLowerInvariant()
        "$hash  $(Split-Path -Leaf $file)"
    }
    Set-Content -LiteralPath (Join-Path $dist 'SHA256SUMS.txt') -Value $lines -Encoding ascii

    Write-Host ''
    Get-ChildItem -LiteralPath $dist -File | Where-Object { $_.Name -ne 'SHA256SUMS.txt' } | ForEach-Object {
        "$($_.Name) | $([math]::Round($_.Length / 1MB, 2)) MB"
    }
} finally {
    Pop-Location
}
