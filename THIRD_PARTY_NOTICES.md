# Third-party notices

Screen Rest Rust source code is released under the MIT License (see `LICENSE`). The bundled fonts remain under their own licenses.

## Inter

- Files: `assets/fonts/Inter-Regular.ttf`, `Inter-SemiBold.ttf`, `Inter-Bold.ttf`
- Copyright (c) 2016 The Inter Project Authors (https://github.com/rsms/inter)
- License: SIL Open Font License, Version 1.1
- Full license text: `assets/fonts/Inter-OFL.txt`
- Source: official static fonts from the Inter project (v4.1 package)

## Sarabun

- Files: `assets/fonts/Sarabun-Regular.ttf`, `Sarabun-SemiBold.ttf`, `Sarabun-Bold.ttf`
- Copyright 2018 The Sarabun Project Authors (https://github.com/cadsondemak/Sarabun)
- License: SIL Open Font License, Version 1.1
- Full license text: `assets/fonts/Sarabun-OFL.txt`
- Source: Google Fonts repository, `ofl/sarabun`

Both font families are redistributed unmodified. Their OFL license files are copied next to the fonts and into release artifacts under `licenses/`.

The panel background, hero background and logo PNG artwork are part of the Screen Rest project and are redistributed under the same MIT License as the source code.

## Rust crates

- `windows-sys` (Win32 API bindings): MIT OR Apache-2.0
- `serde` (serialization): MIT OR Apache-2.0
- `serde_json` (JSON): MIT OR Apache-2.0

Transitive dependencies are locked in `Cargo.lock` and are used under permissive licenses (MIT, Apache-2.0, Unicode-3.0, or Unlicense alternatives). Copyright notices and full license texts for each crate are available from its package on crates.io.

## Windows system components

The application calls Windows system DLLs directly (`user32`, `gdi32`, `gdiplus`, `shell32`, `shlwapi`, `powrprof`, `advapi32`, `kernel32`). They are part of Windows and are not redistributed with this application.
