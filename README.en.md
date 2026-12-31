<div align="center">

<img src="assets/logo.png" width="96" alt="CapCraft logo">

# CapCraft

**A free, open-source video editor for Windows, Android, and Linux, written in Rust. No watermark, no account required.**

[![Release](https://img.shields.io/github/v/release/nodatanotdev/CapCraft?label=release)](https://github.com/nodatanotdev/CapCraft/releases/latest)
[![Build](https://img.shields.io/github/actions/workflow/status/nodatanotdev/CapCraft/rilis.yml?branch=main&label=build)](https://github.com/nodatanotdev/CapCraft/actions/workflows/rilis.yml)
[![MIT License](https://img.shields.io/github/license/nodatanotdev/CapCraft?label=license)](LICENSE)

Developed and maintained by [nodatanotdev](https://github.com/nodatanotdev).

[**Website**](https://nodatanotdev.github.io/CapCraft/) · [**Windows**](https://github.com/nodatanotdev/CapCraft/releases/latest) · [**Android**](https://github.com/nodatanotdev/CapCraft/releases/latest) · [Linux](docs/LINUX.md) · [Bahasa Indonesia](README.md)

<img src="docs/gambar/demo-filter.gif" width="860" alt="Switching filters in CapCraft while the video plays">

</div>

> **The interface is in Indonesian only for now.** Help with translation is welcome; please open an issue first.

## Download

From the [latest release](https://github.com/nodatanotdev/CapCraft/releases/latest):

| Platform | File | Notes |
|---|---|---|
| Windows | `CapCraft-Setup-<version>.exe` | 64-bit. The installer has no publisher certificate yet, so SmartScreen may warn you. |
| Android | `CapCraft-<version>.apk` | Android 10+, arm64. Android will ask for permission to install from outside the Play Store. |
| Linux | — | An official `.deb` is **planned** ([plan](docs/RENCANA-LINUX.md)); build from source for now ([guide](docs/LINUX.md), in Indonesian). |

## Why it exists

- **Your files stay on your device.** Auto subtitles, background removal and auto-reframing run locally.
- **No watermark, no sign-in.** Every editing feature works without an account.
- **Bring your own AI.** The optional agent works with Claude, OpenAI, Gemini, OpenRouter or a local server, and you choose what it may see.
- **One Rust codebase** for Windows, Android, and Linux.

## What's inside

- 120 effects, 118 filters, 106 transitions and 52 caption styles
- 72 music tracks and 71 sound effects, all generated from code
- Auto subtitles, SRT import and export, text-based editing
- Background removal, face retouching, object tracking, speed curves, keyframes
- Export from 480p to 8K, MP4 or MOV, H.264 or HEVC

## Get started

Download the `.exe` (Windows) or `.apk` (Android 10+, arm64) from the [latest release](https://github.com/nodatanotdev/CapCraft/releases/latest), install it, create a project, drop in a video, cut it on the timeline, and press **Export**. Auto subtitles download a speech model on first use.

## Linux

CapCraft builds and runs on Linux (Debian, Ubuntu, and Zorin, x86_64) from source today; see [LINUX.md](docs/LINUX.md) (in Indonesian). An official `.deb` in every release is planned — see [RENCANA-LINUX.md](docs/RENCANA-LINUX.md) (in Indonesian).

## How it works

The UI uses [egui](https://github.com/emilk/egui). Effects, filters and transitions are rendered on the GPU through wgpu, with the same compositor for preview and export. FFmpeg runs as a separate process for decoding and encoding, and whisper.cpp handles speech recognition.

## Not there yet

An official Linux `.deb` in the releases (planned), macOS and iOS builds, other interface languages, Google sign-in and cloud sync in the official release, team editing, and online templates.

## License

CapCraft's code is [MIT](LICENSE), © 2026 Vexana Digital. Bundled components keep their own licenses, including FFmpeg (GPL); see [LISENSI.md](LISENSI.md).

CapCraft is developed and maintained by [nodatanotdev](https://github.com/nodatanotdev), as a continuation of the original project under the MIT license (full credits in [CREDITS.md](CREDITS.md)).

CapCraft is an independent project and is not affiliated with CapCut or ByteDance.
