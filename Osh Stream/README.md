<p align="center">
  <img src="assets/icon.png" alt="Osh Stream logo" width="220">
</p>

<h1 align="center">Osh Stream</h1>

<p align="center">
  A lightweight Windows screen recorder and livestream studio built with Rust.
  Capture, compose, record, and stream from one native application.
</p>

<p align="center">
  <a href="https://github.com/Nabilnaufal/osh-stream/actions"><img alt="Build" src="https://img.shields.io/github/actions/workflow/status/Nabilnaufal/osh-stream/ci.yml?branch=main&style=for-the-badge&logo=github"></a>
  <a href="https://www.rust-lang.org/"><img alt="Rust" src="https://img.shields.io/badge/Rust-2024_edition-000000?style=for-the-badge&logo=rust&logoColor=white"></a>
  <img alt="Windows 10 and 11" src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D6?style=for-the-badge&logo=windows&logoColor=white">
  <a href="LICENSE"><img alt="MIT License" src="https://img.shields.io/badge/License-MIT-22C55E?style=for-the-badge"></a>
</p>

<p align="center">
  <img src="docs/images/main-window.png" alt="Osh Stream main window" width="900">
</p>

## Overview

Osh Stream is a native Rust application for **Windows 10 and Windows 11 (64-bit)**. It combines screen capture, scene composition, audio mixing, recording, replay buffer, multistreaming, phone mirroring, browser overlays, and TikTok LIVE in one focused desktop tool.

The application is designed to stay small and responsive: frames are kept on the GPU where possible, hardware encoders are supported, and optional tools are downloaded only when you use the related feature.

## Features

### Capture and scenes

- Multi-scene GPU compositor with display, window, webcam, image, text, phone, and browser sources.
- Move, resize, crop, layer, and transition sources in the live preview.
- GPU motion blur for capture sources.
- Headless Microsoft Edge browser sources for alerts, chats, and web overlays.
- Android mirroring through scrcpy and iOS mirroring through AirPlay/UxPlay or a capture card.

### Streaming

- RTMP and RTMPS output with common service presets or a custom server.
- Multistream to multiple targets, each with its own stream key.
- Stream delay and configurable output settings.
- TikTok LIVE sign-in, room setup, and category/game-tag selection.

### Recording and audio

- H.264, HEVC, and AV1 encoding where supported.
- NVIDIA NVENC, Intel Quick Sync, AMD AMF, and software fallback through Windows Media Foundation.
- Recording pause, replay buffer, screenshots, and global hotkeys.
- Multi-track MP4 and per-application audio capture.
- Noise suppression, mixer filters, meters, and audio monitoring.
- Automatic repair of recordings interrupted by a crash or power loss.

### Profiles and tools

- Named profiles with import/export support.
- Stream keys encrypted at rest with Windows DPAPI.
- Optional FFmpeg post-record upscale to 1440p or 4K.
- 12 interface languages, including Bahasa Indonesia.
- Portable mode: place `settings.json` beside `osh-stream.exe`.

## Requirements

- Windows 10 or Windows 11, 64-bit.
- Microsoft Edge for browser sources and TikTok LIVE sign-in.
- A hardware encoder is recommended. Without one, Osh Stream falls back to software encoding and uses more CPU.
- FFmpeg is optional and required only for post-record upscale.

## Installation

Download the latest Windows release from the [Releases](https://github.com/Nabilnaufal/osh-stream/releases) page.

### Quick test with the executable

For the simplest Windows test, download **`osh-stream.exe`** directly from the release assets and run it on Windows 10/11 x64. The executable is portable and does not require installation. Releases include SHA-256 checksums and are scanned with Microsoft Defender in the release workflow before publishing.

### Installer

Run the `osh-stream-*-windows-x64.msi` installer. It installs per-user without administrator rights and creates a Start Menu shortcut. A Desktop shortcut can be selected during installation.

### Portable version

Extract `osh-stream-*-portable-windows-x64.zip` and run:

```text
osh-stream.exe
```

Use the actual filename `osh-stream.exe`; the line above is intentionally shown as a code example without a shell command.

## User data and upgrade compatibility

Osh Stream keeps existing user data at:

```text
%APPDATA%\screen-x\
```

The `screen-x` folder is a compatibility identifier retained from the previous product name. It preserves settings, encrypted stream keys, TikTok LIVE login data, Edge profiles, browser overlays, installed fonts, and downloaded tools during the upgrade to Osh Stream.

The installer similarly keeps the legacy registry location used for upgrade detection. These internal compatibility identifiers are not the product branding and should not be renamed.

## Build from source

Install:

- [Rust 1.95 or newer](https://rustup.rs/)
- Visual Studio Build Tools with the **Desktop development with C++** workload
- WiX Toolset v6 when building the MSI installer

Build the Windows executable:

```powershell
cargo build --locked --release
```

The executable is created at:

```text
target\release\osh-stream.exe
```

Run checks before submitting changes:

```powershell
cargo fmt --all -- --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
```

### Build the MSI

```powershell
.\installer\build.ps1 `
  -BinDir .\target\release `
  -Out .\release\osh-stream-1.1.2-windows-x64.msi `
  -Version 1.1.2
```

The icon is read from `assets/icon.png`. `build.rs` generates the Windows `.ico`, executable icon, tray icon, and installer icon from that source file during the build.

## Release

Create and push a version tag from the `main` branch:

```powershell
git add .
git commit -m "Prepare Osh Stream release"
git push origin main
git tag v1.1.2
git push origin v1.1.2
```

The release workflow builds the Windows executable and MSI, creates the portable ZIP, generates SHA-256 checksums, and publishes the GitHub Release.

## Project structure

```text
.
├── assets/                 # Osh Stream logo and preview background
├── docs/images/            # Documentation screenshots
├── installer/              # WiX MSI definition and PowerShell scripts
├── src/                    # Rust application code
│   ├── app/                # UI and application state
│   ├── win/                # Windows capture, encoding, and system integration
│   ├── tiktok.rs           # TikTok LIVE integration
│   ├── browser.rs          # Browser overlays
│   └── config.rs           # Settings, profiles, and compatibility data
├── .github/workflows/      # CI and Windows release workflow
├── Cargo.toml
└── README.md
```

## License

Developed by **Nabil** and released under the [MIT License](LICENSE).

Third-party dependency licenses can be generated with:

```powershell
cargo about generate about.hbs
```
