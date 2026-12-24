# Screen Rest Rust

A lightweight native Windows tray app for managing display timeout, sleep timeout, and keeping your PC awake. Screen Rest Rust is written in Rust and uses Win32 and GDI+ directly in a single process, with no .NET, WPF, WinForms, Electron, or WebView2 runtime.

![Screen Rest panel in English](docs/preview-en.png)

![Screen Rest panel in Thai](docs/preview-th.png)

## Download

Prebuilt Windows x64 packages are available on the [Releases page](https://github.com/galaxiaX/screen-rest-rust/releases/latest).

1. Download `screen-rest-rust-v0.1.0-windows-x64.zip` and extract it.
2. Run `ScreenRestRust.exe` to open the panel.
3. Or install per-user from the extracted folder with `.\scripts\install.ps1 -NoLaunch`, which creates a Start Menu shortcut.

The release is unsigned, so Windows SmartScreen may show a warning. You can build from source with the steps below if you prefer.

## Features

- **Native tray host and aurora panel** in one process with a single-instance guard
- **Display and sleep timers:** timeout presets, a custom 1-minute-step slider, minus/plus buttons, and a real Windows sleep timeout toggle with presets
- **Keep awake:** 30-minute, 1-hour, and 2-hour options using Windows power requests, with the countdown continuing after the panel closes
- **Laptop lid behavior:** choose Keep running or Sleep and restore the previous AC/DC lid action when turned off
- **Turn off screen now:** turns off the display immediately after the panel closes, while apps and downloads keep running
- **Start with Windows:** optional, off by default, using its own `ScreenRestRust` Run entry
- **13 languages** with per-language fonts, native language names, and a language popup list
- **Keyboard and mouse support:** Tab/Shift+Tab focus navigation, arrow keys, Space/Enter, Esc, slider dragging, click-away dismissal, and header dragging
- **Accessibility:** a custom MSAA (`IAccessible`) tree exposes controls and values to Windows UI Automation, with localized names and focus events
- **Lightweight:** about a 2.4 MB executable; see [Performance](#performance)

## Requirements

- Windows 10 or 11, 64-bit (developed and tested on Windows 11)
- Rust stable with the MSVC toolchain and Visual Studio Build Tools with the **Desktop development with C++** workload for building from source

## Build from source

```powershell
git clone https://github.com/galaxiaX/screen-rest-rust.git
cd screen-rest-rust
cargo test --locked
cargo build --release --locked
.\target\release\ScreenRestRust.exe
```

Or build and package the release folder, scripts, and preview images:

```powershell
.\scripts\build-release.ps1
```

The packaged files are written to `artifacts\release\`.

## Run and install

```powershell
# Open the panel (starts the tray host if needed)
.\artifacts\release\ScreenRestRust.exe

# Start quietly in the tray only
.\artifacts\release\ScreenRestRust.exe --silent

# Used by the optional Windows startup entry
.\artifacts\release\ScreenRestRust.exe --startup

# Install per-user to %LOCALAPPDATA%\Programs\ScreenRestRust and create a Start Menu shortcut
.\artifacts\release\scripts\install.ps1 -NoLaunch

# Optional: also add the startup Run entry (off by default)
.\artifacts\release\scripts\install.ps1 -EnableStartup

# Uninstall (keeps settings unless -RemoveSettings is passed)
.\artifacts\release\scripts\uninstall.ps1 -RemoveSettings
```

Launching the executable while a tray host is already running sends a show request to that host and exits.

For preview or layout testing without starting the tray host:

```powershell
.\artifacts\release\ScreenRestRust.exe --render-preview .\preview-en.png --lang en --lid
$env:SCREENREST_RUST_FORCE_LID = '1'
.\artifacts\release\ScreenRestRust.exe
```

## Data and privacy

Screen Rest Rust runs entirely offline. It does not make network requests, collect telemetry, or require an account.

- Settings and a local log are stored in `%LOCALAPPDATA%\ScreenRestRust\settings.json` and `app.log`
- Installed folder: `%LOCALAPPDATA%\Programs\ScreenRestRust`
- Start Menu shortcut: `Screen Rest Rust.lnk`
- Optional startup value: `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\ScreenRestRust`
- The app only changes the Windows power settings needed for the options you use and restores the previous lid action when lid handling is turned off. It keeps its own settings and startup value separate from other Screen Rest versions.

The installer and uninstaller are plain PowerShell scripts; read them before running if you prefer to inspect what they change.

## Performance

Measured on Windows 11 x64 at 3440 x 1440 and 96 DPI, release build, one process. Values are **Working set / Private working set / Committed** in MB.

| State | Screen Rest Rust 0.1.0 |
| --- | ---: |
| Executable size | about 2.4 MB |
| Tray only after idle trim | about 0.7 / 0.3 / 5.0 MB |
| Panel open, first time | about 27-29 / 8 / 9 MB |
| Panel open, warm reopen | about 10-17 / 5-6 / 9-10 MB |
| Closed and settled | about 0.8-1.6 / 0.3-0.5 / 6-6.5 MB |
| Opening the panel | about 47-70 ms |

Working set can fall below 1 MB in the tray because Windows pages out unused memory pages; it rises again when the panel is opened. Numbers vary with Windows build, graphics driver, and launch path.

## Known limitations and testing gaps

- Code signing is not set up; the executable and install scripts are unsigned.
- Physical laptop lid and battery hardware behavior has not been tested on a battery-powered laptop.
- Full Narrator or NVDA sessions have not been manually tested.
- Display scaling above 96 DPI and sign-in/reboot startup have not been exercised end to end.
- The turn-off-screen-now action and a full keep-awake expiry were not included in the final live test pass; see the source for the Windows power request implementation.
- The Windows 11 tray icon promotion edits the per-icon `NotifyIconSettings` entry once Explorer creates it; after manual removal of that entry, Explorer may keep stale tray metadata until it rebuilds. Launching from the Start Menu shortcut or the exe still works.

## Contributing

Bug reports and focused pull requests are welcome. See [CONTRIBUTING.md](CONTRIBUTING.md).

## License

Screen Rest Rust is released under the [MIT License](LICENSE).

Bundled Inter and Sarabun fonts remain under the SIL Open Font License 1.1; see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) and the license files in `assets/fonts/`.
