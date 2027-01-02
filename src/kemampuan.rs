//! Kemampuan perangkat untuk ekspor.
//!
//! Status rekomendasi per kombinasi pengolah+codec+ukuran+FPS dibentuk dari
//! dua bukti: laporan API perangkat (khusus Android: `MediaCodecList`) dan
//! hasil uji sungguhan aplikasi (`export::uji_target`). Tidak ada batas yang
//! dibuat dari nama model/SoC; yang tidak diketahui dilaporkan apa adanya.

use crate::export::{Codec, Engine, SIZES};
use crate::model::FPS;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Status {
    /// Uji aplikasi pada kombinasi persis ini berhasil di perangkat ini.
    Terverifikasi,
    /// API perangkat melaporkan didukung, aplikasi belum menguji.
    DidukungApi,
    /// Data tipis atau memori sangat terbatas untuk kombinasi ini.
    Berisiko,
    /// API perangkat secara eksplisit melaporkan di luar batas.
    TidakDidukung,
    /// Uji aplikasi pada kombinasi ini gagal.
    GagalUji,
    /// Belum ada bukti apa pun.
    TidakDiketahui,
}

#[derive(Clone, Debug)]
pub struct Nilai {
    pub status: Status,
    pub pesan: Option<String>,
}

impl Nilai {
    fn baru(status: Status, pesan: Option<String>) -> Self {
        Self { status, pesan }
    }
    /// Lencana kecil untuk ditempel pada label pilihan.
    pub fn lambang(&self) -> &'static str {
        match self.status {
            Status::Terverifikasi => " ✓",
            Status::Berisiko | Status::GagalUji => " ⚠",
            Status::TidakDidukung => " ✕",
            _ => "",
        }
    }
    pub fn terhalang(&self) -> bool {
        self.status == Status::TidakDidukung
    }
}

/// Bukti uji aplikasi selalu menang atas laporan API.
fn gabung(uji: Option<bool>, api: Option<(Status, Option<String>)>) -> Nilai {
    match uji {
        Some(true) => Nilai::baru(Status::Terverifikasi, Some("Sudah diuji berhasil di perangkat ini pada ukuran/FPS ini".to_string())),
        Some(false) => Nilai::baru(Status::GagalUji, Some("Uji pada ukuran/FPS ini gagal di perangkat ini".to_string())),
        None => match api {
            Some((status, pesan)) => Nilai::baru(status, pesan),
            None => Nilai::baru(Status::TidakDiketahui, None),
        },
    }
}

/// Pengenal perangkat untuk kunci cache hasil uji (berubah bila perangkat/ganti mesin).
pub fn id_perangkat() -> String {
    #[cfg(target_os = "android")]
    {
        if let Some(p) = crate::sistem::perangkat() {
            if !p.build.is_empty() {
                return p.build;
            }
        }
    }
    "desktop".to_string()
}

fn ukuran_ram(bytes: u64) -> String {
    format!("{:.1} GB", bytes as f64 / 1e9)
}

#[cfg(target_os = "android")]
fn api(e: Engine, codec: Codec, fps: u32, w: u32, h: u32) -> Option<(Status, Option<String>)> {
    if e != Engine::MediaCodec {
        return None;
    }
    let p = crate::sistem::perangkat()?;
    let hevc = codec == Codec::Hevc;
    let encs: Vec<_> = p.encoders.iter().filter(|x| x.hevc == hevc).collect();
    if encs.is_empty() {
        return None;
    }
    let mut batas = String::new();
    for en in &encs {
        if w <= en.maks_w && h <= en.maks_h {
            let (_, maks_fps) = crate::sistem::fpsmaks(hevc, &en.nama, w, h);
            if maks_fps > 0.0 && (fps as f32) <= maks_fps {
                if p.ram > 0 && p.ram < 2_500_000_000 && (w as u64 * h as u64) >= 1920 * 1080 && fps > 30 {
                    return Some((
                        Status::Berisiko,
                        Some(format!("Memori perangkat sekitar {}; kombinasi ini berat dan aplikasi bisa dihentikan sistem di tengah ekspor. Uji singkat tetap akan dijalankan.", ukuran_ram(p.ram))),
                    ));
                }
                return Some((Status::DidukungApi, None));
            }
            if maks_fps > 0.0 {
                batas = format!("encoder perangkat ({}) melaporkan maks {:.0} fps pada ukuran ini", en.nama, maks_fps);
            } else if batas.is_empty() {
                batas = format!("ukuran ini tidak dilaporkan didukung encoder perangkat ({})", en.nama);
            }
        } else if batas.is_empty() {
            batas = format!("encoder perangkat ({}) melaporkan batas {}x{}", en.nama, en.maks_w, en.maks_h);
        }
    }
    Some((Status::TidakDidukung, Some(batas)))
}

#[cfg(not(target_os = "android"))]
fn api(_e: Engine, _codec: Codec, _fps: u32, _w: u32, _h: u32) -> Option<(Status, Option<String>)> {
    None
}

/// Status rekomendasi untuk satu kombinasi pada perangkat yang sedang menjalankan aplikasi.
pub fn nilai(e: Engine, codec: Codec, fps: u32, w: u32, h: u32) -> Nilai {
    let uji = crate::export::hasil_uji(e, codec, fps, w, h);
    gabung(uji, api(e, codec, fps, w, h))
}

/// Alternatif terbaik (tertinggi yang terverifikasi, lalu yang didukung API)
/// untuk pengolah+codec yang sama, sebagai teks siap tampil.
pub fn alternatif(e: Engine, codec: Codec, kanvas: &dyn Fn(u32) -> (u32, u32)) -> Option<String> {
    let mut didukung: Option<String> = None;
    for (short, label) in SIZES.iter().rev() {
        let (w, h) = kanvas(*short);
        for fps in FPS.iter().rev() {
            match nilai(e, codec, *fps, w, h).status {
                Status::Terverifikasi => return Some(format!("{label} · {fps} fps ✓")),
                Status::DidukungApi if didukung.is_none() => didukung = Some(format!("{label} · {fps} fps")),
                _ => {}
            }
        }
    }
    didukung
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn uji_sungguhan_menang_atas_api() {
        let n = gabung(Some(true), Some((Status::TidakDidukung, Some("batas".into()))));
        assert_eq!(n.status, Status::Terverifikasi);
        let n = gabung(Some(false), Some((Status::DidukungApi, None)));
        assert_eq!(n.status, Status::GagalUji);
    }

    #[test]
    fn api_dipakai_bila_belum_diuji() {
        assert_eq!(gabung(None, Some((Status::DidukungApi, None))).status, Status::DidukungApi);
        let n = gabung(None, Some((Status::TidakDidukung, Some("maks 30 fps".into()))));
        assert_eq!(n.status, Status::TidakDidukung);
        assert!(n.pesan.is_some());
        assert_eq!(gabung(None, None).status, Status::TidakDiketahui);
    }

    #[test]
    fn lambang_sesuai_status() {
        assert_eq!(Nilai::baru(Status::Terverifikasi, None).lambang(), " ✓");
        assert_eq!(Nilai::baru(Status::TidakDidukung, None).lambang(), " ✕");
        assert_eq!(Nilai::baru(Status::DidukungApi, None).lambang(), "");
        assert!(Nilai::baru(Status::TidakDidukung, None).terhalang());
        assert!(!Nilai::baru(Status::Berisiko, None).terhalang());
    }
}
