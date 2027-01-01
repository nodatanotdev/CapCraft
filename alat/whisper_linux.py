"""Membuat whisper-cli untuk Linux dari kode sumber resminya (versi dikunci, sama dengan Android).
Pemakaian: python alat/whisper_linux.py [--paksa]
Hasil: target/whisper-linux/whisper/ berisi whisper-cli + pustaka ggml/whisper
(semua varian CPU, dipilih saat berjalan) dengan rpath $ORIGIN, siap dibungkus
alat/linux.py ke /usr/share/capcraft/whisper di dalam .deb.
Butuh cmake, compiler C++, dan patchelf (di CI dipasang oleh job linux)."""
import hashlib, io, os, shutil, subprocess, sys, tarfile, urllib.request
from pathlib import Path

root = Path(__file__).resolve().parent.parent
VERSI, COMMIT = "v1.9.6", "96ec4d9823e9d0211944172da35f9f29134af990"
TAR_SHA = "4d46e659151f31535b3947e322a58b0c604d3cbe93dfb284294e989a19d25ad7"  # sidik tarball commit di atas; gagal keras bila tidak cocok
kerja = root / "target" / "whisper-linux"
src = kerja / f"whisper.cpp-{COMMIT}"
paket = kerja / "whisper"

cmake = shutil.which("cmake")
patchelf = shutil.which("patchelf")
if not cmake or not patchelf:
    sys.exit("cmake dan patchelf diperlukan. Pasang: sudo apt install cmake patchelf")

if not src.exists():
    kerja.mkdir(parents=True, exist_ok=True)
    arsip = kerja / "src.tar.gz"
    if not arsip.exists():
        print(f"mengunduh whisper.cpp {VERSI} ...")
        arsip.write_bytes(urllib.request.urlopen(
            f"https://github.com/ggml-org/whisper.cpp/archive/{COMMIT}.tar.gz", timeout=300).read())
    sidik = hashlib.sha256(arsip.read_bytes()).hexdigest()
    if sidik != TAR_SHA:
        sys.exit(f"tarball whisper.cpp tidak cocok sidiknya: {sidik}\n"
                 f"Hapus {arsip} dan coba lagi; bila memang berubah di upstream, "
                 "perbarui TAR_SHA di skrip ini setelah meninjaunya.")
    with tarfile.open(arsip, "r:gz") as t:
        try:
            t.extractall(kerja, filter="data")
        except TypeError:  # Python lama belum punya filter= (PEP 706)
            t.extractall(kerja)

out = kerja / "build"
if "--paksa" in sys.argv or not (out / "bin" / "whisper-cli").exists():
    print("membangun whisper-cli (semua varian CPU) ...")
    subprocess.run([cmake, "-S", str(src), "-B", str(out),
                    "-DCMAKE_BUILD_TYPE=Release",
                    "-DBUILD_SHARED_LIBS=ON",
                    # Backend dimuat terpisah per varian prosesor; yang cocok
                    # dipilih saat berjalan (penting untuk CPU lama tanpa AVX2).
                    "-DGGML_BACKEND_DL=ON", "-DGGML_CPU_ALL_VARIANTS=ON",
                    "-DGGML_NATIVE=OFF", "-DGGML_OPENMP=OFF",
                    "-DWHISPER_BUILD_TESTS=OFF", "-DWHISPER_BUILD_SERVER=OFF"],
                   check=True, stdout=subprocess.DEVNULL)
    subprocess.run([cmake, "--build", str(out), "-j", str(os.cpu_count() or 4)],
                   check=True, stdout=subprocess.DEVNULL)

# Pustaka hasil build bisa di build/bin atau build/lib tergantung versi CMake.
def cari(pola):
    for d in (out / "bin", out / "lib"):
        if d.is_dir():
            hasil = sorted(d.glob(pola))
            if hasil:
                return hasil
    return []

butuh = ["whisper-cli", "libwhisper.so*", "libggml.so*", "libggml-base.so*", "libggml-cpu-*.so"]
shutil.rmtree(paket, ignore_errors=True)
paket.mkdir(parents=True)
for pola in butuh:
    for f in cari(pola):
        shutil.copy2(f, paket / f.name, follow_symlinks=False)
        print("ikut:", f.name)

wajib = ["whisper-cli", "libggml-cpu-sandybridge.so", "libggml-cpu-x64.so"]
hilang = [n for n in wajib if not (paket / n).exists()]
ada_lib = lambda aw: any(p.name.startswith(aw) for p in paket.iterdir())
for aw in ("libwhisper.so.1", "libggml.so.1", "libggml-base.so.1"):
    if not ada_lib(aw):
        hilang.append(aw + "*")
if hilang:
    sys.exit(f"hasil build whisper tidak lengkap, kurang: {hilang}")

# Semua file exe/pustaka asli dibuat bisa dipindah folder: rpath $ORIGIN.
strip = shutil.which("strip")
for f in sorted(paket.iterdir()):
    if f.is_symlink():
        continue
    if strip:
        subprocess.run([strip, str(f)], check=False)
    subprocess.run([patchelf, "--set-rpath", "$ORIGIN", str(f)], check=True)

total = sum(f.stat().st_size for f in paket.rglob("*") if f.is_file() and not f.is_symlink())
print(f"whisper-cli Linux {VERSI} siap di {paket.relative_to(root)} ({total / 1e6:.0f} MB)")
