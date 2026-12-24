# Contributing to Screen Rest Rust

Thanks for your interest in the project. Bug reports, focused pull requests, and documentation improvements are welcome.

## Reporting a bug

Open a GitHub Issue and include:

- Windows version and display scaling (for example Windows 11, 96 DPI)
- Laptop or desktop, and whether a lid is present
- Steps to reproduce the problem
- What you expected and what happened instead
- Whether you built from source or used a release build

Please remove personal file paths, logs, and other private information before posting.

## Development setup

1. Install Rust stable with the MSVC target.
2. Install Visual Studio 2022 Build Tools with the **Desktop development with C++** workload and the Windows SDK.
3. Build and test:

```powershell
cargo test --locked
cargo build --release --locked
.\scripts\build-release.ps1
```

## Pull requests

- Keep changes focused and consistent with the existing single-process native Win32 and GDI+ design.
- Do not add a web runtime, .NET, or a heavyweight UI framework. Staying small and native is a project goal.
- Run `cargo test --locked` and `cargo build --release --locked` before submitting.
- If you change UI behavior, verify both keyboard and mouse paths and keep the MSAA/UI Automation tree in sync.
- Update `README.md` when behavior or known limitations change.
- Do not commit `target/`, `artifacts/`, local settings, logs, or generated profile data.
- By contributing, you agree that your contribution is licensed under the MIT License in `LICENSE`.
