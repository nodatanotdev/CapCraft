<div align="center">

<a href="https://github.com/nodatanotdev/CapCraft/releases/latest"><img src="assets/logo.png" width="200" alt="CapCraft logo"></a>

# CapCraft

**A free, open-source video editor for Windows, Android, and Linux, written in Rust.**<br>
No watermark. No account needed. Your files stay on your device.

[📦 Download](#download) • [⚡ Highlights](#highlights) • [✨ Showcase](#showcase) • [📋 Features](#features) • [🐧 Linux](#linux) • [🧵 How it works](#how-it-works) • [❓ FAQ](#faq) • [💬 Community](#community) • [Bahasa Indonesia](README.md)

<a href="https://github.com/nodatanotdev/CapCraft/releases/latest"><img src="https://img.shields.io/github/v/release/nodatanotdev/CapCraft?label=release&color=5865F2" alt="release"></a> <a href="https://github.com/nodatanotdev/CapCraft/releases"><img src="https://img.shields.io/github/downloads/nodatanotdev/CapCraft/total?label=downloads&color=2EA44F" alt="downloads"></a> <a href="https://github.com/nodatanotdev/CapCraft/stargazers"><img src="https://img.shields.io/github/stars/nodatanotdev/CapCraft?label=stars&style=flat&color=E3B341&logo=github&logoColor=white" alt="stars"></a> <a href="https://www.rust-lang.org"><img src="https://img.shields.io/badge/rust-2024_edition-F46623?&logo=rust&logoColor=white" alt="rust"></a> <a href="https://github.com/emilk/egui"><img src="https://img.shields.io/badge/ui-egui_%2F_wgpu-E83E8C?" alt="egui and wgpu"></a> <a href="https://github.com/nodatanotdev/CapCraft/releases/latest"><img src="https://img.shields.io/badge/platform-Windows_%7C_Android_%7C_Linux-0969DA?" alt="Windows, Android, and Linux"></a> <a href="LICENSE"><img src="https://img.shields.io/github/license/nodatanotdev/CapCraft?label=license&color=D73A49" alt="license"></a> <a href="https://github.com/nodatanotdev/CapCraft/forks"><img src="https://img.shields.io/github/forks/nodatanotdev/CapCraft?label=forks&style=flat&color=8250DF&logo=github&logoColor=white" alt="forks"></a> <a href="https://github.com/nodatanotdev/CapCraft/issues"><img src="https://img.shields.io/github/issues/nodatanotdev/CapCraft?label=issues&color=BF8700" alt="issues"></a> <a href="https://github.com/nodatanotdev/CapCraft/actions/workflows/rilis.yml"><img src="https://img.shields.io/github/actions/workflow/status/nodatanotdev/CapCraft/rilis.yml?branch=main&label=build" alt="build"></a>

Developed and maintained by [nodatanotdev](https://github.com/nodatanotdev).

</div>

## ⚡ Highlights

<img src="docs/gambar/demo-filter.gif" width="100%" alt="Switching filters in CapCraft while the video plays">

Swap filters while the video plays. The preview and the export are drawn by the same engine, so what you see is what you get.

- 🔒 **Your files stay on your device.** Auto subtitles, background removal and auto-reframing run locally.
- 🚫 **No watermark, no sign-in.** Every editing feature works without an account.
- 🤖 **Bring your own AI.** The optional agent works with Claude, OpenAI, Gemini, OpenRouter or a local server, and you choose what it may see.
- 🦀 **One Rust codebase** for Windows, Android, and Linux.

> **The interface is in Indonesian only for now.** Help with translation is welcome; please open an issue first.

## ✨ Showcase

| Home (Windows) | AI lab (Android) |
|:---:|:---:|
| <img src="docs/gambar/beranda-windows.png" width="100%" alt="Home"> | <img src="docs/gambar/lab-ai-android.png" width="100%" alt="AI lab"> |

## 📦 Download

| Platform | File | Needs |
|---|---|---|
| 🪟 Windows | `CapCraft-Setup-<version>.exe` | 64-bit Windows. The installer has no publisher certificate yet, so SmartScreen may warn you. |
| 🤖 Android | `CapCraft-<version>.apk` | Android 10 or newer, arm64. Android will ask for permission to install from outside the Play Store. |
| 🐧 Linux | `capcraft_<version>_amd64.deb` | Debian/Ubuntu/Zorin x86_64. Install with `sudo apt install ./capcraft_<version>_amd64.deb`, then open it from the app menu. |

From the [latest release](https://github.com/nodatanotdev/CapCraft/releases/latest), then:

1. Install it and open CapCraft.
2. Press **Buat proyek** (on phones: **Video baru**) and add a video.
3. Cut it on the timeline, then press **Ekspor**. Auto subtitles download a speech model on first use.

**Won't open?** [File a report](https://github.com/nodatanotdev/CapCraft/issues) with your device model and Windows or Android version.

## 📋 Features

| | |
|---|---|
| ✂️ **Editing** | Multi-track timeline, speed curves, keyframes, object tracking, text-based editing |
| 🎨 **Look** | 120 effects, 118 filters, 106 transitions, 52 caption styles, color wheels, HSL, curves, `.cube` LUTs |
| 💬 **Subtitles** | Speech to text on your device, SRT import and export |
| 🧍 **People** | Background removal without a green screen, face retouching, auto-reframing |
| 🎵 **Sound** | 72 music tracks and 71 sound effects made from code, voice recording, text to speech |
| 🤖 **AI agent** | Describe the video and let your chosen AI assemble a first cut |
| 📤 **Export** | 480p to 8K, MP4 or MOV, H.264 or HEVC |

**Not there yet:** macOS and iOS builds, Linux packages for architectures other than x86_64, other interface languages, Google sign-in and cloud sync in the official release, team editing, online templates, and AI image or video generation.

## Linux

On Linux, CapCraft is available as an official `.deb` in the [latest release](https://github.com/nodatanotdev/CapCraft/releases/latest) (Debian/Ubuntu/Zorin, x86_64) — or build from source; see [LINUX.md](docs/LINUX.md) (in Indonesian). The implementation plan is in [RENCANA-LINUX.md](docs/RENCANA-LINUX.md) (in Indonesian).

## 🧵 How it works

The UI uses [egui](https://github.com/emilk/egui). Effects, filters and transitions are rendered on the GPU through wgpu, with the same compositor for preview and export. FFmpeg runs as a separate process for decoding and encoding, and whisper.cpp handles speech recognition.

## ❓ FAQ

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

## 💬 Community

Bug reports, ideas and pull requests are welcome on [GitHub Issues](https://github.com/nodatanotdev/CapCraft/issues); start with [CONTRIBUTING.md](CONTRIBUTING.md) (in Indonesian). Visit the [download website](https://nodatanotdev.github.io/CapCraft/) too. A star on GitHub helps other people find CapCraft.

## License

CapCraft's code is [MIT](LICENSE), © 2026 Vexana Digital. Bundled components keep their own licenses, including FFmpeg (GPL); see [LISENSI.md](LISENSI.md).

CapCraft is developed and maintained by [nodatanotdev](https://github.com/nodatanotdev), as a continuation of the original project under the MIT license (full credits in [CREDITS.md](docs/CREDITS.md)).

CapCraft is an independent project and is not affiliated with CapCut or ByteDance.
