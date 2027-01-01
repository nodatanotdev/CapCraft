# CapCraft untuk Linux

Port Linux CapCraft untuk Debian/Ubuntu/Zorin x86_64. Port ini awalnya kontribusi komunitas dan kini menjadi bagian dari CapCraft.

> **Status:** paket `.deb` resmi diterbitkan di setiap rilis GitHub (pertama di v0.5.19). Unduh dari halaman rilis terbaru, atau bangun dari source (bagian di bawah). Riwayat implementasi: [RENCANA-LINUX.md](RENCANA-LINUX.md).

## Build dari source

Pasang Rust lewat [rustup](https://rustup.rs), dependensi sistem pada bagian Dependensi di bawah, dan paket pengembangan (`-dev`) yang diminta compiler bila ada (mis. `libxkbcommon-dev`, `libwayland-dev`, `libx11-dev`). Lalu:

```bash
cargo build --release
./target/release/capcraft
```

## Pasang paket .deb

Unduh `capcraft_<versi>_amd64.deb` dari halaman rilis terbaru, lalu:

```bash
sudo apt install ./capcraft_*.deb
```

Membuat `.deb` lokal sendiri: setelah `cargo build --release`, bangun mesin subtitle dengan `python alat/whisper_linux.py` (membutuhkan `cmake`, `patchelf`, dan compiler C++), lalu jalankan `python alat/linux.py` (membutuhkan `dpkg-deb` dan folder `vendor/models` dari bahan rilis, supaya model AI ikut terbungkus). Hasilnya `dist/capcraft_<versi>_amd64.deb`. Untuk uji struktur paket saja tanpa model dan whisper, tambahkan `--tanpa-model`.

Lalu buka **CapCraft** dari menu aplikasi, atau jalankan `capcraft` di terminal.

## Dependensi

Paket menarik dependensi Debian/Ubuntu ini lewat apt: `ffmpeg`, `libasound2t64 | libasound2`, `libxkbcommon0`, `libxkbcommon-x11-0`, `libwayland-client0`, `libx11-6`, `libxcb1`, `libgl1`, `libegl1`, `xdg-utils`, `espeak-ng`, `fonts-noto-core | fonts-dejavu-core`.

Opsional: `libsecret-tools` untuk GNOME Keyring, `xdg-desktop-portal` + portal GNOME untuk dialog file.

FFmpeg yang dipakai adalah FFmpeg sistem (`/usr/bin/ffmpeg` dan `/usr/bin/ffprobe`), bukan bundel Windows.

## Data

- Data proyek/setelan: `~/.local/share/capcraft`
- Cache: `~/.cache/capcraft`
- Hasil ekspor bawaan: `~/Videos`
- API key: GNOME Keyring lewat `secret-tool` bila tersedia; bila tidak, file mode 0600 di `~/.local/share/capcraft/secrets/`.

## Catatan port

- Target Linux memakai eframe X11 + Wayland, dialog file rfd lewat xdg-desktop-portal.
- Drag-and-drop file media dari file manager didukung. Di sesi Wayland, CapCraft memakai XWayland bila `DISPLAY` tersedia karena backend Wayland winit 0.30 belum mengirim event file yang dijatuhkan.
- Tombol jendela minimize/maximize/close digambar sendiri bergaya minimalis garis tipis di kanan agar konsisten di GNOME/Zorin. Di layar proyek tombol jendela menyatu dalam satu bar dengan logo, Menu, nama proyek, tema, pengaturan, dan Ekspor; bar bisa diseret dan diklik dua kali untuk maximize/restore.
- Pembaruan: aplikasi mengecek `pembaruan-linux.json` yang bertanda tangan dan mengunduh `.deb` baru otomatis. Pemasangan dilakukan dengan membuka paket itu di pemasang sistem (`xdg-open`, misalnya GNOME Software/Discover) yang meminta kata sandi pengguna — aplikasi tidak memasang diam-diam. Dari terminal tetap bisa: `sudo apt install ./capcraft_<versi>_amd64.deb`.
- Warna aksen bisa dipilih di Pengaturan (cyan, biru, ungu, pink, merah, oranye, kuning, hijau) dan tersimpan; tema gelap/terang/sistem tetap terpisah.
- Pengaturan shortcut bisa diganti di Pengaturan; default C untuk cut, D untuk hapus, S dan Delete/Backspace tetap alias. Shortcut CapCut yang aksinya ada juga masuk: Ctrl+B potong, Ctrl+Shift+B potong semua track, B mode pisau, A mode pilih, Ctrl+Shift+D hapus rapatkan, I/O awal/akhir blok, T teks, Ctrl+S simpan, Ctrl+=/- zoom timeline.
- Seleksi marquee seperti Photoshop/desktop: seret cursor di timeline membentuk kotak, klip/sequence yang kena kotak terpilih dan highlight-nya menetap setelah mouse dilepas, sedangkan kotaknya hilang; blok berikutnya mengganti pilihan. D menghapus klip terpilih, Ctrl+Shift+D atau Shift+Delete menghapus dan merapatkan, Esc membatalkan, klik biasa memilih satu klip. Rentang I/O tetap ada (I awal, O akhir, Shift+B alias akhir) untuk menghapus isi rentang waktu. Alt+seret atau seret bilah nama klip untuk memindahkan klip.
- Suara pembaca memakai `espeak-ng` dari dependensi paket.
- Model AI pemisah latar (MODNet) dan deteksi wajah (YuNet + wajah) ikut di dalam paket `.deb` di `/usr/share/capcraft/models`, sama seperti installer Windows/APK. Mesin subtitle `whisper-cli` (dibangun `alat/whisper_linux.py` dari whisper.cpp v1.9.6, semua varian CPU) ikut di `/usr/share/capcraft/whisper`. Model suara whisper diunduh aplikasi saat pertama fitur subtitle dipakai.
- Terverifikasi build + GUI + impor + ekspor video pendek di VM Ubuntu 24.04; pengujian di Zorin pengguna masih berjalan.

## Kredit dan lisensi

CapCraft © 2026 Vexana Digital (MIT), dikembangkan dan dirawat oleh [nodatanotdev](https://github.com/nodatanotdev). Lihat `LICENSE` dan `LISENSI.md`. FFmpeg adalah program terpisah dari paket sistem; lisensinya mengikuti paket FFmpeg distribusi.

## Warna per klip

Klik kanan klip video, audio, atau grup di timeline, lalu pilih **Ganti warna**. Warna tersimpan per klip di proyek, jadi tiap potongan bisa dibedain. Tidak ada pilihan warna audio/grup di Pengaturan.
