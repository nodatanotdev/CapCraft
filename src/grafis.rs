//! Jalur grafis Android: pemilihan backend Vulkan/OpenGL, tanda pembukaan,
//! dan pemantauan device-lost.
//!
//! Diadaptasi dari pola cancut utama: sebelum jendela dibuka, backend yang
//! dipilih dicatat di `log/grafis.json` berstatus "mulai". Bila aplikasi
//! mati sebelum grafis sempat berjalan, pembukaan berikutnya mencoba jalur
//! satunya. Setelah device jendela berhasil dibuat, tanda berubah menjadi
//! "jalan" berisi info adapter — itu juga catatan diagnostik terakhir.

use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Jalur {
    Vulkan,
    Gl,
}

impl Jalur {
    pub fn backends(self) -> eframe::wgpu::Backends {
        match self {
            Jalur::Vulkan => eframe::wgpu::Backends::VULKAN,
            Jalur::Gl => eframe::wgpu::Backends::GL,
        }
    }
    fn nama(self) -> &'static str {
        match self {
            Jalur::Vulkan => "vulkan",
            Jalur::Gl => "gl",
        }
    }
    fn dari(s: &str) -> Option<Self> {
        match s {
            "vulkan" => Some(Jalur::Vulkan),
            "gl" => Some(Jalur::Gl),
            _ => None,
        }
    }
    fn lawan(self) -> Self {
        match self {
            Jalur::Vulkan => Jalur::Gl,
            Jalur::Gl => Jalur::Vulkan,
        }
    }
}

/// Jalur yang dipilih untuk jendela; ekspor headless memakai jalur yang sama.
static JALUR: OnceLock<eframe::wgpu::Backends> = OnceLock::new();

pub fn jalur() -> Option<eframe::wgpu::Backends> {
    JALUR.get().copied()
}

pub fn catat_jalur(b: eframe::wgpu::Backends) {
    let _ = JALUR.set(b);
}

/// Pilihan paksa dari lingkungan: WGPU_BACKEND=vulkan|gl.
fn paksa() -> Option<Jalur> {
    match std::env::var("WGPU_BACKEND").ok().as_deref() {
        Some("vulkan") => Some(Jalur::Vulkan),
        Some("gl") | Some("opengl") => Some(Jalur::Gl),
        _ => None,
    }
}

/// Aturan pemilihan backend. `gagal` adalah jalur yang mati saat pembukaan
/// terakhir (dari tanda "mulai" yang tertinggal).
fn pilih(paksa: Option<Jalur>, vulkan: &[String], gagal: Option<Jalur>) -> Jalur {
    if let Some(p) = paksa {
        return p;
    }
    if vulkan.is_empty() {
        return Jalur::Gl;
    }
    if let Some(g) = gagal {
        return g.lawan();
    }
    // Driver Vulkan Intel tertentu diketahui crash begitu dimuat; OpenGL lebih aman di situ.
    if vulkan.iter().any(|n| n.contains("Intel")) {
        return Jalur::Gl;
    }
    Jalur::Vulkan
}

fn sekarang() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

fn j(v: &str) -> String {
    let mut o = String::with_capacity(v.len() + 2);
    o.push('"');
    for c in v.chars() {
        match c {
            '"' => {
                o.push('\\');
                o.push('"');
            }
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

fn berkas_tanda() -> PathBuf {
    crate::sistem::data_dir().join("log").join("grafis.json")
}

/// Ambil nilai string dari JSON sederhana kita sendiri: {"backend":"vulkan",...}
fn ambil(s: &str, kunci: &str) -> Option<String> {
    let cari = format!("\"{kunci}\":");
    let i = s.find(&cari)? + cari.len();
    let sisa = &s[i..];
    let sisa = sisa.strip_prefix('"')?;
    let akhir = sisa.find('"')?;
    Some(sisa[..akhir].to_string())
}

fn tulis_tanda(backend: Jalur, status: &str, adapter: &str) {
    let dir = crate::sistem::data_dir().join("log");
    if std::fs::create_dir_all(&dir).is_ok() {
        let isi = format!(
            "{{\"backend\":{},\"status\":{},\"waktu\":{},\"adapter\":{}}}\n",
            j(backend.nama()),
            j(status),
            sekarang(),
            j(adapter)
        );
        let _ = std::fs::write(berkas_tanda(), isi);
    }
}

/// Tentukan jalur grafis sebelum jendela Android dibuka, dan catat sebagai
/// "mulai". Panggilan pertama kali meng-enumerasi adapter Vulkan (nama-namanya
/// saja) agar pilihan mengikuti kemampuan perangkat yang sebenarnya.
pub fn mulai() -> Jalur {
    let gagal = std::fs::read_to_string(berkas_tanda()).ok().and_then(|s| {
        if ambil(&s, "status").as_deref() == Some("mulai") {
            ambil(&s, "backend").and_then(|b| Jalur::dari(&b))
        } else {
            None
        }
    });
    let mut nama_vulkan: Vec<String> = vec![];
    if paksa() != Some(Jalur::Gl) {
        let inst = eframe::wgpu::Instance::new(eframe::wgpu::InstanceDescriptor {
            backends: eframe::wgpu::Backends::VULKAN,
            ..eframe::wgpu::InstanceDescriptor::new_without_display_handle()
        });
        nama_vulkan = pollster::block_on(inst.enumerate_adapters(eframe::wgpu::Backends::VULKAN)).iter().map(|a| a.get_info().name.clone()).collect();
    }
    let jalur = pilih(paksa(), &nama_vulkan, gagal);
    tulis_tanda(jalur, "mulai", "");
    catat_jalur(jalur.backends());
    jalur
}

/// Device jendela berhasil dibuat: tanda berubah menjadi "jalan" + info adapter.
pub fn jalan(backend: eframe::wgpu::Backend, adapter: &str) {
    let jalur = match backend {
        eframe::wgpu::Backend::Vulkan => Jalur::Vulkan,
        _ => Jalur::Gl,
    };
    tulis_tanda(jalur, "jalan", adapter);
}

/// Catat satu peristiwa grafis ke log/grafis.jsonl (untuk "Salin log" dan diagnosis).
pub fn catat(pesan: &str) {
    let dir = crate::sistem::data_dir().join("log");
    if std::fs::create_dir_all(&dir).is_ok() {
        if let Ok(mut g) = std::fs::OpenOptions::new().create(true).append(true).open(dir.join("grafis.jsonl")) {
            let _ = writeln!(g, "{{\"waktu\":{},\"pesan\":{}}}", sekarang(), j(pesan));
        }
    }
}

/// Pantau device: bila hilang (driver crash/reset), tandai supaya pemakai
/// berikutnya tidak memakai device mati itu lagi.
pub fn awasi(gpu: &eframe::wgpu::Device, hilang: Arc<AtomicBool>) {
    gpu.set_device_lost_callback(move |sebab, pesan| {
        hilang.store(true, Relaxed);
        catat(&format!("GPU hilang ({sebab:?}): {pesan}"));
    });
}

/// Batas yang diminta ke GPU. Banyak perangkat lama berhenti di tekstur 4096,
/// jadi permintaan dibatasi 8192 dan selalu diperparah ke kemampuan adapter.
pub fn limits(backend: eframe::wgpu::Backend, allowed: &eframe::wgpu::Limits) -> eframe::wgpu::Limits {
    let base = if backend == eframe::wgpu::Backend::Gl {
        eframe::wgpu::Limits::downlevel_webgl2_defaults()
    } else {
        eframe::wgpu::Limits::default()
    };
    eframe::wgpu::Limits { max_texture_dimension_2d: 8192, ..base }.or_worse_values_from(allowed)
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn pilih_aturan() {
        let v = vec!["Adreno 750".to_string()];
        assert_eq!(pilih(None, &v, None), Jalur::Vulkan);
        assert_eq!(pilih(None, &[], None), Jalur::Gl);
        assert_eq!(pilih(Some(Jalur::Gl), &v, None), Jalur::Gl);
        assert_eq!(pilih(Some(Jalur::Vulkan), &[], None), Jalur::Vulkan);
        assert_eq!(pilih(None, &v, Some(Jalur::Vulkan)), Jalur::Gl);
        assert_eq!(pilih(None, &v, Some(Jalur::Gl)), Jalur::Vulkan);
        assert_eq!(pilih(None, &["Intel Iris".to_string()], None), Jalur::Gl);
    }

    #[test]
    fn ambil_bidang_tanda() {
        let s = "{\"backend\":\"vulkan\",\"status\":\"mulai\",\"waktu\":12,\"adapter\":\"Adreno\"}";
        assert_eq!(ambil(s, "backend").as_deref(), Some("vulkan"));
        assert_eq!(ambil(s, "status").as_deref(), Some("mulai"));
        assert_eq!(ambil(s, "tidakada"), None);
    }
}
