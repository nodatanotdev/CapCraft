# Rencana Linux: paket `.deb` resmi CapCraft

Dokumen rencana yang sudah selesai diimplementasikan (tersisa verifikasi pasang manual di VM oleh pengguna). Tujuan akhirnya tercapai: setiap rilis GitHub CapCraft memuat `capcraft_<versi>_amd64.deb` di samping installer Windows dan APK Android, tanpa mengubah alur rilis yang sudah jalan.

## Kondisi sekarang

- Kode Linux sudah ada di repo: modul sistem Linux (`src/sistem/linux.rs`), target eframe X11 + Wayland, dialog file lewat xdg-desktop-portal, dan drag-and-drop file media (detail di [LINUX.md](LINUX.md)).
- Port ini sudah pernah terverifikasi build + GUI + impor + ekspor video pendek di VM Ubuntu 24.04 (catatan di LINUX.md). Pengujian di Zorin oleh pengguna masih berjalan.
- Workflow `.github/workflows/rilis.yml` mempunyai job `linux` (Fase 2/3): rilis **v0.5.19** adalah rilis pertama yang memuat `capcraft_0.5.19_amd64.deb` di samping installer Windows dan APK. Skrip packaging `alat/linux.py` dan `assets/capcraft.desktop` dibuat di Fase 1.
- Di Linux, FFmpeg adalah paket sistem (`/usr/bin/ffmpeg`), bukan bundel dari `vendor/` seperti di Windows. Model subtitle/AI mengikuti mekanisme unduh aplikasi bila fitur dipakai.
- Pembaruan di Linux saat ini manual (pasang `.deb` baru menimpa yang lama); mekanisme pembaruan otomatis upstream dimatikan di Linux.

## Target rilis

Satu file per rilis: `capcraft_<versi>_amd64.deb` untuk Debian/Ubuntu/Zorin x86_64, berisi:

- `/usr/bin/capcraft` — binary rilis (distrip), dari `cargo build --release`
- `/usr/share/applications/capcraft.desktop` — entri menu aplikasi (baru, dibuat di fase 1)
- `/usr/share/icons/hicolor/256x256/apps/capcraft.png` — dari `assets/logo.png`
- Dependensi runtime seperti tercatat di LINUX.md: `ffmpeg`, `libasound2t64 | libasound2`, `libxkbcommon0`, `libxkbcommon-x11-0`, `libwayland-client0`, `libx11-6`, `libxcb1`, `libgl1`, `libegl1`, `xdg-utils`, `fonts-noto-core | fonts-dejavu-core`

## Rencana tahapan

### Fase 1 — Skrip packaging lokal (`alat/linux.py`)

Status: selesai — skrip dan `assets/capcraft.desktop` dibuat dan diuji merakit `.deb` dengan binary dummy (isi dan control benar). CI ubuntu-24.04 (Fase 2) membuktikan build + uji asap GUI dengan binary asli; verifikasi pasang manual bersih di VM tetap menyusul oleh pengguna.

1. `cargo build --release`, lalu strip binary bila tersedia.
2. Rakit staging dir sesuai target di atas, tulis `DEBIAN/control` (Package, Version dari `Cargo.toml` + nomor rilis, Section `video`, Depends, Maintainer).
3. Bangun dengan `dpkg-deb --build` menjadi `dist/capcraft_<versi>_amd64.deb`.
4. Verifikasi manual di VM/container bersih Ubuntu 24.04 dan Debian 12: `sudo apt install ./capcraft_*.deb`, buka CapCraft dari menu aplikasi, impor media, ekspor video pendek, lalu uninstall bersih (`sudo apt remove capcraft`).
5. Sekalian jawab pertanyaan terbuka fase ini: apakah model AI (modnet/yunet/wajah) perlu ikut terbungkus di Linux seperti di installer Windows, atau cukup mekanisme unduh aplikasi seperti catatan LINUX.md sekarang.

### Fase 2 — Job Linux di `rilis.yml`

Status: selesai — job `linux` jalan di ubuntu-24.04 mengikuti pola job `windows`/`android` (checkout, cache Cargo, dependensi sistem, bahan & nomor versi yang sama, build, uji asap xvfb, packaging, artifact `linux`). Run pertama `53021290148` hijau semua job.

1. Job baru `linux` di `ubuntu-24.04`, mengikuti pola job `windows`/`android` yang ada: checkout, cache Cargo, langkah bahan & nomor versi yang sama, lalu `python alat/linux.py`.
2. Smoke test headless: binary hasil build dijalankan di bawah `xvfb-run` sebentar (atau subset `tests/ui` offscreen) untuk memastikan tidak langsung crash sebelum jendela pertama; kegagalan smoke test menggagalkan job.
3. Hasil `.deb` diunggah sebagai artifact `linux`, sejajar artifact `windows` dan `android` sekarang.
4. Tidak ada perubahan pada penandatanganan: `.deb` lokal tidak memerlukan kunci; yang ditandatangani tetap daftar pembaruan Windows/Android.

### Fase 3 — Terbitkan dan dokumentasi

Status: selesai — `terbit` menyertakan `.deb` ke aset GitHub Release (pertama di v0.5.19); tabel Unduh di README dan LINUX.md diperbarui mengikuti rilis tersebut.

1. Job `terbit` menyertakan `.deb` ke aset GitHub Release yang sama (`v<versi>`), bersama `.exe`, `.apk`, dan kedua file JSON pembaruan.
2. README: baris Linux di tabel Unduh berubah dari "direncanakan" menjadi tautan unduh; LINUX.md dibuka dengan cara pasang `.deb` dari Releases (build dari source tetap didokumentasikan sebagai alternatif).

### Fase 4 — Pembaruan otomatis Linux

Status: diimplementasikan mengikuti pola Android — `pembaruan-linux.json` bertanda tangan diterbitkan job `terbit`; aplikasi Linux memeriksa daftar itu, mengunduh `.deb` baru (sha256 diperiksa), lalu membukanya dengan pemasang sistem (`xdg-open`) yang meminta kata sandi pengguna. Pemasangan tidak diam-diam karena perlu hak admin. Manifest pertama terbit pada run rilis yang memuat perubahan ini.

### Fase 5 — Model AI ikut di `.deb`

Status: diimplementasikan setelah pengujian pengguna di Linux Mint menemukan hapus latar gagal ("Model hapus latar tidak ditemukan"). Jawaban atas pertanyaan terbuka Fase 1 butir 5: model AI **ikut terbungkus** seperti installer Windows/APK, karena tidak ada mekanisme unduh untuk model ONNX di aplikasi (hanya whisper yang diunduh saat dipakai). `.deb` kini memuat `modnet.onnx`, `yunet.onnx`, dan `wajah.onnx` di `/usr/share/capcraft/models`; `alat/linux.py` gagal keras bila model tidak ada (kecuali `--tanpa-model` untuk uji struktur), dan langkah CI "Uji pasang .deb" memeriksa ketiga file itu terpasang.

### Fase 6 — Audit isi paket semua platform

Status: diimplementasikan setelah audit menyeluruh menyusul bug Fase 5. Audit mencocokkan semua berkas eksternal yang dicari aplikasi saat jalan dengan isi paket tiap platform. Temuan: selain model AI, `.deb` juga tidak memuat mesin subtitle `whisper-cli` (subtitle otomatis selalu gagal di Linux), job Linux tidak menyuntikkan `assets/google.txt` dari secret (login Google/cloud akan selalu kosong di Linux), dan `espeak-ng` hanya opsional padahal suara pembaca membutuhkannya. Perbaikan: `alat/whisper_linux.py` membangun whisper-cli dari whisper.cpp v1.9.6 commit yang sama dengan Android (semua varian CPU termasuk sandybridge, rpath `$ORIGIN`) dan ikut terbungkus di `/usr/share/capcraft/whisper`; job Linux mendapat langkah Pengenal Google yang sama dengan Windows/Android; `espeak-ng` menjadi dependensi `.deb`; CI kini memeriksa berkas paket terpasang dan bisa dijalankan (Windows), isi wajib APK (Android), dan whisper terpasang lengkap pustakanya (Linux). Paket Windows dan Android dinyatakan lengkap sesuai kode: installer Windows memuat `ffmpeg/`, `whisper/`, `models/` yang dicari dari folder program, APK memuat ketiga model sebagai aset (diekstrak ke folder data saat start) dan pustaka `libffmpeg`/`libwhisper_cli` sebagai `.so`.

## Risiko dan catatan

- **Headless CI:** GUI egui tidak bisa dibuka langsung di runner tanpa display; smoke test memakai xvfb dan tidak mencakup interaksi manual. Verifikasi visual tetap manual di VM.
- **Sesi Wayland:** drag-and-drop file saat ini mengandalkan XWayland bila `DISPLAY` tersedia (backend Wayland winit 0.30 belum mengirim event file yang dijatuhkan) — perilaku ini didokumentasikan di LINUX.md dan tidak berubah oleh packaging.
- **Ukuran dan dependensi:** binary release + dependensi sistem bisa berbeda antar rilis distro; `Depends` ditulis konservatif mengikuti daftar LINUX.md yang sudah terverifikasi di Ubuntu 24.04.
- **Urutan pengerjaan:** fase 1 bisa dikerjakan dan diverifikasi di mesin Linux mana pun tanpa menyentuh workflow; job CI (fase 2) hanya ditambahkan setelah `.deb` lokal terbukti bisa dipasang bersih.

## Kriteria selesai

- `.deb` dari skrip lokal terpasang bersih di Ubuntu 24.04 dan Debian 12, aplikasi terbuka dari menu, impor + ekspor pendek berhasil, uninstall bersih.
- Satu run `Rilis CapCraft` hijau menghasilkan rilis berisi `.exe`, `.apk`, **dan** `.deb`. ✅ (v0.5.19)
- README dan LINUX.md menyebut `.deb` sebagai unduhan resmi yang tersedia. ✅
