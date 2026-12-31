<div align="center">

<img src="assets/logo.png" width="96" alt="CapCraft logo">

# CapCraft

**A free, open-source video editor for Windows, Android, and Linux, written in Rust. No watermark, no account required.**

<a href="https://github.com/nodatanotdev/CapCraft/releases/latest"><img src="https://img.shields.io/github/v/release/nodatanotdev/CapCraft?label=release&color=5865F2" alt="release"></a> <a href="https://github.com/nodatanotdev/CapCraft/releases"><img src="https://img.shields.io/github/downloads/nodatanotdev/CapCraft/total?label=downloads&color=2EA44F" alt="downloads"></a> <a href="https://github.com/nodatanotdev/CapCraft/stargazers"><img src="https://img.shields.io/github/stars/nodatanotdev/CapCraft?label=stars&style=flat&color=E3B341&logo=github&logoColor=white" alt="stars"></a> <a href="https://www.rust-lang.org"><img src="https://img.shields.io/badge/rust-2024_edition-F46623?&logo=rust&logoColor=white" alt="rust"></a> <a href="https://github.com/emilk/egui"><img src="https://img.shields.io/badge/ui-egui_%2F_wgpu-E83E8C?" alt="egui and wgpu"></a> <a href="https://github.com/nodatanotdev/CapCraft/releases/latest"><img src="https://img.shields.io/badge/platform-Windows_%7C_Android_%7C_Linux-0969DA?" alt="Windows, Android, and Linux"></a> <a href="LICENSE"><img src="https://img.shields.io/github/license/nodatanotdev/CapCraft?label=license&color=D73A49" alt="license"></a> <a href="https://github.com/nodatanotdev/CapCraft/forks"><img src="https://img.shields.io/github/forks/nodatanotdev/CapCraft?label=forks&style=flat&color=8250DF&logo=github&logoColor=white" alt="forks"></a> <a href="https://github.com/nodatanotdev/CapCraft/issues"><img src="https://img.shields.io/github/issues/nodatanotdev/CapCraft?label=issues&color=BF8700" alt="issues"></a> <a href="https://github.com/nodatanotdev/CapCraft/actions/workflows/rilis.yml"><img src="https://img.shields.io/github/actions/workflow/status/nodatanotdev/CapCraft/rilis.yml?branch=main&label=build" alt="build"></a>

Developed and maintained by [nodatanotdev](https://github.com/nodatanotdev).

[**Website**](https://nodatanotdev.github.io/CapCraft/) · [**Windows**](https://github.com/nodatanotdev/CapCraft/releases/latest) · [**Android**](https://github.com/nodatanotdev/CapCraft/releases/latest) · [Linux](docs/LINUX.md) · [FAQ](#faq) · [Bahasa Indonesia](README.md)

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

| | |
|---|---|
| **Editing** | Multi-track timeline, speed curves, keyframes, object tracking, text-based editing |
| **Look** | 120 effects, 118 filters, 106 transitions, 52 caption styles, color wheels, HSL, curves, `.cube` LUTs |
| **Subtitles** | Speech to text on your device, SRT import and export |
| **People** | Background removal without a green screen, face retouching, auto-reframing |
| **Sound** | 72 music tracks and 71 sound effects made from code, voice recording, text to speech |
| **AI agent** | Describe the video and let your chosen AI assemble a first cut |
| **Export** | 480p to 8K, MP4 or MOV, H.264 or HEVC |

## Get started

Download the `.exe` (Windows) or `.apk` (Android 10+, arm64) from the [latest release](https://github.com/nodatanotdev/CapCraft/releases/latest), install it, create a project, drop in a video, cut it on the timeline, and press **Export**. Auto subtitles download a speech model on first use.

**Won't open?** [File a report](https://github.com/nodatanotdev/CapCraft/issues) with your device model and Windows or Android version.

## Linux

CapCraft builds and runs on Linux (Debian, Ubuntu, and Zorin, x86_64) from source today; see [LINUX.md](docs/LINUX.md) (in Indonesian). An official `.deb` in every release is planned — see [RENCANA-LINUX.md](docs/RENCANA-LINUX.md) (in Indonesian).

## How it works

The UI uses [egui](https://github.com/emilk/egui). Effects, filters and transitions are rendered on the GPU through wgpu, with the same compositor for preview and export. FFmpeg runs as a separate process for decoding and encoding, and whisper.cpp handles speech recognition.

## Not there yet

An official Linux `.deb` in the releases (planned), macOS and iOS builds, other interface languages, Google sign-in and cloud sync in the official release, team editing, and online templates.

## FAQ

<details>
<summary><b>Is it really free?</b></summary>

<br>

Yes. The code is open source under the MIT license, and exports have no watermark.

</details>

<details>
<summary><b>Are my videos uploaded?</b></summary>

<br>

No. Editing and export run on your device. The AI agent is optional and only sends what you allow, to the service you chose.

</details>

<details>
<summary><b>Why does Windows or Android show a warning?</b></summary>

<br>

The Windows installer has no publisher certificate yet, so SmartScreen may warn you. Android asks for permission because the app is installed from outside the Play Store. Download CapCraft only from this page.

</details>

<details>
<summary><b>Is it related to CapCut?</b></summary>

<br>

No. CapCraft is an independent project and is not affiliated with CapCut or ByteDance.

</details>

## Contributing

Bug reports, ideas and pull requests are welcome. Start with [CONTRIBUTING.md](CONTRIBUTING.md) (in Indonesian).

## License

CapCraft's code is [MIT](LICENSE), © 2026 Vexana Digital. Bundled components keep their own licenses, including FFmpeg (GPL); see [LISENSI.md](LISENSI.md).

CapCraft is developed and maintained by [nodatanotdev](https://github.com/nodatanotdev), as a continuation of the original project under the MIT license (full credits in [CREDITS.md](CREDITS.md)).

CapCraft is an independent project and is not affiliated with CapCut or ByteDance.
