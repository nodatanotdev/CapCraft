//! Tema beranda beranimasi: latar statis WebP berlapis (`assets/tema/`)
//! ditambah elemen hidup yang digambar langsung di setiap frame mengikuti
//! rumus gerak yang sama dengan pratinjau GIF yang disetujui pengguna
//! (generator `preview-tema-v2/buat_tema_v2.py`, dibake oleh
//! `buat_asset_tema.py`). Ruang desain selalu 1280x720 dan dipetakan ke
//! bingkai tujuan dengan cara cover yang sama seperti `fill_cover`, jadi
//! komposisi tidak pernah bergeser.
use super::App;
use eframe::egui::{self, Color32, Context, Painter, Pos2, Rect, Stroke, TextureHandle, pos2, vec2};
use std::cell::RefCell;
use std::f32::consts::TAU;

const DW: f32 = 1280.0;
const DH: f32 = 720.0;

thread_local! {
    static PAKSA: RefCell<Option<&'static str>> = const { RefCell::new(None) };
}

/// Paksa tema tertentu (hanya dipakai uji potret screenshot di CI).
/// Nama yang dikenal: pagi, siang, senja, malam, kembang (tahun baru),
/// ramadan, merdeka (HUT RI), hujan.
pub fn paksa_tema(tema: Option<&str>) {
    let t = match tema {
        Some("pagi") => Some("pagi"),
        Some("siang") => Some("siang"),
        Some("senja") => Some("senja"),
        Some("malam") => Some("malam"),
        Some("kembang") => Some("kembang"),
        Some("ramadan") => Some("ramadan"),
        Some("merdeka") => Some("merdeka"),
        Some("hujan") => Some("hujan"),
        _ => None,
    };
    PAKSA.with(|p| *p.borrow_mut() = t);
}

pub(crate) fn dipaksa() -> Option<&'static str> {
    PAKSA.with(|p| *p.borrow())
}

fn bytes(nama: &str) -> &'static [u8] {
    match nama {
        "hujan_far" => include_bytes!("../../assets/tema/hujan_far.webp"),
        "hujan_fg" => include_bytes!("../../assets/tema/hujan_fg.webp"),
        "hujan_mid" => include_bytes!("../../assets/tema/hujan_mid.webp"),
        "hujan_sky" => include_bytes!("../../assets/tema/hujan_sky.webp"),
        "hutri_back" => include_bytes!("../../assets/tema/hutri_back.webp"),
        "hutri_far" => include_bytes!("../../assets/tema/hutri_far.webp"),
        "hutri_front" => include_bytes!("../../assets/tema/hutri_front.webp"),
        "hutri_mid" => include_bytes!("../../assets/tema/hutri_mid.webp"),
        "hutri_midfar" => include_bytes!("../../assets/tema/hutri_midfar.webp"),
        "hutri_sky" => include_bytes!("../../assets/tema/hutri_sky.webp"),
        "malam_far" => include_bytes!("../../assets/tema/malam_far.webp"),
        "malam_fg" => include_bytes!("../../assets/tema/malam_fg.webp"),
        "malam_mid" => include_bytes!("../../assets/tema/malam_mid.webp"),
        "malam_sky" => include_bytes!("../../assets/tema/malam_sky.webp"),
        "pagi_far" => include_bytes!("../../assets/tema/pagi_far.webp"),
        "pagi_mid" => include_bytes!("../../assets/tema/pagi_mid.webp"),
        "pagi_midfar" => include_bytes!("../../assets/tema/pagi_midfar.webp"),
        "pagi_near" => include_bytes!("../../assets/tema/pagi_near.webp"),
        "pagi_sky" => include_bytes!("../../assets/tema/pagi_sky.webp"),
        "ramadan_mosque" => include_bytes!("../../assets/tema/ramadan_mosque.webp"),
        "ramadan_sky" => include_bytes!("../../assets/tema/ramadan_sky.webp"),
        "senja_sea" => include_bytes!("../../assets/tema/senja_sea.webp"),
        "senja_sky" => include_bytes!("../../assets/tema/senja_sky.webp"),
        "siang_far" => include_bytes!("../../assets/tema/siang_far.webp"),
        "siang_h1" => include_bytes!("../../assets/tema/siang_h1.webp"),
        "siang_h2" => include_bytes!("../../assets/tema/siang_h2.webp"),
        "siang_h3" => include_bytes!("../../assets/tema/siang_h3.webp"),
        "siang_sky" => include_bytes!("../../assets/tema/siang_sky.webp"),
        "sprite_cloud_hujan81" => include_bytes!("../../assets/tema/sprite_cloud_hujan81.webp"),
        "sprite_cloud_hujan82" => include_bytes!("../../assets/tema/sprite_cloud_hujan82.webp"),
        "sprite_cloud_hujan83" => include_bytes!("../../assets/tema/sprite_cloud_hujan83.webp"),
        "sprite_cloud_hujan84" => include_bytes!("../../assets/tema/sprite_cloud_hujan84.webp"),
        "sprite_cloud_hutri61" => include_bytes!("../../assets/tema/sprite_cloud_hutri61.webp"),
        "sprite_cloud_hutri62" => include_bytes!("../../assets/tema/sprite_cloud_hutri62.webp"),
        "sprite_cloud_pagi3" => include_bytes!("../../assets/tema/sprite_cloud_pagi3.webp"),
        "sprite_cloud_pagi4" => include_bytes!("../../assets/tema/sprite_cloud_pagi4.webp"),
        "sprite_cloud_pagi5" => include_bytes!("../../assets/tema/sprite_cloud_pagi5.webp"),
        "sprite_cloud_senja41" => include_bytes!("../../assets/tema/sprite_cloud_senja41.webp"),
        "sprite_cloud_senja42" => include_bytes!("../../assets/tema/sprite_cloud_senja42.webp"),
        "sprite_cloud_senja43" => include_bytes!("../../assets/tema/sprite_cloud_senja43.webp"),
        "sprite_cloud_senja44" => include_bytes!("../../assets/tema/sprite_cloud_senja44.webp"),
        "sprite_cloud_siang21" => include_bytes!("../../assets/tema/sprite_cloud_siang21.webp"),
        "sprite_cloud_siang22" => include_bytes!("../../assets/tema/sprite_cloud_siang22.webp"),
        "sprite_cloud_siang23" => include_bytes!("../../assets/tema/sprite_cloud_siang23.webp"),
        "sprite_cloud_siang24" => include_bytes!("../../assets/tema/sprite_cloud_siang24.webp"),
        "sprite_glow" => include_bytes!("../../assets/tema/sprite_glow.webp"),
        "sprite_kabut" => include_bytes!("../../assets/tema/sprite_kabut.webp"),
        "sprite_lentera122" => include_bytes!("../../assets/tema/sprite_lentera122.webp"),
        "sprite_lentera232" => include_bytes!("../../assets/tema/sprite_lentera232.webp"),
        "sprite_lentera40" => include_bytes!("../../assets/tema/sprite_lentera40.webp"),
        "sprite_lentera76" => include_bytes!("../../assets/tema/sprite_lentera76.webp"),
        "sprite_lentera96" => include_bytes!("../../assets/tema/sprite_lentera96.webp"),
        "tahunbaru_city" => include_bytes!("../../assets/tema/tahunbaru_city.webp"),
        "tahunbaru_sky" => include_bytes!("../../assets/tema/tahunbaru_sky.webp"),
        _ => b"",
    }
}

fn muat(ctx: &Context, nama: &str, data: &[u8]) -> TextureHandle {
    eprintln!("DIAG muat {nama} {}B", data.len());
    let ci = image::load_from_memory(data)
        .ok()
        .map(|i| {
            let i = i.to_rgba8();
            egui::ColorImage::from_rgba_unmultiplied([i.width() as usize, i.height() as usize], i.as_raw())
        })
        .unwrap_or_else(|| egui::ColorImage::new([1, 1], vec![Color32::TRANSPARENT]));
    ctx.load_texture(nama, ci, egui::TextureOptions::LINEAR)
}

/// Pembangkit angka acak kecil deterministik (SplitMix64) untuk elemen
/// kecil seperti bintang dan kilap air; urutannya tidak harus sama dengan
/// NumPy pada generator, yang penting sebarannya sama.
struct Rng(u64);
impl Rng {
    fn baru(seed: u64) -> Self {
        Rng(seed.wrapping_mul(0x9E3779B97F4A7C15) ^ 0xA0761D6478BD642F)
    }
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }
    fn u(&mut self) -> f32 {
        (self.next() >> 40) as f32 / 16777216.0
    }
    fn r(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.u()
    }
    fn i(&mut self, a: u64, b: u64) -> u64 {
        if b <= a {
            a
        } else {
            a + self.next() % (b - a)
        }
    }
    fn g(&mut self) -> f32 {
        let u1 = self.u().max(1e-6);
        let u2 = self.u();
        (-2.0 * u1.ln()).sqrt() * (TAU * u2).cos()
    }
}

fn rgb3(v: u32) -> (u8, u8, u8) {
    (((v >> 16) & 255) as u8, ((v >> 8) & 255) as u8, (v & 255) as u8)
}
fn ga(v: u32, a: f32) -> Color32 {
    let (r, g, b) = rgb3(v);
    Color32::from_rgba_unmultiplied(r, g, b, a.clamp(0.0, 255.0) as u8)
}
fn lerp3(a: (u8, u8, u8), b: (u8, u8, u8), t: f32) -> (u8, u8, u8) {
    (
        (a.0 as f32 + (b.0 as f32 - a.0 as f32) * t) as u8,
        (a.1 as f32 + (b.1 as f32 - a.1 as f32) * t) as u8,
        (a.2 as f32 + (b.2 as f32 - a.2 as f32) * t) as u8,
    )
}
/// Sama seperti `shade()` pada generator Python.
fn shade3(v: u32, f: f32) -> (u8, u8, u8) {
    let (r, g, b) = rgb3(v);
    let ch = |c: u8| -> u8 {
        let c = c as f32;
        if f <= 1.0 {
            (c * f) as u8
        } else {
            let k = (f - 1.0).min(1.0);
            (c + (255.0 - c) * k) as u8
        }
    };
    (ch(r), ch(g), ch(b))
}

fn uv() -> Rect {
    Rect::from_min_size(pos2(0.0, 0.0), vec2(1.0, 1.0))
}
fn quad(p0: (f32, f32), c: (f32, f32), p1: (f32, f32), n: usize) -> Vec<(f32, f32)> {
    (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            let u = 1.0 - t;
            (u * u * p0.0 + 2.0 * u * t * c.0 + t * t * p1.0, u * u * p0.1 + 2.0 * u * t * c.1 + t * t * p1.1)
        })
        .collect()
}
fn osc(base: f32, amp: f32, cyc: f32, t: f32, T: f32, ph: f32) -> f32 {
    base + amp * (TAU * cyc * t / T + ph).sin()
}

/// Spesifikasi patch kabut pagi disalin apa adanya dari keluaran
/// `buat_asset_tema.bake_pagi` (urutan RNG NumPy yang sama dengan GIF):
/// (lebar, tinggi, dasar-x, y, amplitudo, siklus, fase) sebagai pecahan
/// ruang desain; x & amplitudo terhadap lebar, y & tinggi terhadap tinggi.
const FOG21: [(f32, f32, f32, f32, f32, f32, f32); 6] = [
    (0.3006, 0.0237, 0.7518, 0.5071, 0.0216, 1.0, 6.162),
    (0.2362, 0.0158, 1.0499, 0.5541, 0.0174, 1.0, 4.223),
    (0.3387, 0.0174, 0.9246, 0.5559, 0.0176, 1.0, 1.161),
    (0.3317, 0.0194, 0.4297, 0.5525, 0.0198, 1.0, 0.002),
    (0.2068, 0.0216, 0.8135, 0.5485, 0.0197, 1.0, 1.200),
    (0.3012, 0.0170, 0.7685, 0.5398, 0.0209, 1.0, 2.413),
];
const FOG22: [(f32, f32, f32, f32, f32, f32, f32); 6] = [
    (0.2259, 0.0172, 0.0063, 0.6588, 0.0254, 1.0, 6.206),
    (0.3133, 0.0274, -0.0383, 0.6500, 0.0273, 1.0, 0.315),
    (0.2459, 0.0193, 0.1598, 0.6717, 0.0249, 1.0, 0.648),
    (0.2264, 0.0286, 0.3675, 0.6169, 0.0204, 1.0, 3.218),
    (0.2802, 0.0206, 0.9180, 0.6472, 0.0296, 1.0, 3.551),
    (0.2663, 0.0206, 0.0317, 0.6634, 0.0304, 1.0, 4.555),
];
const FOG23: [(f32, f32, f32, f32, f32, f32, f32); 5] = [
    (0.2849, 0.0243, 0.0544, 0.7102, 0.0338, 1.0, 5.362),
    (0.1963, 0.0175, 0.7599, 0.7424, 0.0302, 1.0, 2.194),
    (0.1715, 0.0213, 0.2617, 0.7350, 0.0321, 1.0, 4.295),
    (0.2725, 0.0259, -0.0781, 0.7589, 0.0321, 1.0, 5.349),
    (0.3290, 0.0142, 0.8940, 0.7228, 0.0334, 1.0, 4.803),
];
/// Pohon siang disalin apa adanya dari keluaran `buat_asset_tema.bake_siang`:
/// (x, alas, tinggi) dalam piksel ruang desain 1280x720.
const POHON_H1: [(f32, f32, f32); 9] = [
    (867.8, 570.6, 68.3),
    (436.8, 619.1, 87.5),
    (75.5, 495.4, 73.2),
    (1150.8, 562.3, 70.0),
    (1055.2, 648.6, 73.5),
    (473.2, 599.7, 72.5),
    (973.4, 603.6, 83.4),
    (1095.2, 548.0, 74.7),
    (951.5, 614.1, 68.0),
];
const POHON_H3: [(f32, f32, f32); 5] = [
    (102.4, 825.5, 157.1),
    (307.2, 728.3, 134.0),
    (998.4, 725.6, 154.1),
    (1152.0, 701.5, 152.1),
    (704.0, 756.9, 119.1),
];

struct Kanvas<'a> {
    app: &'a mut App,
    ctx: &'a Context,
    p: Painter,
    o: Pos2,
    k: f32,
    t: f32,
}

impl Kanvas<'_> {
    fn xy(&self, x: f32, y: f32) -> Pos2 {
        pos2(self.o.x + x * self.k, self.o.y + y * self.k)
    }
    fn tex(&mut self, nama: &'static str) -> TextureHandle {
        self.app.tema_tex(self.ctx, nama)
    }
    /// Lapisan latar penuh 1280x720.
    fn lapisan(&mut self, nama: &'static str) {
        let tex = self.tex(nama);
        let r = Rect::from_min_size(self.o, vec2(DW * self.k, DH * self.k));
        self.p.image(tex.id(), r, uv(), Color32::WHITE);
    }
    /// Cahaya lembut elips (sprite glow putih diberi warna).
    fn glow(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, hex: u32, a: f32) {
        let tex = self.tex("sprite_glow");
        let r = Rect::from_center_size(self.xy(cx, cy), vec2(2.0 * rx * self.k, 2.0 * ry * self.k));
        self.p.image(tex.id(), r, uv(), ga(hex, a));
    }
    /// Bercak kabut lembut (sprite kabut putih dengan warna & alpha).
    fn kabut(&mut self, cx: f32, cy: f32, sx: f32, sy: f32, a: f32, col: (u8, u8, u8)) {
        let tex = self.tex("sprite_kabut");
        let r = Rect::from_center_size(self.xy(cx, cy), vec2(2.0 * sx * self.k, 2.0 * sy * self.k));
        let tint = Color32::from_rgba_unmultiplied(col.0, col.1, col.2, a.clamp(0.0, 255.0) as u8);
        self.p.image(tex.id(), r, uv(), tint);
    }
    /// Pita kabut selebar layar yang hanyut perlahan (mist_drift).
    fn mist(&mut self, yc: f32, thick: f32, a: f32, col: (u8, u8, u8), t: f32, T: f32, phase: f32) {
        let off = DW * 0.045 * (TAU * t / T + phase).sin();
        self.kabut(DW * 0.5 + off, yc, DW * 0.58, thick * 1.8, a, col);
    }
    /// Sprite awan; (ax, ay) titik jangkar sprite (pusat awan pada gambar
    /// generator), w lebar sprite dalam piksel ruang desain.
    fn awan(&mut self, nama: &'static str, ax: f32, ay: f32, cx: f32, cy: f32, w: f32) {
        let tex = self.tex(nama);
        let [tw, th] = tex.resolution();
        let wd = w * self.k;
        let ht = wd * th as f32 / (tw as f32).max(1.0);
        let tl = self.xy(cx, cy) - vec2(ax * wd, ay * ht);
        self.p.image(tex.id(), Rect::from_min_size(tl, vec2(wd, ht)), uv(), Color32::WHITE);
    }
    fn matahari(&mut self, cx: f32, cy: f32, r: f32, core: u32, glowhex: u32, t: f32, T: f32, amp: f32) {
        let f = 1.0 + amp * (TAU * t / T).sin();
        self.glow(cx, cy, r * 3.4 * f, r * 3.4 * f, glowhex, (80.0 * (1.0 + (f - 1.0) * 2.0)).max(0.0));
        self.glow(cx, cy, r * 1.9 * f, r * 1.9 * f, glowhex, (130.0 * (1.0 + (f - 1.0) * 2.0)).max(0.0));
        self.p.circle_filled(self.xy(cx, cy), r * self.k, ga(core, 255.0));
    }
    fn elips(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, c: Color32) {
        let pts: Vec<Pos2> = (0..14)
            .map(|i| {
                let a = TAU * i as f32 / 14.0;
                self.xy(cx + rx * a.cos(), cy + ry * a.sin())
            })
            .collect();
        self.p.add(egui::Shape::convex_polygon(pts, c, Stroke::NONE));
    }
    fn segitiga(&mut self, a: (f32, f32), b: (f32, f32), c: (f32, f32), col: Color32) {
        self.p.add(egui::Shape::convex_polygon(vec![self.xy(a.0, a.1), self.xy(b.0, b.1), self.xy(c.0, c.1)], col, Stroke::NONE));
    }

    /// Kawanan burung melintasi langit (flock pada generator).
    #[allow(clippy::too_many_arguments)]
    fn kawanan(&mut self, y_frac: f32, s_frac: f32, n: usize, hex: u32, a: f32, t: f32, T: f32, off: f32, seed: u64, dir: f32, flap_lo: u64, flap_hi: u64) {
        let mut rng = Rng::baru(seed);
        let col = ga(hex, a);
        let p = (off + dir * t / T).rem_euclid(1.0);
        let bx = (-0.08 + 1.16 * p) * DW;
        let mid = (n as f32 - 1.0) / 2.0;
        let busur = |cx: f32, cy: f32, rx: f32, ry: f32, a0: f32, a1: f32| -> Vec<(f32, f32)> {
            (0..=10)
                .map(|i| {
                    let ang = a0 + (a1 - a0) * i as f32 / 10.0;
                    (cx + rx * ang.cos(), cy + ry * ang.sin())
                })
                .collect()
        };
        for i in 0..n {
            let fi = i as f32;
            let dx = ((fi - mid) * DW * 0.020 + rng.r(-DW * 0.006, DW * 0.006)) * dir;
            let dy = (fi - mid).abs() * DH * 0.010 + rng.r(-DH * 0.004, DH * 0.004) + (TAU * 2.0 * t / T + fi * 1.3).sin() * DH * 0.004;
            let s = s_frac * DW * rng.r(0.8, 1.2);
            let x = bx + dx;
            let y = y_frac * DH + dy;
            let cyc = rng.i(flap_lo, flap_hi) as f32;
            let ph = rng.r(0.0, 6.283);
            let flap = 0.5 + 0.5 * (TAU * cyc * t / T + ph).sin();
            let hgt = s * (0.18 + 0.5 * flap);
            let wd = (s * 0.15).max(3.0) * self.k;
            let cy = y + (s * 0.45 - hgt) * 0.5;
            let ry = (hgt + s * 0.45) * 0.5;
            for (cx, a0, a1) in [(x - s * 0.5, std::f32::consts::PI, 6.248f32), (x + s * 0.5, 3.176f32, TAU)] {
                let pts: Vec<Pos2> = busur(cx, cy, s * 0.5, ry, a0, a1).iter().map(|q| self.xy(q.0, q.1)).collect();
                self.p.add(egui::Shape::line(pts, Stroke::new(wd, col)));
            }
        }
    }

    /// Bintang berkelip (twinkle_stars pada generator).
    fn kelip(&mut self, seed: u64, count: usize, maxy: f32, t: f32, T: f32) {
        let mut rng = Rng::baru(seed);
        for _ in 0..count {
            let x = rng.r(0.0, DW);
            let y = rng.u().powf(1.3) * DH * maxy;
            let big = rng.u() < 0.10;
            let r = if big { rng.r(3.5, 6.0) } else { rng.r(1.2, 2.8) };
            let cyc = rng.i(2, 6) as f32;
            let ph = rng.r(0.0, 6.283);
            let f = 0.30 + 0.70 * (0.5 + 0.5 * (TAU * cyc * t / T + ph).sin()).powf(1.5);
            let pick = rng.u();
            let base = if pick < 0.6 { 0xFFFFFF } else if pick < 0.85 { 0xBEDCFF } else { 0xFFE8BE };
            self.p.circle_filled(self.xy(x, y), r * self.k, ga(base, 235.0 * f));
            if big {
                let l = r * 3.0 * (0.4 + 0.6 * f);
                let c = ga(base, 150.0 * f);
                let w = 2.0 * self.k;
                self.p.line_segment([self.xy(x - l, y), self.xy(x + l, y)], Stroke::new(w, c));
                self.p.line_segment([self.xy(x, y - l), self.xy(x, y + l)], Stroke::new(w, c));
            }
        }
    }

    /// Bintang jatuh melintas berkala (shooting_star pada generator).
    fn jatuh(&mut self, t: f32, T: f32) {
        let period = T / 2.0;
        let local = t.rem_euclid(period);
        let dur = period * 0.42;
        if local >= dur {
            return;
        }
        let k = local / dur;
        let spos = |kk: f32| -> (f32, f32) {
            (
                DW * 0.70 + (DW * 0.28 - DW * 0.70) * kk,
                DH * 0.09 + (DH * 0.36 - DH * 0.09) * kk + (kk.max(0.0) * std::f32::consts::PI).sin() * DH * 0.02,
            )
        };
        for s in 0..14 {
            let kk = k - s as f32 * 0.022;
            if kk < 0.0 {
                break;
            }
            let (px, py) = spos(kk);
            let a = (1.0 - s as f32 / 14.0) * (1.0 - k * 0.4) * 230.0;
            let r = 3.2 * (1.0 - s as f32 / 18.0) + 1.0;
            self.p.circle_filled(self.xy(px, py), r * self.k, ga(0xFFFFFF, a));
        }
        let (hx, hy) = spos(k);
        self.p.circle_filled(self.xy(hx, hy), 5.0 * self.k, Color32::WHITE);
    }

    /// Rintik hujan (rain pada generator).
    fn rintik(&mut self, t: f32, T: f32) {
        let mut rng = Rng::baru(89);
        let span = DH + 240.0;
        for i in 0..620 {
            let x = rng.r(-100.0, DW + 100.0);
            let y0 = rng.r(0.0, span);
            let ln = rng.r(90.0, 200.0);
            let a = rng.r(35.0, 130.0) as u8;
            let w = rng.r(1.5, 3.5) * self.k;
            let m = 1.0 + (i % 2) as f32;
            let y = -120.0 + (y0 + t / T * span * m).rem_euclid(span);
            self.p.line_segment(
                [self.xy(x, y), self.xy(x - ln * 0.22, y + ln)],
                Stroke::new(w, Color32::from_rgba_unmultiplied(215, 234, 245, a)),
            );
        }
        for _ in 0..50 {
            let x = rng.r(0.0, DW);
            let y0 = rng.r(0.0, span);
            let ln = rng.r(220.0, 320.0);
            let y = -120.0 + (y0 + t / T * span).rem_euclid(span);
            self.p.line_segment(
                [self.xy(x, y), self.xy(x - ln * 0.22, y + ln)],
                Stroke::new(4.0 * self.k, Color32::from_rgba_unmultiplied(225, 240, 250, 80)),
            );
        }
    }

    /// Riak-riak membesar di permukaan basah (ripples pada generator).
    fn riak(&mut self, t: f32, T: f32) {
        let mut rng = Rng::baru(93);
        for _ in 0..26 {
            let x = rng.r(DW * 0.03, DW * 0.97);
            let y = rng.r(DH * 0.90, DH * 0.985);
            let off = rng.u();
            let mr = DW * rng.r(0.012, 0.028);
            let ph = (t / T + off).rem_euclid(1.0);
            let rx = mr * (0.25 + 0.75 * ph);
            let ry = rx * 0.34;
            let a = (1.0 - ph) * 150.0;
            let wd = (DH * 0.0035 * (1.0 - ph) + 1.0).max(2.0) * self.k;
            let pts: Vec<Pos2> = (0..=20)
                .map(|i| {
                    let ang = TAU * i as f32 / 20.0;
                    self.xy(x + rx * ang.cos(), y + ry * ang.sin())
                })
                .collect();
            self.p.add(egui::Shape::line(pts, Stroke::new(wd, ga(0xCDE4EE, a))));
        }
    }

    /// Kilap air berkelip (water_sparkles anim=True pada generator).
    fn kilap(&mut self, y_top: f32, y_bot: f32, seed: u64, colors: &[u32], count: usize, centerx: Option<f32>, t: f32, T: f32) {
        let mut rng = Rng::baru(seed);
        for i in 0..count {
            let y = y_top + rng.u().powf(1.5) * (y_bot - y_top);
            let depth = (y - y_top) / (y_bot - y_top).max(1.0);
            let near = centerx.is_some() && rng.u() < 0.62;
            let mut x = if near {
                centerx.unwrap() + rng.g() * DW * 0.045 * (0.4 + depth)
            } else {
                rng.r(0.0, DW)
            };
            let ln = rng.r(14.0, 58.0) * (1.0 + depth * 2.0);
            let mut a = 180.0 * (1.0 - depth * 0.5) * rng.r(0.4, 1.0);
            let ph = (i as f32 * 1.37) % TAU;
            let tw = 0.22 + 0.78 * (0.5 + 0.5 * (TAU * (2.0 + (i % 3) as f32) * t / T + ph).sin());
            a *= tw;
            x += (TAU * t / T + ph).sin() * DW * 0.0016;
            let c = colors[rng.i(0, colors.len() as u64) as usize];
            let w = rng.r(2.0, 4.5) * self.k;
            self.p.line_segment([self.xy(x, y), self.xy(x + ln, y)], Stroke::new(w, ga(c, a)));
        }
    }

    /// Kembang api naik lalu meledak dan meredup (firework_dyn).
    #[allow(clippy::too_many_arguments)]
    fn kembang(&mut self, bx: f32, by: f32, r: f32, pal: &[u32], seed: u64, base_y: f32, t: f32, _T: f32, phase: f32, ring: bool, droop: f32) {
        let cyc = 2.0f32;
        let l = ((t + phase).rem_euclid(cyc)) / cyc;
        let mut rng = Rng::baru(seed * 131 + 7);
        if l < 0.16 {
            let k = l / 0.16;
            let e = 1.0 - (1.0 - k) * (1.0 - k);
            let yy = base_y - (base_y - by) * e;
            for j in 0..9 {
                let fj = j as f32;
                let fy = yy + DH * 0.012 * fj * (1.0 - k * 0.4);
                let fx = bx + (fj * 2.3 + seed as f32).sin() * DW * 0.0012;
                let a = 200.0 * (1.0 - fj / 9.0) * (0.4 + 0.6 * k);
                let rr = (3.4 * (1.0 - fj / 12.0)).max(1.6);
                self.p.circle_filled(self.xy(fx, fy), rr * self.k, ga(pal[j % pal.len()], a));
            }
            self.p.circle_filled(self.xy(bx, yy), 4.0 * self.k, ga(0xFFF6DC, 255.0));
            return;
        }
        let k = (l - 0.16) / 0.62;
        if k >= 1.0 {
            return;
        }
        self.glow(bx, by, r * 1.1, r * 1.1, pal[0], 55.0 * (1.0 - k));
        let spos = |kk: f32, ang: f32, frac: f32| -> (f32, f32) {
            let dist = if kk > 0.0 { r * frac * (1.0 - (1.0 - kk) * (1.0 - kk)) } else { 0.0 };
            (bx + ang.cos() * dist, by + ang.sin() * dist + dist * dist / r.max(1.0) * droop * kk)
        };
        let n = if ring { 84 } else { 96 };
        let a = 242.0 * (1.0 - k).powf(0.45);
        for i in 0..n {
            let (ang, frac) = if ring {
                (TAU * i as f32 / n as f32 + rng.r(-0.03, 0.03), rng.r(0.85, 1.0))
            } else {
                (rng.r(0.0, TAU), rng.r(0.30, 1.0))
            };
            let col = if ring { pal[i % pal.len()] } else { pal[rng.i(0, pal.len() as u64) as usize] };
            let p1 = spos((k - 0.35).max(0.0), ang, frac);
            let p2 = spos(k, ang, frac);
            let seg = lerp3((255, 244, 214), rgb3(col), 0.15 + 0.45 * k);
            let w = (4.2 * (1.0 - k * 0.4)).max(2.0) * self.k;
            self.p.line_segment([self.xy(p1.0, p1.1), self.xy(p2.0, p2.1)], Stroke::new(w, Color32::from_rgba_unmultiplied(seg.0, seg.1, seg.2, a.clamp(0.0, 255.0) as u8)));
            if i % 2 == 0 {
                let er = rng.r(2.0, 3.8);
                self.p.circle_filled(self.xy(p2.0, p2.1), er * self.k, ga(col, a));
            }
        }
        let fr = r * 0.14 * (k * 2.5 + 0.15).min(1.0) * (1.0 - k * 0.55);
        self.p.circle_filled(self.xy(bx, by), fr * self.k, ga(pal[0], 70.0 * (1.0 - k)));
        self.p.circle_filled(self.xy(bx, by), r * 0.03 * self.k, ga(0xFFF6DC, 240.0 * (1.0 - k * 3.0).max(0.0)));
    }

    /// Pohon bulat bergoyang pelan (round_tree pada generator).
    fn pohon(&mut self, x: f32, base: f32, h: f32, trunk: u32, canopy: u32, seed: u64, sway: f32) {
        let mut rng = Rng::baru(seed);
        let tc = ga(trunk, 255.0);
        self.p.add(egui::Shape::convex_polygon(
            vec![
                self.xy(x - h * 0.028, base),
                self.xy(x + h * 0.028, base),
                self.xy(x + h * 0.013, base - h * 0.45),
                self.xy(x - h * 0.013, base - h * 0.45),
            ],
            tc,
            Stroke::NONE,
        ));
        let bw = (h * 0.02).max(3.0) * self.k;
        self.p.line_segment([self.xy(x, base - h * 0.42), self.xy(x - h * 0.20, base - h * 0.62)], Stroke::new(bw, tc));
        self.p.line_segment([self.xy(x, base - h * 0.42), self.xy(x + h * 0.18, base - h * 0.64)], Stroke::new(bw, tc));
        let cx = x + sway;
        let cy = base - h * 0.66;
        for _ in 0..16 {
            let ang = rng.r(0.0, TAU);
            let rr = rng.r(0.0, 0.62);
            let px = cx + ang.cos() * h * 0.34 * rr;
            let py = cy + ang.sin() * h * 0.27 * rr;
            let pr = h * rng.r(0.16, 0.27);
            let f = rng.r(0.82, 1.12);
            let (cr, cg, cb) = shade3(canopy, f);
            self.elips(px, py, pr, pr * 0.8, Color32::from_rgb(cr, cg, cb));
        }
        for _ in 0..5 {
            let px = cx - h * rng.r(0.05, 0.22);
            let py = cy - h * rng.r(0.10, 0.24);
            let pr = h * rng.r(0.08, 0.14);
            self.p.circle_filled(self.xy(px, py), pr * self.k, Color32::from_rgba_unmultiplied(255, 255, 255, 16));
        }
    }

    /// Palem bergoyang (palm pada generator): batang melengkung dengan
    /// pita daun yang menipis dan serat-serat kecil di tepinya.
    fn palma(&mut self, x: f32, base: f32, h: f32, lean: f32, hex: u32, sway: f32) {
        let col = ga(hex, 255.0);
        let top = (x + lean + sway, base - h - sway.abs() * 0.15);
        let ctrl = (x + lean * 0.25 + sway * 0.4, base - h * 0.52);
        let pts = quad((x, base), ctrl, top, 28);
        let n = pts.len() as f32;
        for i in 0..pts.len() - 1 {
            let wdt = ((1.0 - i as f32 / n) * h * 0.048 + 6.0) * self.k;
            self.p.line_segment([self.xy(pts[i].0, pts[i].1), self.xy(pts[i + 1].0, pts[i + 1].1)], Stroke::new(wdt, col));
        }
        const DIRS: [(f32, f32, f32); 13] = [
            (-1.05, 0.30, 1.0),
            (-0.92, -0.18, 1.05),
            (-0.55, -0.62, 0.95),
            (-0.12, -0.82, 0.90),
            (0.38, -0.72, 0.95),
            (0.82, -0.38, 1.05),
            (1.08, 0.05, 1.0),
            (1.00, 0.44, 0.85),
            (-1.08, 0.66, 0.80),
            (-0.78, -0.42, 1.02),
            (0.62, -0.60, 1.0),
            (-0.30, -0.78, 0.92),
            (0.12, -0.86, 0.90),
        ];
        for (dx, dy, lf) in DIRS {
            let l = h * 0.47 * lf;
            let end = (top.0 + dx * l, top.1 + dy * l + l * 0.30);
            let c2 = (top.0 + dx * l * 0.45, top.1 + dy * l * 0.55 - l * 0.10);
            let fp = quad(top, c2, end, 22);
            let m = (fp.len() - 1) as f32;
            for j in 0..fp.len() - 1 {
                let t = j as f32 / m;
                let wd = (h * 0.030 * (std::f32::consts::PI * (t * 1.15).min(1.0)).sin().powf(0.75) * (1.0 - t * 0.35) + 2.0) * self.k;
                self.p.line_segment([self.xy(fp[j].0, fp[j].1), self.xy(fp[j + 1].0, fp[j + 1].1)], Stroke::new(wd, col));
            }
            let mut j = 3usize;
            while j + 3 < fp.len() {
                let ln = h * 0.050 * (1.0 - j as f32 / fp.len() as f32) + 6.0;
                let (px, py) = fp[j];
                self.p.line_segment(
                    [self.xy(px, py), self.xy(px + ln * 0.5 * dx.signum(), py + ln)],
                    Stroke::new(3.0 * self.k, col),
                );
                j += 3;
            }
        }
        for (ox, oy) in [(-0.03f32, 0.01f32), (0.035, 0.02), (0.0, 0.055)] {
            self.p.circle_filled(self.xy(top.0 + ox * h, top.1 + oy * h), h * 0.028 * self.k, col);
        }
    }

    /// Lentera gantung berayun (sprite badan lentera + tali + glow).
    fn lentera(&mut self, nama: &'static str, x: f32, top_y: f32, length: f32, s: f32, swing: f32, flick: f32) {
        let cx = x + swing;
        let body_top = top_y + length + swing.abs() * 0.12;
        let rw = (s * 0.028).max(3.0) * self.k;
        self.p.line_segment([self.xy(x, top_y), self.xy(cx, body_top - s * 0.10)], Stroke::new(rw, ga(0x966828, 255.0)));
        let ga0 = if s > 170.0 { 85.0 } else { 55.0 };
        self.glow(cx, body_top + s * 1.30 * 0.5, s * 1.5, s * 1.15, 0xFFAA3C, ga0 * flick);
        let tex = self.tex(nama);
        let [tw, th] = tex.resolution();
        let wd = 1.3 * s * self.k;
        let ht = wd * th as f32 / (tw as f32).max(1.0);
        let ay = 0.30 * s / (1.95 * s).ceil();
        let tl = self.xy(cx, body_top) - vec2(0.5 * wd, ay * ht);
        let v = (255.0 * flick.clamp(0.0, 1.0)) as u8;
        self.p.image(tex.id(), Rect::from_min_size(tl, vec2(wd, ht)), uv(), Color32::from_rgba_unmultiplied(v, v, v, 255));
    }

    /// Bendera berkibar per segmen (flag_wave pada generator); tiang dan
    /// ujungnya sudah terbake di lapisan hutri_mid.
    fn bendera(&mut self, x: f32, base: f32, h: f32, fw: f32, fh: f32, phase: f32) {
        let y0 = base - h + h * 0.035;
        const N: usize = 44;
        let mut xs = [0.0f32; N + 1];
        let mut yt = [0.0f32; N + 1];
        let mut ym = [0.0f32; N + 1];
        let mut yb = [0.0f32; N + 1];
        for i in 0..=N {
            let t = i as f32 / N as f32;
            let off = (t * std::f32::consts::PI * 1.6 - 0.6 - phase).sin() * fh * 0.16 * t
                + (t * std::f32::consts::PI * 3.0 - phase * 1.7).sin() * fh * 0.03 * t;
            xs[i] = x + t * fw;
            yt[i] = y0 + off;
            ym[i] = y0 + off + fh * 0.52;
            yb[i] = y0 + off + fh;
        }
        for i in 0..N {
            let tm = (i as f32 + 0.5) / N as f32;
            let s = (tm * std::f32::consts::PI * 1.6 - 0.6 + 0.9 - phase).sin();
            let f = 0.80 + 0.32 * (0.5 + 0.5 * s);
            let fw_= 0.84 + 0.20 * (0.5 + 0.5 * s);
            let red = Color32::from_rgba_unmultiplied(
                (206.0 * f).min(255.0) as u8,
                (34.0 * f).min(255.0) as u8,
                (42.0 * f).min(255.0) as u8,
                255,
            );
            let whi = Color32::from_rgba_unmultiplied(
                (250.0 * fw_).min(255.0) as u8,
                (249.0 * fw_).min(255.0) as u8,
                (246.0 * fw_).min(255.0) as u8,
                255,
            );
            self.segitiga((xs[i], yt[i]), (xs[i + 1], yt[i + 1]), (xs[i + 1], ym[i + 1]), red);
            self.segitiga((xs[i], yt[i]), (xs[i + 1], ym[i + 1]), (xs[i], ym[i]), red);
            self.segitiga((xs[i], ym[i]), (xs[i + 1], ym[i + 1]), (xs[i + 1], yb[i + 1]), whi);
            self.segitiga((xs[i], ym[i]), (xs[i + 1], yb[i + 1]), (xs[i], yb[i]), whi);
        }
    }

    /// Rangkaian umbul-umbul kecil (bunting pada generator).
    fn bunting(&mut self, p1: (f32, f32), p2: (f32, f32), sag: f32, size: f32, n: usize, sway: f32) {
        let ctrl = ((p1.0 + p2.0) * 0.5, (p1.1 + p2.1) * 0.5 + sag + sway * 0.25);
        let pts = quad(p1, ctrl, p2, 48);
        let line_pts: Vec<Pos2> = pts.iter().map(|q| self.xy(q.0, q.1)).collect();
        self.p.add(egui::Shape::line(line_pts, Stroke::new(5.0 * self.k, ga(0x14100E, 230.0))));
        for i in 1..=n {
            let t = i as f32 / (n as f32 + 1.0);
            let idx = (t * 48.0) as usize;
            let p = pts[idx];
            let pn = pts[(idx + 1).min(48)];
            let (dx, dy) = (pn.0 - p.0, pn.1 - p.1);
            let ln = dx.hypot(dy).max(1.0);
            let (ux, uy) = (dx / ln, dy / ln);
            let half = size * 0.62;
            let a = (p.0 - ux * half, p.1 - uy * half);
            let b = (p.0 + ux * half, p.1 + uy * half);
            let apex = (p.0 - uy * size * 0.25 + sway, p.1 + size);
            let col = if i % 2 == 0 { ga(0xCE222A, 255.0) } else { ga(0xFAF9F6, 255.0) };
            self.p.add(egui::Shape::convex_polygon(
                vec![self.xy(a.0, a.1), self.xy(b.0, b.1), self.xy(apex.0, apex.1)],
                col,
                Stroke::new(self.k, ga(0x000000, 60.0)),
            ));
        }
    }

    fn kabut_lembah(&mut self, patches: &[(f32, f32, f32, f32, f32, f32, f32)], col: (u8, u8, u8), a: f32, t: f32, T: f32) {
        for &(sx, sy, base, y, amp, cyc, ph) in patches {
            let cx = osc(base * DW, amp * DW, cyc, t, T, ph);
            self.kabut(cx, y * DH, sx * DW, sy * DH, a, col);
        }
    }

    fn pagi(&mut self) {
        let (t, T) = (self.t, 6.0f32);
        let pt = TAU * t / T;
        self.lapisan("pagi_sky");
        let (sx, sy) = (DW * 0.60, DH * 0.40);
        self.glow(sx, sy, DW * 0.34, DH * 0.34, 0xFFB36B, 95.0);
        self.glow(sx, sy, DW * 0.18, DH * 0.18, 0xFFCF8A, 120.0);
        for (idx, angd) in [195.0f32, 222.0, 248.0, 274.0, 300.0, 326.0, 350.0].into_iter().enumerate() {
            let a = (angd + 1.5 * (pt + idx as f32 * 0.9).sin()).to_radians();
            let l = DW * 0.46;
            let aa = 13.0 + 11.0 * (0.5 + 0.5 * (2.0 * pt + idx as f32 * 1.7).sin());
            let p1 = (sx + (a - 0.030).cos() * l, sy + (a - 0.030).sin() * l);
            let p2 = (sx + (a + 0.030).cos() * l, sy + (a + 0.030).sin() * l);
            self.segitiga((sx, sy), p1, p2, Color32::from_rgba_unmultiplied(255, 216, 150, aa.clamp(0.0, 255.0) as u8));
        }
        self.matahari(sx, sy, DW * 0.040, 0xFFF3C4, 0xFFB36B, t, T, 0.04);
        for (nama, ax, ay, wpx, bx, by, amp, ph) in [
            ("sprite_cloud_pagi3", 0.4860f32, 0.6368f32, 428.0f32, 0.22f32, 0.16f32, 0.020f32, 0.0f32),
            ("sprite_cloud_pagi4", 0.5157, 0.6223, 351.0, 0.78, 0.11, 0.016, 2.0),
            ("sprite_cloud_pagi5", 0.5050, 0.6242, 299.0, 0.48, 0.24, 0.024, 4.0),
        ] {
            let cx = osc(DW * bx, DW * amp, 1.0, t, T, ph);
            let br = 1.0 + 0.03 * (TAU * t / T + ph).sin();
            self.awan(nama, ax, ay, cx, DH * by, wpx * br);
        }
        self.lapisan("pagi_far");
        self.kabut_lembah(&FOG21, (255, 238, 210), 95.0, t, T);
        self.lapisan("pagi_midfar");
        self.kabut_lembah(&FOG22, (255, 240, 216), 105.0, t, T);
        self.lapisan("pagi_mid");
        self.kabut_lembah(&FOG23, (255, 242, 220), 85.0, t, T);
        self.lapisan("pagi_near");
        let mut rng = Rng::baru(2300);
        for _ in 0..90 {
            let x = rng.r(0.0, DW);
            let y = rng.r(DH * 0.85, DH * 0.985);
            let cyc = rng.i(3, 7) as f32;
            let ph = rng.r(0.0, 6.283);
            let f = 0.25 + 0.75 * (0.5 + 0.5 * (TAU * cyc * t / T + ph).sin());
            let r = rng.r(DW * 0.0012, DW * 0.0026);
            self.p.circle_filled(self.xy(x, y), r * self.k, ga(0xFFF2CD, 205.0 * f));
        }
        self.kawanan(0.15, 0.011, 7, 0x2C4258, 205.0, t, T, 0.08, 5, 1.0, 8, 12);
        self.kawanan(0.09, 0.0065, 5, 0x41597A, 150.0, t, T, 0.16, 17, 1.0, 8, 12);
    }

    fn siang(&mut self) {
        let (t, T) = (self.t, 6.0f32);
        let pt = TAU * t / T;
        self.lapisan("siang_sky");
        let (cx, cy) = (DW * 0.15, DH * 0.15);
        for (idx, angd) in [18.0f32, 38.0, 58.0, 82.0, 108.0, 135.0].into_iter().enumerate() {
            let a = (angd + 1.2 * (pt + idx as f32 * 0.7).sin()).to_radians();
            let l = DW * 0.38;
            let aa = 20.0 + 13.0 * (0.5 + 0.5 * (2.0 * pt + idx as f32 * 1.9).sin());
            let p1 = (cx + (a - 0.045).cos() * l, cy + (a - 0.045).sin() * l);
            let p2 = (cx + (a + 0.045).cos() * l, cy + (a + 0.045).sin() * l);
            self.segitiga((cx, cy), p1, p2, Color32::from_rgba_unmultiplied(255, 244, 180, aa.clamp(0.0, 255.0) as u8));
        }
        self.matahari(cx, cy, DW * 0.045, 0xFFF3B0, 0xFFE98A, t, T, 0.04);
        for (nama, ax, ay, wpx, bx, by, amp, ph, seed) in [
            ("sprite_cloud_siang21", 0.5090f32, 0.6371f32, 558.0f32, 0.44f32, 0.19f32, 0.022f32, 0.0f32, 21u64),
            ("sprite_cloud_siang22", 0.4947, 0.5956, 657.0, 0.66, 0.11, 0.018, 1.7, 22),
            ("sprite_cloud_siang23", 0.4914, 0.5926, 464.0, 0.88, 0.27, 0.026, 3.4, 23),
            ("sprite_cloud_siang24", 0.5000, 0.6056, 366.0, 0.48, 0.30, 0.020, 5.0, 24),
        ] {
            let ccx = osc(DW * bx, DW * amp, 1.0, t, T, ph);
            let ccy = DH * by + DH * 0.004 * (TAU * t / T + ph * 2.0).sin();
            let br = 1.0 + 0.025 * (TAU * (1.0 + (seed % 2) as f32) * t / T + ph).sin();
            self.awan(nama, ax, ay, ccx, ccy, wpx * br);
        }
        self.lapisan("siang_far");
        self.lapisan("siang_h1");
        for (i, &(x, base, h)) in POHON_H1.iter().enumerate() {
            let fi = i as f32;
            let sway = DH * 0.005 * (2.0 * pt + fi * 1.7).sin() + DH * 0.002 * (3.0 * pt + fi * 0.9).sin();
            self.pohon(x, base, h, 0x5A4230, 0x2F6D35, 100 + i as u64, sway);
        }
        self.lapisan("siang_h2");
        self.lapisan("siang_h3");
        for (i, &(x, base, h)) in POHON_H3.iter().enumerate() {
            let fi = i as f32;
            let sway = DH * 0.006 * (2.0 * pt + fi * 2.3).sin() + DH * 0.002 * (3.0 * pt + fi * 1.4).sin();
            self.pohon(x, base, h, 0x4A3423, 0x256B2C, 200 + i as u64, sway);
        }
        self.kawanan(0.20, 0.010, 4, 0x2B4A66, 170.0, t, T, 0.08, 9, 1.0, 6, 10);
    }

    fn senja(&mut self) {
        let (t, T) = (self.t, 3.0f32);
        let pt = TAU * t / T;
        let horizon = DH * 0.695;
        let shore = DH * 0.885;
        self.lapisan("senja_sky");
        for (nama, ax, ay, wpx, bx, by, amp, ph) in [
            ("sprite_cloud_senja41", 0.5008f32, 0.5892f32, 633.0f32, 0.24f32, 0.16f32, 0.012f32, 0.0f32),
            ("sprite_cloud_senja42", 0.4993, 0.6130, 725.0, 0.72, 0.27, 0.010, 1.9),
            ("sprite_cloud_senja43", 0.4874, 0.6445, 517.0, 0.42, 0.40, 0.014, 3.6),
            ("sprite_cloud_senja44", 0.4991, 0.6212, 545.0, 0.85, 0.48, 0.011, 5.2),
        ] {
            let cx = DW * bx + DW * amp * (pt + ph).sin();
            self.awan(nama, ax, ay, cx, DH * by, wpx);
        }
        self.matahari(DW * 0.485, horizon, DW * 0.048, 0xFFD27A, 0xFF9A4D, t, T, 0.035);
        self.lapisan("senja_sea");
        self.kilap(horizon + 6.0, shore, 45, &[0xFFD27A, 0xFFFFFF, 0xFFB37C, 0xFF9EC4], 700, Some(DW * 0.485), t, T);
        for (fx, fb, fh, lean, hex, sway) in [
            (0.075f32, 0.97f32, 0.52f32, -0.055f32, 0x0D0618u32, DH * 0.007 * pt.sin() + DH * 0.002 * (3.0 * pt + 1.0).sin()),
            (0.155, 0.95, 0.44, 0.045, 0x0D0618, DH * 0.006 * (pt + 1.3).sin() + DH * 0.002 * (3.0 * pt + 2.1).sin()),
            (0.705, 0.92, 0.30, 0.030, 0x180A2A, DH * 0.005 * (pt + 2.6).sin() + DH * 0.0015 * (3.0 * pt + 0.4).sin()),
            (0.880, 0.97, 0.50, 0.065, 0x0D0618, DH * 0.007 * (pt + 3.9).sin() + DH * 0.002 * (3.0 * pt + 3.3).sin()),
            (0.958, 0.94, 0.40, -0.040, 0x0D0618, DH * 0.006 * (pt + 5.1).sin() + DH * 0.002 * (3.0 * pt + 4.4).sin()),
        ] {
            self.palma(DW * fx, DH * fb, DH * fh, DW * lean, hex, sway);
        }
        self.kawanan(0.34, 0.010, 5, 0x2A1050, 200.0, t, T, 0.55, 12, -1.0, 14, 21);
    }

    fn malam(&mut self) {
        let (t, T) = (self.t, 4.0f32);
        self.lapisan("malam_sky");
        self.kelip(37, 140, 0.62, t, T);
        self.jatuh(t, T);
        self.lapisan("malam_far");
        self.lapisan("malam_mid");
        self.mist(DH * 0.69, DH * 0.018, 65.0, (169, 196, 228), t, T, 0.8);
        self.lapisan("malam_fg");
    }

    fn tahun_baru(&mut self) {
        let (t, T) = (self.t, 4.0f32);
        let horizon = DH * 0.775;
        self.lapisan("tahunbaru_sky");
        self.kelip(44, 90, 0.50, t, T);
        self.kembang(DW * 0.225, DH * 0.29, DW * 0.165, &[0xFFB84D, 0xFF5A4D, 0xFFE28A, 0xFF8A3D], 42, horizon, t, T, 0.0, false, 0.16);
        self.kembang(DW * 0.455, DH * 0.20, DW * 0.125, &[0x7CE7FF, 0xFFFFFF, 0x4D9FFF], 43, horizon, t, T, 1.05, true, 0.07);
        self.kembang(DW * 0.665, DH * 0.325, DW * 0.175, &[0xFF7AC0, 0xFFB84D, 0xC07AFF, 0xFFFFFF], 44, horizon, t, T, 0.35, false, 0.10);
        self.kembang(DW * 0.845, DH * 0.18, DW * 0.105, &[0xB48AFF, 0x7CE7FF, 0xFFFFFF], 45, horizon, t, T, 1.4, true, 0.07);
        self.kembang(DW * 0.365, DH * 0.47, DW * 0.075, &[0x8AFFB0, 0xFFB84D, 0xFFF2B0], 46, horizon, t, T, 1.75, false, 0.22);
        self.kembang(DW * 0.780, DH * 0.47, DW * 0.080, &[0xFF6A5E, 0xFFB84D, 0xFFFFFF], 47, horizon, t, T, 0.7, true, 0.07);
        self.lapisan("tahunbaru_city");
        self.kilap(horizon + 8.0, DH - 10.0, 50, &[0xFFB84D, 0x9FE8FF, 0xFF9EC4, 0xFFFFFF, 0xFFD98A], 850, None, t, T);
    }

    fn ramadan(&mut self) {
        let (t, T) = (self.t, 3.0f32);
        let pt = TAU * t / T;
        self.lapisan("ramadan_sky");
        self.kelip(57, 110, 0.58, t, T);
        self.palma(DW * 0.045, DH * 0.98, DH * 0.30, DW * 0.025, 0x04101E, DH * 0.004 * (pt + 2.0).sin() + DH * 0.001 * (3.0 * pt).sin());
        self.lapisan("ramadan_mosque");
        // Jendela masjid berkedip halus mengikuti flick pada generator.
        let flick = 0.93 + 0.07 * (2.0 * pt + 0.5).sin();
        self.glow(DW * 0.30, 641.2 - DH * 0.34 * 0.30, DW * 0.40 * 0.44, DH * 0.34 * 0.30, 0xFFBE5A, 55.0 * (flick - 0.86));
        let ground = 641.2f32;
        self.lentera("sprite_lentera122", DW * 0.795, -12.0, DH * 0.16, 122.0, DH * 0.016 * pt.sin(), 0.90 + 0.10 * (3.0 * pt).sin());
        self.lentera("sprite_lentera232", DW * 0.888, -12.0, DH * 0.24, 232.0, DH * 0.024 * (pt + 1.4).sin(), 0.90 + 0.10 * (3.0 * pt + 2.0).sin());
        self.lentera("sprite_lentera96", DW * 0.968, -12.0, DH * 0.11, 96.0, DH * 0.011 * (pt + 2.8).sin(), 0.90 + 0.10 * (3.0 * pt + 4.0).sin());
        self.lentera("sprite_lentera76", DW * 0.722, -12.0, DH * 0.09, 76.0, DH * 0.009 * (pt + 0.7).sin(), 0.90 + 0.10 * (3.0 * pt + 1.0).sin());
        self.lentera("sprite_lentera40", DW * 0.30 - DW * 0.25, ground - DH * 0.40, DH * 0.016, 40.0, DH * 0.002 * (pt + 2.2).sin(), 0.92 + 0.08 * (3.0 * pt + 3.0).sin());
        self.lentera("sprite_lentera40", DW * 0.30 + DW * 0.25, ground - DH * 0.40, DH * 0.016, 40.0, DH * 0.002 * (pt + 4.1).sin(), 0.92 + 0.08 * (3.0 * pt + 5.0).sin());
    }

    fn hut_ri(&mut self) {
        let (t, T) = (self.t, 3.0f32);
        let pt = TAU * t / T;
        self.lapisan("hutri_sky");
        for (nama, ax, ay, wpx, bx, by, amp, ph) in [
            ("sprite_cloud_hutri61", 0.4991f32, 0.5919f32, 545.0f32, 0.25f32, 0.16f32, 0.018f32, 0.0f32),
            ("sprite_cloud_hutri62", 0.5030, 0.5962, 497.0, 0.76, 0.22, 0.014, 2.4),
        ] {
            let cx = DW * bx + DW * amp * (pt + ph).sin();
            self.awan(nama, ax, ay, cx, DH * by, wpx);
        }
        self.lapisan("hutri_far");
        self.mist(DH * 0.545, DH * 0.020, 95.0, (255, 255, 255), t, T, 0.4);
        self.lapisan("hutri_midfar");
        self.mist(DH * 0.645, DH * 0.022, 95.0, (255, 255, 255), t, T, 2.2);
        self.matahari(DW * 0.60, DH * 0.645, DW * 0.044, 0xFFF0B3, 0xFFB36B, t, T, 0.04);
        self.kilap(DH * 0.71, DH * 0.762, 65, &[0xFFF0B3, 0xFFFFFF, 0xFFD9A3], 260, Some(DW * 0.60), t, T);
        self.lapisan("hutri_back");
        self.lapisan("hutri_mid");
        let fbase = 666.0f32;
        self.bendera(DW * 0.155, fbase, DH * 0.52, DW * 0.285, DH * 0.165, 3.0 * pt);
        self.bunting((DW * 0.155 + 14.0, fbase - DH * 0.50), (DW * 0.50, DH * 0.585), DH * 0.055, DH * 0.034, 11, DH * 0.010 * (2.0 * pt).sin());
        self.bunting((DW * 0.585, DH * 0.945), (DW * 0.965, DH * 0.875), DH * 0.060, DH * 0.040, 12, DH * 0.012 * (2.0 * pt + 2.0).sin());
        self.lapisan("hutri_front");
        self.kawanan(0.19, 0.010, 5, 0x33506E, 190.0, t, T, 0.08, 14, 1.0, 14, 21);
    }

    fn hujan(&mut self) {
        let (t, T) = (self.t, 4.0f32);
        let pt = TAU * t / T;
        self.lapisan("hujan_sky");
        for (nama, ax, ay, wpx, bx, by, amp, ph) in [
            ("sprite_cloud_hujan81", 0.4861f32, 0.5948f32, 827.0f32, 0.22f32, 0.10f32, 0.010f32, 0.0f32),
            ("sprite_cloud_hujan82", 0.5073, 0.5887, 956.0, 0.62, 0.07, 0.008, 1.6),
            ("sprite_cloud_hujan83", 0.5000, 0.6451, 598.0, 0.92, 0.13, 0.011, 3.1),
            ("sprite_cloud_hujan84", 0.5000, 0.6401, 720.0, 0.45, 0.20, 0.013, 4.4),
        ] {
            let cx = DW * bx + DW * amp * (pt + ph).sin();
            self.awan(nama, ax, ay, cx, DH * by, wpx);
        }
        self.lapisan("hujan_far");
        self.mist(DH * 0.55, DH * 0.030, 135.0, (199, 212, 216), t, T, 0.0);
        self.lapisan("hujan_mid");
        self.mist(DH * 0.67, DH * 0.028, 115.0, (199, 212, 216), t, T, 1.8);
        self.lapisan("hujan_fg");
        self.rintik(t, T);
        self.riak(t, T);
        self.mist(DH * 0.60, DH * 0.035, 45.0, (205, 218, 222), t, T, 3.3);
    }
}

impl App {
    /// Tekstur tema dari aset WebP yang tertanam, disimpan di cache yang
    /// sama dengan `art()` di awal.rs.
    pub(crate) fn tema_tex(&mut self, ctx: &Context, nama: &'static str) -> TextureHandle {
        self.covers.art.entry(nama).or_insert_with(|| muat(ctx, nama, bytes(nama))).clone()
    }

    /// Gambar satu tema lengkap (latar berlapis + animasi live) memenuhi
    /// bingkai `r` dengan crop-tengah yang sama seperti `fill_cover`.
    /// `t` adalah detik sejak aplikasi berjalan (`input.time`).
    pub(crate) fn gambar_tema(&mut self, ctx: &Context, p: &Painter, r: Rect, tema: &str, t: f64) {
        {
            use std::sync::atomic::{AtomicUsize, Ordering};
            static N: AtomicUsize = AtomicUsize::new(0);
            let n = N.fetch_add(1, Ordering::Relaxed);
            if n < 5 || n % 500 == 0 {
                eprintln!("DIAG gambar#{n} tema={tema} t={t:.2} k={:.3}", (r.width() / DW).max(r.height() / DH));
            }
        }
        if r.width() <= 0.0 || r.height() <= 0.0 {
            return;
        }
        let k = (r.width() / DW).max(r.height() / DH);
        let o = pos2(r.center().x - DW * k * 0.5, r.center().y - DH * k * 0.5);
        let mut q = p.clone();
        let old = q.clip_rect();
        q.set_clip_rect(old.intersect(r));
        let mut kv = Kanvas { app: self, ctx, p: q, o, k, t: t as f32 };
        match tema {
            "pagi" => kv.pagi(),
            "siang" => kv.siang(),
            "senja" => kv.senja(),
            "malam" => kv.malam(),
            "kembang" => kv.tahun_baru(),
            "ramadan" => kv.ramadan(),
            "merdeka" => kv.hut_ri(),
            "hujan" => kv.hujan(),
            _ => kv.siang(),
        }
        // Bulan musim hujan: rintik digambar di atas tema fase hari apa
        // pun (kecuali perayaan), seperti perilaku beranda sebelumnya.
        if tema != "hujan" && !matches!(tema, "kembang" | "ramadan" | "merdeka") && dipaksa().is_none() && super::awal::musim_hujan() {
            kv.rintik(kv.t, 4.0);
        }
        kv.p.set_clip_rect(old);
    }
}
