# Screen Rest Rust

A lightweight native Windows tray app for managing display timeout, sleep timeout, and keeping your PC awake. Screen Rest Rust is written in Rust and uses Win32 and GDI+ directly in a single process, with no .NET, WPF, WinForms, Electron, or WebView2 runtime.

![Screen Rest panel in English](docs/preview-en.png)

![Screen Rest panel in Thai](docs/preview-th.png)

[ภาษาไทย](README.th.md)

## Download

Prebuilt Windows x64 files are available on the [Releases page](https://github.com/galaxiaX/screen-rest-rust/releases/latest).

**Installer (recommended for most people)**

1. Download `ScreenRestRust-Setup-0.3.0.exe` and run it. It installs for your user only and does not ask for administrator rights.
2. Optional installer checkboxes add a Start Menu shortcut, desktop shortcut, or quiet startup at sign-in.
3. Uninstall from **Settings > Apps > Installed apps**. The uninstaller stops the app, restores the previous laptop lid action if needed, removes its startup entry and asks whether to keep your settings and logs. Silent uninstall keeps settings and logs by default.

**Portable ZIP**

1. Download `screen-rest-rust-v0.3.0-windows-x64.zip` and extract it.
2. Run `ScreenRestRust.exe` to open the panel.
3. Or install per-user from the extracted folder with `.\scripts\install.ps1 -NoLaunch`, which creates a Start Menu shortcut.

Each release also includes `SHA256SUMS.txt`. The builds are unsigned, so Windows SmartScreen may show a warning. You can build from source with the steps below if you prefer.

## Features

- **Native tray host and aurora panel** in one process with a single-instance guard
- **Display and sleep timers:** timeout presets, a custom 1-minute-step slider, minus/plus buttons, and a real Windows sleep timeout toggle with presets
- **Keep awake:** 30-minute, 1-hour, and 2-hour options using Windows power requests, with the countdown continuing after the panel closes and shown in the tray tooltip
- **Tray context menu:** open the panel, choose Keep awake Off / 30 min / 1 hr / 2 hr (checkmarked), turn off the screen now, reset defaults, or quit
- **Optional global hotkeys:** off by default; enable from the tray menu. `Ctrl+Alt+O` turns off the screen now and `Ctrl+Alt+K` toggles a 1-hour keep-awake. If another app already owns a hotkey, Screen Rest reports it in the log and leaves hotkeys off instead of half-working
- **Daily auto screen off:** choose Off or 20:00, 21:00, 22:00, 23:00, 00:00, 01:00 or 02:00 from the tray's **Auto screen off daily** submenu. The timer is armed for the next occurrence; after waking from sleep it skips a missed time more than three minutes late instead of turning the screen off unexpectedly
- **Laptop lid behavior:** choose Keep running or Sleep and restore the previous AC/DC lid action when turned off, on normal exit, on reset, on uninstall, or automatically on the next launch after a crash
- **Reset defaults:** one button in the panel footer for 10-minute display timeout, 15-minute sleep, Keep awake off and the previous lid action
- **Turn off screen now:** turns off the display immediately after the panel closes, while apps and downloads keep running
- **Start with Windows:** optional, off by default, using its own `ScreenRestRust` Run entry
- **13 languages** with per-language fonts, native language names, and a language popup list
- **Keyboard and mouse support:** Tab/Shift+Tab focus navigation, arrow keys, Space/Enter, Esc, slider dragging, click-away dismissal, and header dragging
- **Accessibility:** a custom MSAA (`IAccessible`) tree exposes controls and values to Windows UI Automation, with localized names and focus events
- **Stays in sync:** the panel and tray tooltip refresh when Windows power settings change externally
- **Lightweight:** about a 2.5 MB executable; see [Performance](#performance)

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

Or build the release folder, portable ZIP, installer and checksums (installer needs [Inno Setup 6](https://jrsoftware.org/isinfo.php)):

```powershell
.\scripts\build-release.ps1
```

The script runs `cargo test --locked` first, writes the packaged folder to `artifacts\release\` and the distributable files to `dist\` including `SHA256SUMS.txt`.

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

- Settings and a local log are stored in `%LOCALAPPDATA%\ScreenRestRust\settings.json` and `app.log` (`HotkeysEnabled`, `ScheduleHour` and `ScheduleMinute` are saved there; schedule hour `-1` means off)
- Installed folder: `%LOCALAPPDATA%\Programs\ScreenRestRust`
- Start Menu shortcut: `Screen Rest Rust.lnk`
- Optional startup value: `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\ScreenRestRust`
- The app only changes the Windows power settings needed for the options you use. The previous lid actions are saved before they are changed and restored when lid handling is turned off, when the app exits normally, when defaults are reset, during uninstall, and automatically at the next launch if the previous session crashed. Keep awake is a temporary power request and ends when the app exits.
- Global hotkeys are unregistered when the app exits; the daily auto-off timer lives only in the running app. Neither creates a network request.

The installer is built with Inno Setup; the installer script is in `installer\screen-rest.iss`. The PowerShell scripts in `scripts\` remain available as an alternative.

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

Working set can fall below 1 MB in the tray because Windows pages out unused memory pages; it rises again when the panel is opened. Numbers vary with Windows build, graphics driver, and launch path. Version 0.2.0 added a tray menu and version 0.3.0 adds optional hotkeys and a single timer armed only for the next scheduled screen-off; performance has not been re-measured on the same hardware yet.

## Known limitations and testing gaps

- Code signing is not set up; the executable, installer and install scripts are unsigned.
- Physical laptop lid and battery hardware behavior has not been tested on a battery-powered laptop; crash-recovery and exit restore paths are implemented and unit-tested logic is limited to pure helpers.
- Full Narrator or NVDA sessions have not been manually tested.
- Display scaling above 96 DPI and sign-in/reboot startup have not been exercised end to end.
- The turn-off-screen-now action and a full keep-awake expiry were not included in the final live test pass; see the source for the Windows power request implementation.
- The daily auto-off menu offers seven fixed evening/night times rather than an arbitrary time picker, and it turns the screen off without sleeping the PC.
- Global hotkeys are fixed to `Ctrl+Alt+O` and `Ctrl+Alt+K`; there is no custom shortcut picker yet.
- The Windows 11 tray icon promotion edits the per-icon `NotifyIconSettings` entry once Explorer creates it; after manual removal of that entry, Explorer may keep stale tray metadata until it rebuilds. Launching from the Start Menu shortcut or the exe still works.

## Contributing

Bug reports and focused pull requests are welcome. See [CONTRIBUTING.md](CONTRIBUTING.md), [SECURITY.md](SECURITY.md) and [CHANGELOG.md](CHANGELOG.md).

## License

Screen Rest Rust is released under the [MIT License](LICENSE).

Bundled Inter and Sarabun fonts remain under the SIL Open Font License 1.1; see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) and the license files in `assets/fonts/`.
