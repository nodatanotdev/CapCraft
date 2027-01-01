//! Animasi pembuka: emblem muncul tanpa latar, lalu huruf CapCraft
//! menyala satu per satu mengikuti langkah pemuatan yang sungguhan.
//! Layar ini adalah layar loading — tidak ada tombol lewati; tiga
//! langkah yang ditunda dari `App::new` dijalankan di sini satu per
//! frame, dan animasi tidak pernah selesai sebelum langkah itu beres.
use super::home::fill_cover;
use super::theme::pal;
use super::App;
use eframe::egui::{self, Align2, Color32, FontFamily, FontId, Mesh, Rect, pos2, vec2};
use std::time::{Duration, Instant};

/// Langkah pemuatan yang ditunda dari App::new.
const TOTAL: usize = 3;
const HURUF: [char; 8] = ['C', 'a', 'p', 'C', 'r', 'a', 'f', 't'];

#[derive(Default)]
pub struct Splash {
    mulai: Option<Instant>,
    langkah: usize,
    disp: f32,
    fade: f32,
    selesai: bool,
}

impl App {
    /// Satu langkah pemuatan sungguhan yang ditunda dari App::new.
    fn splash_satu(&mut self, n: usize) {
        match n {
            0 => self.entries = self.store.list(),
            1 => {
                let d = self.data.join("huruf");
                crate::text::use_fonts(d);
            }
            _ => {
                let p = self.settings.proxy;
                crate::media::set_proxy(p);
            }
        }
    }

    fn splash_caption(&self) -> &'static str {
        match self.splash.langkah {
            0 => "Memuat daftar proyek",
            1 => "Menyiapkan huruf",
            2 => "Menyiapkan media",
            _ => {
                if self.splash.disp >= 1.0 {
                    "Siap"
                } else {
                    "Sebentar lagi"
                }
            }
        }
    }

    /// Mengembalikan true selama animasi pembuka masih tampil.
    /// Dipanggil dari cabang beranda di `ui()`; selama true, beranda
    /// belum digambar (kecuali pada fase fade di akhir).
    pub(crate) fn splash_tampil(&mut self, ui: &mut egui::Ui) -> bool {
        if self.splash.selesai || self.in_project {
            self.splash.selesai = true;
            return false;
        }
        let ctx = ui.ctx().clone();
        let mulai = *self.splash.mulai.get_or_insert_with(Instant::now);
        let t = mulai.elapsed().as_secs_f32();
        // Langkah sungguhan, satu per frame dengan jeda kecil antarlangkah.
        if self.splash.langkah < TOTAL && t >= self.splash.langkah as f32 * 0.09 {
            let n = self.splash.langkah;
            self.splash_satu(n);
            self.splash.langkah += 1;
        }
        // Pengaman: setelah 20 detik selesaikan semua langkah sekaligus
        // supaya layar loading tidak pernah menggantung selamanya.
        if t > 20.0 {
            while self.splash.langkah < TOTAL {
                let n = self.splash.langkah;
                self.splash_satu(n);
                self.splash.langkah += 1;
            }
        }
        // Kemajuan tampil mengejar langkah nyata maupun jam, mana yang
        // lebih lambat — huruf tidak pernah menyala sebelum waktunya.
        let target = (self.splash.langkah as f32 / TOTAL as f32)
            .max((t / 1.7).min(1.0))
            .min(1.0);
        let dt = ctx.input(|i| i.predicted_dt).min(0.1);
        if self.splash.disp < target {
            self.splash.disp = (self.splash.disp + dt / 1.1).min(target);
        }
        if self.splash.langkah >= TOTAL && self.splash.disp >= 1.0 {
            self.splash.fade = (self.splash.fade + dt / 0.3).min(1.0);
            if self.splash.fade >= 1.0 {
                self.splash.selesai = true;
            }
        }
        if self.splash.fade > 0.0 {
            self.home(ui);
        }
        self.splash_gambar(ui);
        ctx.request_repaint_after(Duration::from_millis(16));
        true
    }

    fn splash_gambar(&mut self, ui: &egui::Ui) {
        let ctx = ui.ctx();
        let rect = ctx.content_rect();
        let p = ui.painter();
        let dark = ctx.theme() == egui::Theme::Dark;
        let a = (1.0 - self.splash.fade).clamp(0.0, 1.0);
        let (ink, redup): ((u8, u8, u8), f32) = if dark {
            ((255, 255, 255), 64.0)
        } else {
            ((16, 32, 48), 80.0)
        };
        // Pemandangan tema musim di belakang, dilapisi gradien pengaman.
        let tex = self.art(ctx, super::awal::pilih_tema());
        fill_cover(p, rect, 0.0, &tex);
        let (oa, ob): (f32, f32) = if dark { (150.0, 95.0) } else { (205.0, 175.0) };
        let ca = if dark {
            Color32::from_rgba_unmultiplied(4, 10, 24, (oa * a) as u8)
        } else {
            Color32::from_rgba_unmultiplied(240, 246, 252, (oa * a) as u8)
        };
        let cb = if dark {
            Color32::from_rgba_unmultiplied(4, 10, 24, (ob * a) as u8)
        } else {
            Color32::from_rgba_unmultiplied(240, 246, 252, (ob * a) as u8)
        };
        let mut m = Mesh::default();
        for (pos, c) in [
            (rect.left_top(), ca),
            (rect.right_top(), ca),
            (rect.right_bottom(), cb),
            (rect.left_bottom(), cb),
        ] {
            m.colored_vertex(pos, c);
        }
        m.add_triangle(0, 1, 2);
        m.add_triangle(0, 2, 3);
        p.add(m);
        // Emblem tanpa latar: muncul sambil membesar sedikit.
        let logo = if dark { &self.logo_emblem } else { &self.logo_emblem_terang };
        let uk = (rect.width() * 0.30).clamp(84.0, 132.0);
        let timbang = (self.splash.disp * 2.4).clamp(0.0, 1.0);
        let skala = 0.86 + 0.14 * (1.0 - (1.0 - timbang).powi(2));
        let er = Rect::from_center_size(
            pos2(rect.center().x, rect.center().y - 58.0),
            vec2(uk * skala, uk * skala),
        );
        p.image(
            logo.id(),
            er,
            Rect::from_min_size(pos2(0.0, 0.0), vec2(1.0, 1.0)),
            Color32::from_white_alpha((255.0 * timbang * a) as u8),
        );
        // Huruf menyala satu per satu mengikuti kemajuan.
        let fsz = (rect.width() * 0.105).clamp(30.0, 50.0);
        let font = FontId::new(fsz, FontFamily::Name("bold".into()));
        let spasi = 2.0;
        let mut lebar: Vec<f32> = Vec::new();
        for ch in HURUF {
            let g = p.layout_no_wrap(ch.to_string(), font.clone(), Color32::WHITE);
            lebar.push(g.size().x);
        }
        let total: f32 = lebar.iter().sum::<f32>() + spasi * (HURUF.len() - 1) as f32;
        let mut x = rect.center().x - total / 2.0;
        let y = rect.center().y + 6.0;
        for (i, ch) in HURUF.iter().enumerate() {
            let lokal = (self.splash.disp * 8.8 - i as f32).clamp(0.0, 1.0);
            let ease = 1.0 - (1.0 - lokal).powi(2);
            let al = ((redup + (255.0 - redup) * ease) * a).round() as u8;
            let c = Color32::from_rgba_unmultiplied(ink.0, ink.1, ink.2, al);
            let g = p.layout_no_wrap(ch.to_string(), font.clone(), c);
            p.galley(pos2(x, y + (1.0 - ease) * -7.0), g, c);
            x += lebar[i] + spasi;
        }
        // Garis kemajuan tipis.
        let bw = (rect.width() * 0.55).min(300.0);
        let by = y + fsz + 26.0;
        let bar = Rect::from_min_size(pos2(rect.center().x - bw / 2.0, by), vec2(bw, 4.0));
        p.rect_filled(
            bar,
            2,
            Color32::from_rgba_unmultiplied(ink.0, ink.1, ink.2, (26.0 * a) as u8),
        );
        let isi = Rect::from_min_size(bar.min, vec2(bw * self.splash.disp, 4.0));
        if isi.width() > 0.0 {
            p.rect_filled(isi, 2, pal(ctx).accent.gamma_multiply(a));
        }
        // Keterangan tahap sekarang.
        if self.splash.fade < 0.5 {
            let cc = Color32::from_rgba_unmultiplied(ink.0, ink.1, ink.2, ((redup + 30.0) * a) as u8);
            p.text(
                pos2(rect.center().x, by + 17.0),
                Align2::CENTER_CENTER,
                self.splash_caption(),
                FontId::proportional(12.5),
                cc,
            );
        }
    }
}
