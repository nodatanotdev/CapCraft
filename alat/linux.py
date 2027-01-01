"""Paket .deb Linux dari binary hasil `cargo build --release` (Fase 1 docs/RENCANA-LINUX.md).
python alat/linux.py [--versi X.Y.Z] [--binary PATH] [--tanpa-build] [--tanpa-model] [--whisper PATH]
Hasil: dist/capcraft_<versi>_amd64.deb. Versi default dari Cargo.toml; di CI pakai --versi $VERSI.
Model AI (modnet untuk hapus latar, yunet+wajah untuk deteksi wajah) ikut terbungkus di
/usr/share/capcraft/models seperti installer Windows/APK — tanpa itu fitur AI di Linux
gagal ("model tidak ditemukan"). Siapkan vendor/models dulu (bahan rilis), atau pakai
--tanpa-model hanya untuk uji struktur paket.
Mesin subtitle whisper-cli juga ikut di /usr/share/capcraft/whisper: bangun dulu dengan
`python alat/whisper_linux.py`, lalu --whisper target/whisper-linux/whisper (bawaan ini
bila tidak ditulis). Tanpa itu subtitle otomatis gagal ("Mesin subtitle tidak ditemukan")."""
import os, re, shutil, subprocess, sys
from pathlib import Path

root = Path(__file__).resolve().parent.parent

# Dependensi runtime; selaras docs/LINUX.md.
DEPENDS = ("ffmpeg, libasound2t64 | libasound2, libxkbcommon0, "
           "libxkbcommon-x11-0, libwayland-client0, libx11-6, libxcb1, "
           "libgl1, libegl1, xdg-utils, espeak-ng, libsecret-tools, fonts-noto-core | fonts-dejavu-core")


def versi_cargo():
    teks = (root / "Cargo.toml").read_text(encoding="utf8")
    m = re.search(r'^version = "(\d+\.\d+\.\d+)"', teks, re.M)
    if not m:
        sys.exit("versi tidak ditemukan di Cargo.toml")
    return m.group(1)


def argumen():
    """(versi, binary, bangun, model, whisper) dari argumen baris perintah dan lingkungan."""
    versi = os.environ.get("VERSI") or versi_cargo()
    biner = None
    bangun = True
    model = True
    whisper = None
    argv = sys.argv[1:]
    i = 0
    while i < len(argv):
        a = argv[i]
        if a == "--versi" and i + 1 < len(argv):
            versi, i = argv[i + 1], i + 2
        elif a == "--binary" and i + 1 < len(argv):
            biner, i = Path(argv[i + 1]), i + 2
        elif a == "--tanpa-build":
            bangun, i = False, i + 1
        elif a == "--tanpa-model":
            model, i = False, i + 1
        elif a == "--whisper" and i + 1 < len(argv):
            whisper, i = Path(argv[i + 1]), i + 2
        else:
            sys.exit(__doc__)
    if not re.fullmatch(r"\d+\.\d+\.\d+", versi):
        sys.exit(f"--versi harus bentuk X.Y.Z, dapat: {versi}")
    return versi, biner, bangun, model, whisper


def main():
    versi, biner, bangun, model, whisper = argumen()
    if not shutil.which("dpkg-deb"):
        sys.exit("dpkg-deb tidak ditemukan; skrip ini perlu Debian/Ubuntu (paket dpkg).")
    if biner is None:
        biner = root / "target" / "release" / "capcraft"
        if bangun and not biner.exists():
            print("cargo build --release ...")
            subprocess.run(["cargo", "build", "--locked", "--release"], cwd=root, check=True)
    if not biner.exists():
        sys.exit(f"binary tidak ditemukan: {biner}\n"
                 "Jalankan cargo build --release dulu, atau pakai --binary PATH.")

    tahap = root / "target" / "linux" / "debroot"
    if tahap.exists():
        shutil.rmtree(tahap)
    bin_dir = tahap / "usr" / "bin"
    bin_dir.mkdir(parents=True)
    tujuan = bin_dir / "capcraft"
    shutil.copy2(biner, tujuan)
    tujuan.chmod(0o755)
    if strip := shutil.which("strip"):
        subprocess.run([strip, str(tujuan)], check=False)  # boleh gagal, mis. binary uji

    ikon = tahap / "usr" / "share" / "icons" / "hicolor" / "256x256" / "apps"
    ikon.mkdir(parents=True)
    shutil.copy2(root / "assets" / "logo.png", ikon / "capcraft.png")

    meja = tahap / "usr" / "share" / "applications"
    meja.mkdir(parents=True)
    shutil.copy2(root / "assets" / "capcraft.desktop", meja / "capcraft.desktop")

    if model:
        # Sama seperti installer Windows/APK: model AI ikut terbungkus, dicari
        # aplikasi di /usr/share/capcraft/models (lihat tools::find). Tanpa ini
        # hapus latar & deteksi wajah gagal di Linux: "model tidak ditemukan".
        model_dir = tahap / "usr" / "share" / "capcraft" / "models"
        model_dir.mkdir(parents=True)
        for nama in ("modnet.onnx", "yunet.onnx", "wajah.onnx"):
            asal = root / "vendor" / "models" / nama
            if not asal.is_file():
                sys.exit(f"model AI tidak ditemukan: {asal}\n"
                         "Unduh bahan rilis dulu, atau pakai --tanpa-model untuk paket uji tanpa model.")
            shutil.copy2(asal, model_dir / nama)
        lisensi = root / "vendor" / "models" / "yunet-LICENSE.txt"
        if lisensi.is_file():
            shutil.copy2(lisensi, model_dir / lisensi.name)

        # Mesin subtitle: whisper-cli hasil alat/whisper_linux.py, dicari aplikasi
        # di /usr/share/capcraft/whisper (lihat tools::program). Tanpa ini subtitle
        # otomatis gagal di Linux: "Mesin subtitle tidak ditemukan".
        if whisper is None:
            whisper = root / "target" / "whisper-linux" / "whisper"
        if not (whisper / "whisper-cli").is_file():
            sys.exit(f"whisper-cli tidak ditemukan: {whisper}\n"
                     "Bangun dengan `python alat/whisper_linux.py` dulu (atau --whisper PATH), "
                     "atau pakai --tanpa-model untuk paket uji struktur.")
        nama_ada = {p.name for p in whisper.iterdir()}
        kurang = [n for n in ("whisper-cli", "libggml-cpu-sandybridge.so", "libggml-cpu-x64.so") if n not in nama_ada]
        for aw in ("libwhisper.so.1", "libggml.so.1", "libggml-base.so.1"):
            if not any(n.startswith(aw) for n in nama_ada):
                kurang.append(aw + "*")
        if kurang:
            sys.exit(f"paket whisper tidak lengkap di {whisper}, kurang: {kurang}\n"
                     "Bangun ulang dengan `python alat/whisper_linux.py --paksa`.")
        whisper_dir = tahap / "usr" / "share" / "capcraft" / "whisper"
        whisper_dir.mkdir(parents=True)
        shutil.copytree(whisper, whisper_dir, symlinks=True, dirs_exist_ok=True)

    ukuran = sum(p.stat().st_size for p in tahap.rglob("*") if p.is_file()) // 1024
    kontrol = tahap / "DEBIAN"
    kontrol.mkdir(parents=True)
    (kontrol / "control").write_text(
        f"""Package: capcraft
Version: {versi}
Section: video
Priority: optional
Architecture: amd64
Maintainer: nodatanotdev <nodatanotdev@users.noreply.github.com>
Homepage: https://github.com/nodatanotdev/CapCraft
Depends: {DEPENDS}
Installed-Size: {ukuran}
Description: CapCraft - editor video gratis dan open source
 CapCraft adalah editor video untuk Windows, Android, dan Linux
 (desktop) yang ditulis dengan Rust. Ekspor tanpa watermark dan
 tanpa wajib masuk akun; subtitle otomatis, hapus latar, dan
 bingkai otomatis diproses di perangkat Anda sendiri.
""", encoding="utf8", newline="\n")

    dist = root / "dist"
    dist.mkdir(exist_ok=True)
    keluar = dist / f"capcraft_{versi}_amd64.deb"
    keluar.unlink(missing_ok=True)
    try:
        subprocess.run(["dpkg-deb", "--build", "--root-owner-group", str(tahap), str(keluar)], check=True)
    except subprocess.CalledProcessError:  # dpkg-deb lama tanpa --root-owner-group
        subprocess.run(["dpkg-deb", "--build", str(tahap), str(keluar)], check=True)
    print(f"jadi: {keluar.relative_to(root)} ({keluar.stat().st_size} byte)")


main()
