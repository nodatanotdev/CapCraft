//! Membuat assets/logo.png (ubin ikon) dan assets/capcraft.ico dari logo milik pengguna
//! (assets/logo-asli.png), emblem transparan untuk wordmark di dalam aplikasi
//! (assets/emblem.png dan assets/emblem-terang.png), plus foreground ikon adaptif
//! Android (android/res/drawable-xxxhdpi/ikon_depan.png) yang latarnya dihapus (transparan).
//! Jalankan: cargo run --example ikon
use image::{Rgba, RgbaImage, imageops};

// Ukuran terukur pada assets/logo-asli.png (1024x1024): ubin ikon di
// 135..889 dan emblem terang di 235..789, keduanya mengelilingi titik tengah.
const UBIN: (u32, u32, u32, u32) = (135, 135, 754, 754);
const EMBLEM: (u32, u32, u32, u32) = (235, 235, 554, 554);
// Warna latar pada gambar asal logo, dipakai untuk menghapus latar emblem.
const LATAR: [f32; 3] = [20.0, 21.0, 25.0];

/// Sisi miring sudut bulat (alpha 0..1) untuk satu piksel; radius mengikuti
/// bahasa desain lama: 0,21 dari sisi ubin.
fn sudut(x: u32, y: u32, n: f32) -> f32 {
    let r = n * 0.21;
    let h = n / 2.0;
    let q = |v: u32| ((v as f32 + 0.5 - h).abs() - (h - r)).max(0.0);
    (r - q(x).hypot(q(y)) + 0.5).clamp(0.0, 1.0)
}

fn ubin_dibulatkan(tile: &image::RgbImage, n: u32) -> RgbaImage {
    let kecil = imageops::resize(tile, n, n, imageops::FilterType::Lanczos3);
    let mut out = RgbaImage::new(n, n);
    for (x, y, p) in kecil.enumerate_pixels() {
        let a = sudut(x, y, n as f32);
        out.put_pixel(x, y, Rgba([p[0], p[1], p[2], (a * 255.0) as u8]));
    }
    out
}

fn main() {
    let src = image::open("assets/logo-asli.png").unwrap().into_rgb8();
    let tile = imageops::crop_imm(&src, UBIN.0, UBIN.1, UBIN.2, UBIN.3).to_image();

    // Ubin ikon aplikasi: latar ubinnya sendiri dipertahankan, hanya sudut
    // luar ubin yang dibuat transparan.
    let besar = ubin_dibulatkan(&tile, 1024);
    imageops::resize(&besar, 256, 256, imageops::FilterType::Lanczos3)
        .save("assets/logo.png")
        .unwrap();

    // Ikon Windows (.ico): latar ubin dipertahankan seperti logo.png.
    let sizes = [16u32, 20, 24, 32, 40, 48, 64, 256];
    let mut images = vec![];
    for n in sizes {
        let rgba = imageops::resize(&besar, n, n, imageops::FilterType::Lanczos3).into_raw();
        let mut b = vec![];
        if n == 256 {
            RgbaImage::from_raw(n, n, rgba).unwrap().write_to(&mut std::io::Cursor::new(&mut b), image::ImageFormat::Png).unwrap();
        } else {
            // Bitmap 32-bit, baris dari bawah, disusul topeng 1-bit.
            for v in [40u32, n, n * 2] {
                b.extend(v.to_le_bytes());
            }
            b.extend(1u16.to_le_bytes());
            b.extend(32u16.to_le_bytes());
            b.extend([0u8; 24]);
            for y in (0..n).rev() {
                for x in 0..n {
                    let i = ((y * n + x) * 4) as usize;
                    b.extend([rgba[i + 2], rgba[i + 1], rgba[i], rgba[i + 3]]);
                }
            }
            b.extend(vec![0u8; (n.div_ceil(32) * 4 * n) as usize]);
        }
        images.push(b);
    }
    let mut f = vec![0, 0, 1, 0];
    f.extend((sizes.len() as u16).to_le_bytes());
    let mut at = 6 + 16 * sizes.len() as u32;
    for (n, b) in sizes.iter().zip(&images) {
        f.extend([*n as u8, *n as u8, 0, 0, 1, 0, 32, 0]);
        f.extend((b.len() as u32).to_le_bytes());
        f.extend(at.to_le_bytes());
        at += b.len() as u32;
    }
    f.extend(images.concat());
    std::fs::write("assets/capcraft.ico", f).unwrap();

    // Foreground ikon adaptif Android: emblem saja, latar dihapus sampai
    // transparan (warna latar sistem yang tampil). Emblem diperkecil ke zona
    // aman ikon adaptif: 264 dari 432 piksel, di tengah.
    let part = imageops::crop_imm(&src, EMBLEM.0, EMBLEM.1, EMBLEM.2, EMBLEM.3).to_image();
    let mut e = RgbaImage::new(part.width(), part.height());
    for (x, y, p) in part.enumerate_pixels() {
        let m = p.0.iter().copied().max().unwrap() as f32;
        let a = ((m - 38.0) / 102.0).clamp(0.0, 1.0);
        if a <= 0.0 {
            e.put_pixel(x, y, Rgba([0, 0, 0, 0]));
        } else {
            let c = [0, 1, 2].map(|i| ((p.0[i] as f32 - LATAR[i] * (1.0 - a)) / a).clamp(0.0, 255.0) as u8);
            e.put_pixel(x, y, Rgba([c[0], c[1], c[2], (a * 255.0) as u8]));
        }
    }
    // Emblem transparan untuk wordmark di dalam aplikasi (tanpa latar ubin).
    // Glyph menyisakan margin seperti di dalam ubin (376 dari 512) supaya
    // ukuran tampilannya sama dengan logo ubin sebelumnya.
    for (nama, terang) in [("assets/emblem.png", false), ("assets/emblem-terang.png", true)] {
        let mut src_e = e.clone();
        if terang {
            // Varian terang: bagian putih/abu digelapkan berdasarkan luminansi.
            for p in src_e.pixels_mut() {
                let [r, g, b, a] = p.0;
                if a > 0 && p.0[..3].iter().max().unwrap() - p.0[..3].iter().min().unwrap() < 42 {
                    let y = (2126 * r as u32 + 7152 * g as u32 + 722 * b as u32) / 10000;
                    let t = (255 - y) as f32 / 255.0;
                    p.0 = [(30.0 + 120.0 * t) as u8, (38.0 + 122.0 * t) as u8, (50.0 + 124.0 * t) as u8, a];
                }
            }
        }
        let mut kanvas_e = RgbaImage::new(512, 512);
        let glyph = imageops::resize(&src_e, 376, 376, imageops::FilterType::Lanczos3);
        imageops::overlay(&mut kanvas_e, &glyph, 68, 68);
        kanvas_e.save(nama).unwrap();
    }
    let e = imageops::resize(&e, 264, 264, imageops::FilterType::Lanczos3);
    let mut kanvas = RgbaImage::new(432, 432);
    imageops::overlay(&mut kanvas, &e, 84, 84);
    kanvas.save("android/res/drawable-xxxhdpi/ikon_depan.png").unwrap();
}
