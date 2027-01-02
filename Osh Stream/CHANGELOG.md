# Changelog

All notable changes to Osh Stream are listed here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/).

## [Unreleased]

## [1.2.3] - 2027-01-02

### Fixed

- Use the current `sessionid_ss` value when mirroring it to `sessionid` for TikTok requests.

## [1.2.2] - 2027-01-02

### Fixed

- Align TikTok LIVE requests with the working LIVE Studio client: use the browser's timezone and
  screen metadata, deduplicated cookies, and a single TikTok User-Agent.
- Avoid duplicate `prepare` heartbeats and only switch to `living` after RTMP is actually connected.
- Retry non-terminal heartbeat responses instead of treating TikTok's transient/unknown codes as a
  new room failure.

## [1.2.1] - 2027-01-02

### Fixed

- Stop the TikTok RTMP stream and clear its expired key when TikTok rejects a heartbeat, instead
  of leaving the UI stuck in a live state.
- Propagate heartbeat errors from every 5-second anchor ping instead of silently ignoring them.

## [1.2.0] - 2027-01-02

### Fixed

- Reworked the TikTok LIVE room lifecycle to use Rust-side LIVE Studio-compatible requests.
- Added regional webcast host selection, request identity fields, cookie forwarding, and POST body
  `x-ss-stub` hashes.
- Added `prepare`, `living`, and explicit `finish` anchor heartbeats so rooms stay synchronized with
  the RTMP stream.

## [1.1.9] - 2027-01-02

### Fixed

- Restored the TikTok Edge browser startup flow to the stable pre-Chat behavior; LIVE sessions no
  longer use headless-browser flags or automation-detection overrides.

## [1.1.8] - 2027-01-02

### Removed

- Removed the TikTok LIVE Chat panel and its browser scraper.

## [1.1.7] - 2027-01-02

### Added

- Vertical OBS-style audio mixer strips and Windows-style titlebar controls.
- Purple application theme.

### Fixed

- Browser Source frames now republish the active composition whenever a browser page produces a
  new screencast frame, so animated overlays such as Gamepad Viewer keep moving instead of staying
  on their first frame.

## [1.1.0] - 2026-12-15

**Phone Mirroring** for Android and iPhone, in three modes, from View › Phone Mirroring (Android
& iOS)… or Sources › + › Phone Mirroring. No phone program is bundled: Osh Stream stays one ~10 MB
MIT executable.

### Added

- **Easy mode (no ADB · Android & iOS)**: a built-in RTMP receiver (port 1935, a stream key) for
  Larix Broadcaster, PRISM Live Studio or Moblin over Wi-Fi or USB tethering / Personal Hotspot
  over USB, with a QR code of the full URL, the computer's addresses (USB tethering first), and
  Copy buttons. H.264 and AAC are decoded with Windows' own Media Foundation decoders. The phone
  is a **Phone Mirroring** scene layer (Fit, turns with the phone) and its sound the **Phone
  Audio** mixer channel (volume, mute, meter, filters, monitoring, tracks).
- **Auto-crop black bars** (on by default, in the Easy tab and in the layer's Properties): the
  bars a phone app puts around a 20:9 / 19.5:9 screen in its 16:9 picture (pillarbox or
  letterbox) are found and cut, and the layer takes the shape of what is left. A narrower crop is
  taken only once it has held for about a second with even bars on both sides, so a dark game
  scene never zooms in; a wider picture (the phone left a dark screen, or turned) is shown at
  once. A crop set by hand is applied within what is left.
- **Android Pro (scrcpy · USB & Wi-Fi)**:
  - scrcpy and its adb are found in a path chosen by hand, `%APPDATA%\screen-x\tools\scrcpy`,
    `PATH`, WinGet or Scoop, or downloaded in one click from Genymobile/scrcpy's latest GitHub
    release: only `https://github.com/Genymobile/scrcpy/releases/download/` links are taken, the
    zip's SHA-256 is checked against the release's `SHA256SUMS.txt` (and GitHub's digest), every
    name in it is checked before it is unpacked (no Zip Slip) with Windows' `tar.exe` into a
    folder of its own, then moved into place. Progress shows Checking / Downloading / Verifying /
    Extracting.
  - A 3-step guide to turning on USB debugging; the phones adb sees (USB or Wi-Fi, Ready /
    Unauthorized / Offline, model), listed again every few seconds.
  - Wireless: **Switch USB › Wi-Fi** in one click (the phone's Wi-Fi address, `adb tcpip 5555`,
    `adb connect`; the cable can then be unplugged), **Android 11+ Wireless debugging pairing**
    (address and 6-digit code, no cable), and **Connect / Disconnect** to `IP:Port`, remembering
    the last address.
  - scrcpy settings: max size (original, 720, 1080, 1440), max FPS (30, 60, 120), bitrate, phone
    audio, mirror only (no control), borderless window, and with control: screen off, stay awake,
    show touches.
  - The mirror's window joins the active scene and `scrcpy.exe`'s sound the mixer once it opens
    (both on by default). A phone that cannot mirror its sound (Android 10 or older, or locked on
    Android 11) mirrors the picture with a clear notice; an unauthorized or missing phone is told
    as such.
- **iOS (AirPlay & USB Capture)**:
  - The iPhone's own Screen Mirroring, no app on it, through UxPlay: `uxplay.exe` or
    uxplay-windows (`winget install leapbtw.uxplay`) is found where it is installed, or a link to
    its releases, the winget command to copy and a Browse button are offered. Receiver name
    (default "Osh Stream"), resolution and `-nohold` are passed on UxPlay's command line, or written
    to uxplay-windows' `arguments.txt` (the user's own kept once as a backup). Its video window
    joins the active scene each time an iPhone starts mirroring, and its sound the mixer.
  - Over a cable: USB-C / Lightning to HDMI capture cards are listed with a one-click Add to
    Scene, and Easy mode with Personal Hotspot over USB is suggested where no capture card is at
    hand (Apple keeps QuickTime's USB mirroring to macOS).
- Every new text is translated into all 12 languages.

### Security

- scrcpy, adb and UxPlay run as separate processes, never bundled: without `__COMPAT_LAYER` in
  their environment and without a console window; adb's commands always with a 10 s limit, on a
  background thread. scrcpy and UxPlay run inside a Windows job object
  (`JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`, watched with `QueryInformationJobObject`) so they and
  everything they start end when mirroring stops or Osh Stream closes or crashes.

## [1.0.1] - 2026-12-15

### Fixed

- Browser Source: widgets from Indofinity, Fugitech, TikFinity, StreamElements and other sites
  that redirect or move the page to another renderer no longer stop at
  `Page.startScreencast: {"code":-32000,"message":"Not attached to an active page"}`. The page
  is now waited for after it is opened (4.5 s at most, for widgets kept open by a stream), the
  screencast is tried again while the page is between two documents, and the page is attached
  again from the browser's page list when its connection loses it. A redirect or reload while
  live gets its size, clear background and custom CSS again, and the screencast goes on.
- Browser Source: the page shown is the browser's blank page (or the one shown before), never an
  extension, DevTools or `edge://` page; a blank one is opened if the browser lists none.
- Browser Source: the page no longer reports itself as a headless or automated browser
  (`HeadlessChrome`/`HeadlessEdg` removed from the user agent, no `navigator.webdriver`), which
  some widgets refused. Events that arrive while a command is answered are no longer dropped,
  so a screencast frame is never left unacknowledged.
- Browser Source & TikTok LIVE: starting Osh Stream from the Windows Start Menu or Explorer
  (where Windows sets `__COMPAT_LAYER=DetectorsAppHealth`) no longer fails with
  `The browser did not respond.`. `__COMPAT_LAYER` is stripped from the browser's environment so
  Edge/Chrome does not exit to relaunch itself, and the browser job now checks all active
  processes in the Windows Job Object rather than only the initial launcher PID.
- Browser Source: animated alerts (Sociabuzz, Saweria, Indofinity, etc.) no longer freeze on screen
  after finishing. Every in-flight `Page.screencastFrame` is now queued and acknowledged so
  Chromium never stalls on its in-flight limit, and a single settle screenshot runs once the page
  goes quiet so a dropped end-of-animation clear frame always reaches the canvas.

### Added

- Image layers read JPEG/JPG, WebP and BMP as well as PNG, known by the file's content rather
  than its name (a `.JPG`, or a JPEG named `.png`, opens). A JPEG is turned upright as its EXIF
  orientation says. The size limits (8192 a side, no more pixels than 8K) are checked from the
  header before any pixel memory is taken, as for PNG.
- The image file dialog offers PNG, JPG, JPEG, WebP and BMP.

### Changed

- Image error messages say "image" instead of "PNG" (all 12 languages).

## [1.0.0] - 2026-12-14

First standalone release of **Osh Stream**.

### Added

- Brand identity: **Osh Stream** name and logo (`assets/icon.png`), used for the executable, the
  window, the installer and the tray. The tray shows a red dot while recording and a red bar while
  live, and both stay legible at 16 px.
- Multi-scene compositing on the GPU (Direct3D 11): scenes, sources, transforms and transitions.
- Livestreaming over RTMP/RTMPS, multistreaming to several targets at once, and a stream delay.
- TikTok LIVE: sign in, room set-up, and category/game tag selection.
- Browser sources rendered by a headless Microsoft Edge with its own profile.
- Audio DSP filters per channel, multi-track MP4 recording, and audio monitoring.
- H.264, HEVC and AV1 encoding, with a choice of GPU and encoder (NVENC, Quick Sync, AMF, or the
  software fallback).
- Font Browser: fonts downloaded only when you choose them, for text sources.
- Smooth motion blur on the GPU for capture sources.
- Optional post-record upscale to 1440p or 4K with FFmpeg (Lanczos scaling plus CAS sharpening).
- Named profiles to switch between set-ups.
- Stream keys encrypted at rest with Windows DPAPI.
- Interface in 12 languages, including Bahasa Indonesia.

### Changed

- Settings live in `%APPDATA%\screen-x`, and the installer puts the app in
  `%LOCALAPPDATA%\Programs\osh-stream`.
- External update checks are disabled safely to keep the application self-contained.
