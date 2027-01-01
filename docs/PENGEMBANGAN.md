# Catatan pengembangan CapCraft

Editor video Windows, Android, dan Linux (desktop) berbahasa Indonesia, ditulis dengan Rust. Paket `.deb` Linux resmi terbit bersama rilis (lihat [LINUX.md](LINUX.md)).

- Menjalankan: `cargo run --release`, atau pasang installer hasil build di `dist/` (mis. `CapCraft-Setup-<versi>.exe`).
- HP Android 10 ke atas (arm64): pasang APK hasil build di `dist/` (mis. `CapCraft-<versi>.apk`).
- Baris perintah: `capcraft --help`.
- Tata letak: panel bahan di kiri (Media, Audio, Teks, Stiker, Efek, Transisi, Subtitle, Filter, Penyesuaian, Agent AI), pemutar di tengah, pengaturan klip di kanan, timeline di bawah. Di HP (`src/ui/ponsel.rs`): pemutar di atas, timeline dengan garis putar diam di tengah, dan deretan alat di dasar layar yang berganti menjadi alat klip saat sebuah klip dipilih.
- Rasio: proyek baru mengikuti ukuran klip pertama ("Asli") sampai rasio lain dipilih.
- Musik (72 lagu) dan efek suara (71) dibuat dari rumus di `src/musik.rs`, jadi bebas dipakai. "Cari daring" memakai Openverse; lisensi tiap hasil ditampilkan dan dicatat untuk kredit. "Hak cipta" membaca lisensi dan keterangan di dalam file, bukan mencocokkan sidik suara dengan basis data label musik.
- Berbagi: di HP langsung membuka aplikasinya dengan video itu; di Windows membuka halaman unggah layanan dan menyalin lokasi videonya. CapCraft tidak masuk ke akun media sosial siapa pun.
- Logo: `assets/logo-asli.png` dari pemilik proyek; `logo.png` dan `capcraft.ico` dibuat darinya. Emblem transparan untuk wordmark di dalam aplikasi ada di `assets/emblem.png` (tema gelap) dan `assets/emblem-terang.png` (tema terang). Jalankan `cargo run --example ikon` untuk membuat semuanya.
- Beranda (`src/ui/awal.rs`, `src/ui/home.rs`): di Windows ada menu samping, spanduk Buat proyek, kotak Agent AI, kartu alat, dan proyek (kisi atau daftar); di HP ada Video baru, Edit foto, proyek terakhir, kisi alat, dan menu bawah (Edit, Proyek, Lab AI, Cloud, Saya). Kartu alat meminta video, menyusunnya di timeline, lalu membuka panel alat itu. Semua gambar latarnya dibuat dari kode.
- Belum tersedia: kerja bersama dalam satu ruang tim, pustaka templat online, avatar AI, serta pembuatan gambar atau video dengan AI.
- Tes tiap tahap: `cargo test --test tahap1_editor` (juga `tahap2_ekspor`, `tahap3_agent`, `tahap4_pro`, `tahap5_lanjutan`, `tahap6_pustaka`, `tahap7_pembaruan`, `tahap8_akun_cloud`, `tahap9_wajah`, `tahap10_fitur`, `ui`).
  `python tests/pisah.py NAMA` menjalankan tiap tes di proses sendiri. Semua media uji dibuat sendiri saat tes berjalan.
- APK: `python android/buat.py`. `--uji` membuat versi emulator x86_64 di `target/hp/uji/`, dan `python android/uji_mesin.py` menjalankan tes mesin editor di emulator itu.
- Installer: `python installer/buat.py FOLDER_NSIS`, lalu `python installer/uji.py INSTALLER PROYEK` untuk mencoba pasang dan uninstall. Job rilis juga menguji otomatis di CI: installer dipasang diam-diam, versi terdaftar diperiksa, berkas paket (`ffmpeg`, `whisper-cli`, ketiga model AI) diperiksa terpasang dan bisa dijalankan, aplikasi dijalankan sebentar (GUI), lalu uninstall bersih (Windows); isi wajib APK (pustaka ffmpeg/whisper dan ketiga model) diperiksa ada di dalam APK (Android); paket `.deb` dipasang sungguhan dengan apt, model AI di `/usr/share/capcraft/models` dan `whisper-cli` di `/usr/share/capcraft/whisper` diperiksa terpasang dan bisa dijalankan, lalu binary terpasangnya dijalankan (Linux).
- Pustaka: 120 efek, 118 filter, 106 transisi, 52 gaya caption, dan lebih dari 200 contoh teks. Semuanya dibuat sendiri di `src/efek.wgsl`, `src/scene.rs`, `src/look.rs`, `src/ui/cards.rs`, dan `src/ui/gaya.rs`; bukan salinan aset aplikasi lain.
- Contoh di kartu efek, filter, transisi, dan animasi: pohon yang bergoyang, digambar dari kode (`src/ui/pohon.rs`) lalu diberi efek aslinya oleh compositor yang sama dengan pratinjau. Kartu berhenti bergerak saat video diputar, diekspor, atau direkam, dan bisa dimatikan di Pengaturan.
- Lisensi: `LISENSI.md`, dibuat ulang dengan `python alat/lisensi.py`.

## Akun Google dan cloud

CapCraft Windows dan CapCraft HP tidak saling terhubung. Proyeknya bertemu lewat akun Google yang sama:

- Tanpa akun, semua fitur edit tetap bisa dipakai. Tidak ada yang diunggah sebelum pengguna menekan tombol unggah atau menyalakan "Unggah otomatis setiap proyek ditutup".
- Proyek dan medianya disimpan di folder tersembunyi CapCraft di Google Drive pengguna sendiri dan memakai kuota Drive itu. CapCraft tidak bisa membaca file Drive lainnya.
- Bila proyek yang sama diubah di dua perangkat, CapCraft bertanya sebelum menimpa cloud, dan unduhannya menjadi salinan.
- Keluar hanya berlaku di perangkat itu. Untuk mencabut izin di semua perangkat, buka halaman koneksi pihak ketiga di akun Google.

Login harus diaktifkan sekali oleh pemilik CapCraft:

1. Buka https://console.cloud.google.com, buat proyek, lalu aktifkan Google Drive API.
2. Di Google Auth Platform isi nama aplikasi dan email, pilih pengguna External, tambahkan scope `drive.appdata`, lalu tekan Publish app. Selama statusnya Testing, login berakhir tiap 7 hari dan hanya untuk pengguna uji.
3. Di Clients buat dua client: "Desktop app" untuk Windows, dan "TVs and Limited Input devices" untuk HP. Simpan Client ID dan client secret keduanya. Keduanya harus di proyek Google Cloud yang sama supaya folder cloudnya sama.
4. Tulis keempat nilainya di `assets/google.txt`, lalu buat ulang APK dan installer. Untuk mencobanya tanpa membuat ulang, pilih file JSON masing-masing client di dialog Masuk.

HP memakai kode di google.com/device, karena Google tidak menerima cara login browser biasa dari aplikasi Android di luar Google Play Services.

## Pembaruan otomatis

Setiap push ke GitHub menjadi versi baru untuk semua pengguna. `.github/workflows/rilis.yml` membuat installer Windows, APK, dan paket `.deb` Linux, menandatangani installer dan APK, lalu menerbitkannya di tab Releases. CapCraft yang terpasang mengecek rilis terbaru saat dibuka dan tiap 6 jam, lalu mengunduhnya sendiri:

- Windows: tombol "Versi X siap" muncul. Bila tidak ditekan, versi baru dipasang saat CapCraft ditutup.
- HP: CapCraft menawarkan pemasangan. Pertama kali Android meminta izin; di Android 12 ke atas pembaruan berikutnya cukup ditekan "Pasang".
- Linux: versi baru diunduh otomatis, lalu paket `.deb` dibuka dengan pemasang sistem (`xdg-open`) yang meminta kata sandi pengguna. Tidak dipasang diam-diam saat aplikasi ditutup, karena perlu kata sandi.
- File yang tanda tangannya tidak cocok ditolak.

Cara memakainya:

1. Pertama kali, pasang kunci rilis sebagai GitHub Secrets (`RILIS_KUNCI`, `ANDROID_P12`, `ANDROID_SANDI`) lewat Settings → Secrets → Actions di GitHub. Bahan besar (FFmpeg, whisper, dan model) tidak disimpan di git: workflow rilis mengunduhnya dari rilis upstream dan memeriksa sidik sha256-nya terhadap `alat/bahan.json`. Untuk menyiapkan repo sendiri dari nol, `Kirim ke GitHub.cmd` melakukan semuanya (login GitHub, repo **publik**, secrets, dan unggahan bahan); `python alat/github.py --periksa` menampilkan file yang akan dikirim tanpa mengirim apa pun.
2. Sesudah itu, setiap push ke cabang `main` menjadi rilis baru (bagian atas halaman ini). Folder proyek ini harus menjadi akar repo GitHub-nya.
3. Bagikan `https://github.com/NAMA/PROYEK/releases/latest` ke pengguna. Pemasangan pertama harus dari sana, karena alamat pembaruan ditanam saat GitHub membuatnya. CapCraft lama tanpa alamat bisa diisi di Pengaturan > Pembaruan.

Nomor versinya `<mayor>.<minor>` dari `Cargo.toml` ditambah nomor urut push. Teks "yang baru" diambil dari `installer/catatan-rilis.txt`. Bila `assets/google.txt` sudah diisi, kirimlah lewat `Kirim ke GitHub.cmd`: isinya dijadikan GitHub Secret dan tidak ikut ke kode publik.

Tanpa GitHub: tulis alamat folder web `https://` di `assets/pembaruan.txt`, naikkan `version`, jalankan `android/buat.py` dan `installer/buat.py`, lalu unggah installer, APK, paket `.deb`, `pembaruan.json`, `pembaruan-android.json`, dan `pembaruan-linux.json` dari `dist/` bersama-sama.

Folder `rahasia/` berisi kunci tanda tangan: `kunci-rilis.txt` untuk daftar versi, `android.p12` dan `android-sandi.txt` untuk APK. Simpan cadangan ketiganya di tempat aman dan jangan pernah dibagikan atau diunggah: tanpa kunci itu, CapCraft yang sudah terpasang tidak bisa diperbarui lagi.

FFmpeg, whisper.cpp, model pemisah latar dan wajah, dan huruf emoji Android ada di `vendor/`. Untuk Android ketiganya disiapkan ulang dengan `alat/ffmpeg_android.py`, `alat/whisper_android.py`, dan `alat/emoji_android.py`. FFmpeg yang dipakai berlisensi GPL dan dijalankan sebagai program terpisah.
