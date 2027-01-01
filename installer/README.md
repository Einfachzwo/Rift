# Rift setup for Windows 11 x64

[Download the latest setup](https://github.com/Einfachzwo/Rift/releases/latest) for a normal installation. A GitHub login and an existing OBS installation are both optional.

## Build from a clean checkout

Use an x64 PowerShell 7.2+ shell, the Rust MSVC toolchain, Windows SDK, C++ Build Tools, and [Inno Setup 7.1.1 x64](https://github.com/jrsoftware/issrc/releases/download/is-7_1_1/innosetup-7.1.1-x64.exe). The installer for the compiler has SHA-256 `8a5a6711c3766a6e5fb74f280ba0e3551e719ce94538d901fdbd1f8f9920b3f0`. The build script checks the installed compiler separately. From the repository root, adjust the path to ISCC.exe and run

```powershell
cargo fetch --locked
./release/Build-Windows.ps1 -Test
$env:CARGO_TARGET_DIR = (Resolve-Path ./target/public).Path
./installer/Build-Installer.ps1 -Compiler 'C:\Program Files\Inno Setup 7\ISCC.exe'
```

The build produces `target/public/installer/Rift-X.Y.Z-Setup.exe` and a matching `.sha256`. Use a new `-OutDir` for another build. `-WorkDir` changes the location of the isolated build directories and license cache. To package another tested build, specify `-Binary` and, if needed, the generated `-Icon`. Use the same checkout and Cargo lockfile for both steps.

The build collects notices for the Windows dependencies from the Cargo cache. On first use it also downloads a pinned webview2-rs license. The setup includes the Rift binary, documentation, notices and setup resources. Never point it at a folder of clips or copy an entire local installation into a release.

## What setup does

- Installs under `%LOCALAPPDATA%\Programs\Rift` for the current Windows user. It offers English and German, a Start menu entry and an optional desktop shortcut.
- Downloads [FFmpeg 9.0.2](https://github.com/GyanD/codexffmpeg/releases/tag/9.0.2) and [OBS Studio 33.0.3](https://github.com/obsproject/obs-studio/releases/tag/33.0.3) from upstream on the first install, about 405 MB in total. Keep at least 3 GB free during setup.
- Checks the archives and individual files using SHA-256. Only FFmpeg, FFprobe and the 44 files listed in [capture.sha256](../capture.sha256) are copied from these archives. Running setup again skips downloads for intact packages.
- Checks for Microsoft Edge WebView2 and the x64 Visual C++ runtime. A missing runtime needs an additional Microsoft download and may prompt for permission or a restart.
- Rejects a busy executable, downgrades and foreign nonempty target directories. Uninstalling leaves the Clips folder and per-user settings in place. Portable clips stay with the original copy of Rift.

## Release checks

Use a fresh Windows 11 x64 test account or VM. Check a clean install, a repair with no downloads, a synthetic clip and export, an anonymous update check and uninstall with a marker under Clips. Record which Microsoft runtimes were already present. Also test a machine missing those runtimes when one is available. The [release guide](../release/README.md) covers signing, validation and publishing.

Windows Authenticode signing is separate from the signature used by the built-in updater. The 0.3.1 installer has no Windows publisher certificate.
