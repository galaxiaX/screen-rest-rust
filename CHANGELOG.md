# Changelog

All notable changes to Screen Rest Rust are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/).

## [0.3.0] - 2026-12-25

### Added
- Optional global hotkeys (off by default), toggled from the tray menu:
  `Ctrl+Alt+O` turns off the screen now; `Ctrl+Alt+K` toggles a 1-hour Keep awake.
  Registration failures are logged and leave hotkeys off rather than half-working.
- Daily auto screen off submenu in the tray menu with Off and seven evening/night times
  (20:00, 21:00, 22:00, 23:00, 00:00, 01:00, 02:00). The timer is armed only for the
  next occurrence, skips a missed time after sleep if more than three minutes late and
  respects the selected interface language.
- Settings fields `HotkeysEnabled`, `ScheduleHour` and `ScheduleMinute` with defaults
  off / -1 / 0, normalization and PascalCase round-trip tests.
- Pure scheduling helpers and tests for same-day, next-day, midnight and late-wake
  cases (12 tests total).
- Hotkey and schedule status messages in English and Thai.

### Changed
- Version resource, manifest, installer and build script updated to 0.3.0.
- Settings are reset to hotkeys off and schedule off by "Reset defaults" and during
  unattended uninstall cleanup.

### Known gaps
- Daily schedule offers seven fixed times instead of an arbitrary time picker; global
  hotkeys are fixed shortcuts with no custom picker yet.
- Binaries are still unsigned; physical laptop/battery, mixed-DPI and Narrator/NVDA
  sessions remain untested on real hardware.

## [0.2.0] - 2026-12-24

### Added
- Per-user Windows installer with Start Menu shortcut, Add or Remove Programs entry,
  optional sign-in startup, clean uninstall and an optional prompt to delete local data.
- Version information, application icon and a per-monitor DPI-aware application manifest
  embedded in the executable.
- Tray context menu: open the panel, choose Keep awake Off / 30 min / 1 hr / 2 hr with
  a checkmark, turn off the screen now, reset defaults and quit.
- Reset defaults button in the panel footer (10 min display, 15 min sleep, Keep awake off,
  previous lid action restored).
- Crash-safe laptop lid handling: the previous AC/DC lid actions are saved before Windows
  is changed and restored on next launch, on normal exit, on reset and during uninstall.
- Panel and tray tooltip refresh when Windows power settings change externally.
- Headless `--enable-startup`, `--disable-startup` and `--prepare-uninstall` helper flags
  used by the installer/uninstaller.
- 10 automated unit tests for language handling, translations, duration formatting,
  settings clamping, preset tables, timeout conversion and UI classification.
- GitHub Actions CI workflow and tag-driven release workflow.

### Changed
- `settings.json` loading uses a shared `Settings::sanitize()` helper.
- Portable release package now ships alongside an installer and SHA-256 checksums.

### Known gaps
- Binaries are still unsigned.
- Global hotkeys and a daily scheduled screen-off time are not included yet.
- Physical laptop lid/battery behavior, full Narrator/NVDA sessions and DPI above 96
  have not been exercised end to end.

## [0.1.0] - 2026-12-24

- Initial public release under the MIT License with portable Windows x64 ZIP.
