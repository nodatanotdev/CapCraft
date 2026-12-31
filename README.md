<div align="center">

<a href="https://github.com/nodatanotdev/CapCraft/releases/latest"><img src="assets/logo.png" width="200" alt="Logo CapCraft"></a>

# CapCraft

**Editor video gratis dan open source untuk Windows, Android, dan Linux, berbahasa Indonesia.**<br>
Tanpa watermark. Tanpa wajib punya akun. File Anda tetap di perangkat.

[📦 Unduh](#unduh) • [⚡ Sorotan](#sorotan) • [✨ Galeri](#galeri) • [📋 Fitur](#fitur) • [🐧 Linux](#linux) • [🧵 Cara kerja](#cara-kerja) • [❓ Tanya jawab](#tanya-jawab) • [💬 Komunitas](#komunitas) • [English](README.en.md)

<a href="https://github.com/nodatanotdev/CapCraft/releases/latest"><img src="https://img.shields.io/github/v/release/nodatanotdev/CapCraft?label=rilis&color=5865F2" alt="rilis"></a> <a href="https://github.com/nodatanotdev/CapCraft/releases"><img src="https://img.shields.io/github/downloads/nodatanotdev/CapCraft/total?label=unduhan&color=2EA44F" alt="unduhan"></a> <a href="https://github.com/nodatanotdev/CapCraft/stargazers"><img src="https://img.shields.io/github/stars/nodatanotdev/CapCraft?label=stars&style=flat&color=E3B341&logo=github&logoColor=white" alt="stars"></a> <a href="https://www.rust-lang.org"><img src="https://img.shields.io/badge/rust-2024_edition-F46623?&logo=rust&logoColor=white" alt="rust"></a> <a href="https://github.com/emilk/egui"><img src="https://img.shields.io/badge/ui-egui_%2F_wgpu-E83E8C?" alt="egui dan wgpu"></a> <a href="https://github.com/nodatanotdev/CapCraft/releases/latest"><img src="https://img.shields.io/badge/platform-Windows_%7C_Android_%7C_Linux-0969DA?" alt="Windows, Android, dan Linux"></a> <a href="LICENSE"><img src="https://img.shields.io/github/license/nodatanotdev/CapCraft?label=lisensi&color=D73A49" alt="lisensi"></a> <a href="https://github.com/nodatanotdev/CapCraft/forks"><img src="https://img.shields.io/github/forks/nodatanotdev/CapCraft?label=forks&style=flat&color=8250DF&logo=github&logoColor=white" alt="forks"></a> <a href="https://github.com/nodatanotdev/CapCraft/issues"><img src="https://img.shields.io/github/issues/nodatanotdev/CapCraft?label=issues&color=BF8700" alt="issues"></a> <a href="https://github.com/nodatanotdev/CapCraft/actions/workflows/rilis.yml"><img src="https://img.shields.io/github/actions/workflow/status/nodatanotdev/CapCraft/rilis.yml?branch=main&label=build" alt="build"></a>

Dikembangkan dan dirawat oleh [nodatanotdev](https://github.com/nodatanotdev).

</div>

## ⚡ Sorotan

<img src="docs/gambar/demo-filter.gif" width="100%" alt="Mengganti filter di CapCraft saat video sedang diputar">

Ganti filter sambil videonya jalan. Pratinjau dan hasil ekspor digambar oleh mesin yang sama, jadi yang Anda lihat adalah yang Anda dapat.

- 🔒 **File Anda tetap di perangkat.** Subtitle otomatis, hapus latar, dan bingkai otomatis diproses di komputer atau HP Anda sendiri.
- 🚫 **Tidak ada watermark, tidak wajib masuk.** Semua fitur edit bisa dipakai tanpa akun.
- 🤖 **AI pilihan Anda sendiri.** Agent AI bisa memakai Claude, OpenAI, Gemini, OpenRouter, atau server lokal. Anda menentukan data apa yang boleh dikirim.
- 🦀 **Satu basis kode Rust** untuk Windows, Android, dan Linux.

## ✨ Galeri

| Beranda (Windows) | Lab AI (Android) |
|:---:|:---:|
| <img src="docs/gambar/beranda-windows.png" width="100%" alt="Beranda CapCraft di Windows"> | <img src="docs/gambar/lab-ai-android.png" width="100%" alt="Lab AI di CapCraft Android"> |

## 📦 Unduh

| Platform | File | Kebutuhan |
|---|---|---|
| 🪟 Windows | `CapCraft-Setup-<versi>.exe` | Windows 64-bit. Installer belum memakai sertifikat penerbit, jadi SmartScreen bisa menampilkan peringatan. |
| 🤖 Android | `CapCraft-<versi>.apk` | Android 10 ke atas, arm64. Android akan meminta izin memasang aplikasi dari luar Play Store. |
| 🐧 Linux | — | Paket `.deb` resmi sedang **direncanakan** ([rencana](docs/RENCANA-LINUX.md)); untuk sekarang bangun dari source ([panduan](docs/LINUX.md)). |

Unduh dari [halaman rilis terbaru](https://github.com/nodatanotdev/CapCraft/releases/latest), lalu:

1. Pasang, lalu buka CapCraft.
2. Tekan **Buat proyek** (di HP: **Video baru**), lalu masukkan video.
3. Potong di timeline, lalu tekan **Ekspor**. Subtitle otomatis mengunduh model suara saat pertama kali dipakai.

**Tidak bisa dibuka?** [Buat laporan](https://github.com/nodatanotdev/CapCraft/issues) dengan tipe perangkat dan versi Windows atau Android Anda.

## 📋 Fitur

<img src="docs/gambar/pustaka.png" alt="Panel efek, transisi, filter, dan gaya subtitle">

| | |
|---|---|
| ✂️ **Edit** | Timeline banyak trek, kurva kecepatan, keyframe, lacak objek, edit video lewat teks |
| 🎨 **Tampilan** | 120 efek, 118 filter, 106 transisi, 52 gaya caption, roda warna, HSL, kurva, LUT `.cube` |
| 💬 **Subtitle** | Ucapan jadi teks di perangkat Anda, impor dan simpan SRT |
| 🧍 **Gambar** | Hapus latar tanpa layar hijau, retouch wajah, bingkai otomatis |
| 🎵 **Suara** | 72 musik dan 71 efek suara yang dibuat dari kode, rekam suara, teks jadi suara |
| 🤖 **Agent AI** | Tulis ide videonya, lalu AI pilihan Anda menyusun potongan awal |
| 📤 **Ekspor** | 480p sampai 8K, MP4 atau MOV, H.264 atau HEVC |

**Yang belum ada:**

- Paket `.deb` Linux resmi di halaman rilis (masih rencana, lihat [RENCANA-LINUX.md](docs/RENCANA-LINUX.md)), serta versi macOS dan iOS.
- Tampilan dalam bahasa selain Indonesia.
- Login Google dan sinkronisasi cloud belum aktif di rilis resmi.
- Kerja tim dalam satu proyek, pustaka templat online, dan pembuatan gambar atau video dengan AI.

## Linux

CapCraft bisa dibangun dan dijalankan di Linux (Debian, Ubuntu, dan Zorin, x86_64). Paket `.deb` resmi **belum diterbitkan** — perjalanannya direncanakan di [RENCANA-LINUX.md](docs/RENCANA-LINUX.md). Sampai itu tersedia, ikuti [panduan build dari source](docs/LINUX.md).

Fitur khusus Linux:

- Drag n drop file media langsung ke timeline.
- Pengaturan shortcut yang bisa diganti, dengan default ala CapCut: **C** cut, **D** hapus, **B** mode pisau, **A** mode pilih, **I/O** awal/akhir blok.
- Satu bar atas: menu, proyek, tema, pengaturan, Ekspor, dan tombol jendela jadi satu.
- Tema gelap/terang/ikuti sistem plus 8 warna aksen.
- Blok sequence langsung seret cursor di timeline, kotak hilang setelah mouse dilepas, klik area kosong langsung deselect.
- Warna tiap klip video, audio, dan grup bisa diganti lewat **klik kanan → Ganti warna**, jadi tiap potongan gampang dibedain.

![Editor CapCraft Linux dengan timeline](docs/gambar/linux-editor.svg)

![Warna per klip di timeline CapCraft Linux](docs/gambar/linux-warna-per-klip.svg)

| Pengaturan shortcut | Tema aksen pink |
|---|---|
| ![Pengaturan shortcut CapCraft Linux](docs/gambar/linux-shortcut.svg) | ![Pengaturan tema aksen pink CapCraft Linux](docs/gambar/linux-tema-pink.svg) |

## 🧵 Cara kerja

Antarmukanya memakai [egui](https://github.com/emilk/egui). Efek, filter, dan transisi digambar GPU lewat wgpu, dengan compositor yang sama untuk pratinjau dan ekspor. FFmpeg membaca dan menulis video sebagai program terpisah, dan whisper.cpp mengubah ucapan menjadi teks.

Rincian kode, tes, dan cara membuat rilis ada di [catatan pengembangan](docs/PENGEMBANGAN.md).

## ❓ Tanya jawab

<details>
<summary><b>Benar-benar gratis?</b></summary>

<br>

Ya. Kodenya open source dengan lisensi MIT, dan hasil ekspor tidak diberi watermark.

</details>

<details>
<summary><b>Apakah video saya diunggah?</b></summary>

<br>

Tidak. Edit dan ekspor berjalan di perangkat Anda. Agent AI tidak wajib dipakai, dan hanya mengirim data yang Anda izinkan ke layanan pilihan Anda.

</details>

<details>
<summary><b>Kenapa muncul peringatan saat memasang?</b></summary>

<br>

Installer Windows belum memakai sertifikat penerbit, jadi SmartScreen bisa menampilkan peringatan. Android meminta izin karena aplikasinya dipasang dari luar Play Store. Unduh CapCraft hanya dari halaman rilis ini.

</details>

<details>
<summary><b>Apakah terkait dengan CapCut?</b></summary>

<br>

Tidak. CapCraft adalah proyek independen dan tidak terkait dengan CapCut atau ByteDance.

</details>

## 💬 Komunitas

Laporan bug, ide fitur, dan pull request diterima di [GitHub Issues](https://github.com/nodatanotdev/CapCraft/issues); mulai dari [CONTRIBUTING.md](CONTRIBUTING.md). Kunjungi juga [website download](https://nodatanotdev.github.io/CapCraft/). Bintang di GitHub membantu orang lain menemukan CapCraft.

## Lisensi

Kode CapCraft berlisensi [MIT](LICENSE), © 2026 Vexana Digital. Komponen lain memakai lisensinya masing-masing, termasuk FFmpeg (GPL); daftarnya ada di [LISENSI.md](LISENSI.md).

CapCraft dikembangkan dan dirawat oleh [nodatanotdev](https://github.com/nodatanotdev), sebagai pengembangan lanjutan dari proyek aslinya di bawah lisensi MIT (kredit lengkap di [CREDITS.md](docs/CREDITS.md)).

CapCraft adalah proyek independen dan tidak terkait dengan CapCut atau ByteDance.
