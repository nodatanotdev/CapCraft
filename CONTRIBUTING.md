# Ikut membantu CapCraft

## Melaporkan bug

Buka [issue baru](https://github.com/nodatanotdev/CapCraft/issues/new) dan sertakan:

- versi CapCraft, serta versi Windows atau model HP dan versi Android
- langkah sampai masalahnya muncul, dan apa yang seharusnya terjadi
- tangkapan layar atau pesan errornya

Jangan lampirkan API key atau video pribadi.

## Mengubah kode

Untuk perubahan besar, buka issue dulu supaya arahnya disepakati sebelum Anda menulis kode.

Anda membutuhkan Git, Python 3.12, Rust, dan [GitHub CLI](https://cli.github.com). Untuk build Windows/Android dipakai Windows; untuk Linux lihat [docs/LINUX.md](docs/LINUX.md).

```bash
git clone https://github.com/nodatanotdev/CapCraft.git
cd capcraft
```

FFmpeg, whisper, dan model tidak disimpan di git. Nama rilisnya tercatat sebagai `tag` di `alat/bahan.json`; ganti `TAG` di bawah dengan nilai itu. Di repo ini bahan diambil dari rilis upstream (sama seperti workflow rilis), dan `alat/bahan.py` memeriksa sidik sha256-nya terhadap `alat/bahan.json`:

```bash
mkdir -p target
curl -fsSL -o target/capcraft-bahan.zip "https://github.com/thumanggors/cancut/releases/download/TAG/cancut-bahan.zip"
python alat/bahan.py buka target/capcraft-bahan.zip
cargo run --release
```

Sebelum mengirim pull request, jalankan tes yang berkaitan, misalnya:

```bash
cargo test --lib
cargo test --test tahap1_editor
```

Daftar tes lengkap ada di [catatan pengembangan](docs/PENGEMBANGAN.md). Satu pull request sebaiknya berisi satu perubahan. Kode yang Anda kirim akan berlisensi MIT, sama seperti proyek ini.
