<div align="center">

<img src="assets/logo.png" width="96" alt="Logo CapCraft">

# CapCraft

**Editor video gratis dan open source untuk Windows, Android, dan Linux, berbahasa Indonesia. Ekspor tanpa watermark, tanpa wajib punya akun.**

[![Rilis](https://img.shields.io/github/v/release/nodatanotdev/CapCraft?label=rilis)](https://github.com/nodatanotdev/CapCraft/releases/latest)
[![Build](https://img.shields.io/github/actions/workflow/status/nodatanotdev/CapCraft/rilis.yml?branch=main&label=build)](https://github.com/nodatanotdev/CapCraft/actions/workflows/rilis.yml)
[![Lisensi MIT](https://img.shields.io/github/license/nodatanotdev/CapCraft?label=lisensi)](LICENSE)

Dikembangkan dan dirawat oleh [nodatanotdev](https://github.com/nodatanotdev).

[**Website download**](https://nodatanotdev.github.io/CapCraft/) · [**Windows**](https://github.com/nodatanotdev/CapCraft/releases/latest) · [**Android**](https://github.com/nodatanotdev/CapCraft/releases/latest) · [Linux](docs/LINUX.md) · [English](README.en.md)

<img src="docs/gambar/demo-filter.gif" width="860" alt="Mengganti filter di CapCraft saat video sedang diputar">

</div>

## Unduh

Ambil dari [halaman rilis terbaru](https://github.com/nodatanotdev/CapCraft/releases/latest):

| Platform | File | Keterangan |
|---|---|---|
| Windows | `CapCraft-Setup-<versi>.exe` | 64-bit. Installer belum memakai sertifikat penerbit, jadi SmartScreen bisa menampilkan peringatan. |
| Android | `CapCraft-<versi>.apk` | Android 10 ke atas, arm64. Android akan meminta izin memasang aplikasi dari luar Play Store. |
| Linux | — | Paket `.deb` resmi sedang **direncanakan** ([rencana](docs/RENCANA-LINUX.md)); untuk sekarang bangun dari source ([panduan](docs/LINUX.md)). |

## Kenapa CapCraft

- **File Anda tetap di perangkat.** Subtitle otomatis, hapus latar, dan bingkai otomatis diproses di komputer atau HP Anda sendiri.
- **Tidak ada watermark dan tidak wajib masuk.** Semua fitur edit bisa dipakai tanpa akun.
- **AI pilihan Anda sendiri.** Agent AI bisa memakai Claude, OpenAI, Gemini, OpenRouter, atau server lokal. Anda menentukan data apa yang boleh dikirim.
- **Kodenya terbuka.** Ditulis dengan Rust, dan satu basis kode dipakai untuk Windows, Android, dan Linux.

## Isinya

<img src="docs/gambar/pustaka.png" alt="Panel efek, transisi, filter, dan gaya subtitle">

| | |
|---|---|
| **Pustaka** | 120 efek, 118 filter, 106 transisi, 52 gaya caption |
| **Suara** | 72 musik dan 71 efek suara yang dibuat dari kode, rekam suara, teks jadi suara |
| **Subtitle** | Otomatis dari ucapan, impor dan simpan SRT, edit video lewat teks |
| **Gambar** | Hapus latar, retouch wajah, lacak objek, kurva kecepatan, keyframe |
| **Ekspor** | 480p sampai 8K, MP4 atau MOV, H.264 atau HEVC |

<table>
<tr>
<td width="74%"><img src="docs/gambar/beranda-windows.png" alt="Beranda CapCraft di Windows"></td>
<td width="26%"><img src="docs/gambar/lab-ai-android.png" alt="Lab AI di CapCraft Android"></td>
</tr>
</table>

## Mulai dalam 60 detik

1. Unduh dari [halaman rilis](https://github.com/nodatanotdev/CapCraft/releases/latest): file `.exe` untuk Windows, atau `.apk` untuk HP Android 10 ke atas (arm64).
2. Pasang, buka, lalu tekan **Buat proyek** (di HP: **Video baru**).
3. Masukkan video, potong di timeline, lalu tekan **Ekspor**.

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

## Yang belum ada

- Paket `.deb` Linux resmi di halaman rilis (masih rencana, lihat [RENCANA-LINUX.md](docs/RENCANA-LINUX.md)), serta versi macOS dan iOS.
- Tampilan dalam bahasa selain Indonesia.
- Login Google dan sinkronisasi cloud belum aktif di rilis resmi.
- Kerja tim dalam satu proyek, pustaka templat online, dan pembuatan gambar atau video dengan AI.

## Cara kerjanya

Antarmukanya memakai [egui](https://github.com/emilk/egui). Efek, filter, dan transisi digambar GPU lewat wgpu, dengan compositor yang sama untuk pratinjau dan ekspor. FFmpeg membaca dan menulis video sebagai program terpisah, dan whisper.cpp mengubah ucapan menjadi teks.

Rincian kode, tes, dan cara membuat rilis ada di [catatan pengembangan](docs/PENGEMBANGAN.md).

## Ikut membantu

Laporan bug, ide, dan pull request diterima. Mulai dari [CONTRIBUTING.md](CONTRIBUTING.md).

## Lisensi

Kode CapCraft berlisensi [MIT](LICENSE), © 2026 Vexana Digital. Komponen lain memakai lisensinya masing-masing, termasuk FFmpeg (GPL); daftarnya ada di [LISENSI.md](LISENSI.md).

CapCraft dikembangkan dan dirawat oleh [nodatanotdev](https://github.com/nodatanotdev), sebagai pengembangan lanjutan dari proyek aslinya di bawah lisensi MIT (kredit lengkap di [CREDITS.md](CREDITS.md)).

CapCraft adalah proyek independen dan tidak terkait dengan CapCut atau ByteDance.
