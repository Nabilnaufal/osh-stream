<div align="center">

<img width="220" alt="Osh Stream logo" src="Osh%20Stream/assets/icon.png" />

# Osh Stream

**Lightweight native Rust screen recorder and livestream studio for Windows 10 and Windows 11.**

Capture, compose, record, and stream from one focused desktop application.

<a href="Osh%20Stream/README.md"><img alt="Documentation" src="https://img.shields.io/badge/Documentation-Osh%20Stream-7C3AED?style=for-the-badge"></a>
<img alt="Platform" src="https://img.shields.io/badge/Platform-Windows%2010%20%7C%2011-0078D6?style=for-the-badge&logo=windows&logoColor=white">
<img alt="Rust" src="https://img.shields.io/badge/Rust-2024_edition-000000?style=for-the-badge&logo=rust&logoColor=white">
<a href="Osh%20Stream/LICENSE"><img alt="License" src="https://img.shields.io/badge/License-MIT-22C55E?style=for-the-badge"></a>

</div>

---

## Overview

Osh Stream combines screen capture, scene composition, audio mixing, recording, replay buffer, multistreaming, phone mirroring, browser overlays, and TikTok LIVE in one native Windows application.

It is built with Rust and designed to stay responsive: frames remain on the GPU where possible, hardware encoders are supported, and optional tools are downloaded only when you use the related feature.

## Highlights

- Multi-scene GPU compositor for display, window, webcam, image, text, phone, and browser sources.
- RTMP/RTMPS streaming, multistream targets, stream delay, and TikTok LIVE integration.
- H.264, HEVC, and AV1 encoding through NVIDIA, Intel, AMD, or software fallback.
- Replay buffer, screenshots, global hotkeys, multi-track MP4, and per-application audio.
- Windows DPAPI encryption for stream keys.
- Android mirroring through scrcpy and iOS mirroring through AirPlay/UxPlay or a capture card.
- Optional FFmpeg post-record upscale to 1440p or 4K.

## Requirements

- Windows 10 or Windows 11, 64-bit.
- Microsoft Edge for browser sources and TikTok LIVE sign-in.
- A DirectX 11-compatible GPU; hardware encoding is recommended.
- FFmpeg is optional and required only for post-record upscale.

## Download

Download `osh-stream.exe` for the quickest test, or use the Windows installer/portable ZIP, from [GitHub Releases](https://github.com/Nabilnaufal/osh-stream/releases).

### Quick test on Windows

1. Open the latest release.
2. Download **`osh-stream.exe`**.
3. On Windows 10/11 x64, right-click the file, open **Properties**, and confirm the digital/download information if Windows shows it.
4. Run the executable. No installation is required for this test.

Each release includes SHA-256 checksums. The release workflow also scans the executable with Microsoft Defender before publishing it.

Read the complete setup, build, release, and feature documentation in [`Osh Stream/README.md`](Osh%20Stream/README.md).

## Build from source

```powershell
cd "Osh Stream"
cargo build --locked --release
```

The executable is created at:

```text
Osh Stream\target\release\osh-stream.exe
```

## Compatibility note

Existing settings and login data remain in `%APPDATA%\screen-x\`. That legacy folder name is intentional: it preserves settings, encrypted stream keys, TikTok LIVE sessions, Edge profiles, browser overlays, installed fonts, and downloaded tools when upgrading to Osh Stream.

## License

Developed by **Nabil** and released under the [MIT License](Osh%20Stream/LICENSE).
