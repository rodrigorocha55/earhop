//! Interface do agente no Windows (visual do canvas "EarHop — identidade visual"):
//!  * painel escuro no estilo Windows 11, aberto pelo ícone da bandeja;
//!  * notificação compacta clara, sozinha por 4 s quando o fone chega ou o estojo abre;
//!  * menu da bandeja com troca automática liga/desliga.
//! Win32 puro + GDI+ (sem dependências extras). Cantos arredondados nativos via DWM.

use std::sync::atomic::{AtomicIsize, AtomicU32, Ordering};
use std::sync::Mutex;
use std::time::Duration;

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Graphics::GdiPlus::*;
// o GDI+ tem uma constante chamada `Ok`; esta importação explícita tem prioridade sobre o `*`
use std::result::Result::Ok;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::SetFocus;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::ble::{self, PodsStatus};
use crate::i18n::tr;
use crate::win;

const WM_SHOW_TOAST: u32 = WM_APP + 1;
const WM_TRAY: u32 = WM_APP + 2;
const WM_REFRESH: u32 = WM_APP + 3;
const WM_SHOW_PANEL: u32 = WM_APP + 4;
const ID_CLAIM: usize = 1;
const ID_RELEASE: usize = 2;
const ID_AUTO: usize = 3;
const ID_LOG: usize = 4;
const ID_QUIT: usize = 5;
const ID_GROUP: usize = 6;
const ID_NOTICE_CONNECT: usize = 7;
const ID_NOTICE_CASE: usize = 8;
const ID_HEADSET0: usize = 200; // 200.. = fones da lista
const TIMER_HIDE: usize = 1;
const TIMER_TICK: usize = 2;
const PANEL_W: f32 = 380.0;
const TOAST_W: f32 = 360.0;
const TOAST_H: f32 = 68.0;

// cores (ARGB)
const C_PANEL: u32 = 0xFF202020;
const C_CARD: u32 = 0xFF2B2B2B;
const C_TILE: u32 = 0xFF323232;
const C_TEXT: u32 = 0xFFFFFFFF;
const C_MUTED: u32 = 0xFFA0A0A0;
const C_ACCENT: u32 = 0xFF67E8F9; // destaque claro sobre fundo escuro (marca: #0E7490)
const C_OK: u32 = 0xFF6CCB5F;
const C_TOAST: u32 = 0xFFF9F9F9;

static PANEL: AtomicIsize = AtomicIsize::new(0);
static TOAST: AtomicIsize = AtomicIsize::new(0);
static TITLE: Mutex<String> = Mutex::new(String::new());
static HITS: Mutex<Vec<(f32, f32, f32, f32, u8)>> = Mutex::new(Vec::new()); // x, y, w, h, ação
static SCALE_BITS: AtomicU32 = AtomicU32::new(0x3F80_0000); // 1.0

fn scale() -> f32 {
    f32::from_bits(SCALE_BITS.load(Ordering::Relaxed))
}

fn hwnd_of(a: &AtomicIsize) -> Option<HWND> {
    let v = a.load(Ordering::Relaxed);
    (v != 0).then(|| HWND(v as *mut _))
}

fn post(msg: u32) {
    if let Some(h) = hwnd_of(&PANEL) {
        unsafe {
            let _ = PostMessageW(Some(h), msg, WPARAM(0), LPARAM(0));
        }
    }
}

/// Mostra a notificação compacta (qualquer thread).
pub fn show_balloon(title: &str) {
    *TITLE.lock().unwrap() = title.to_string();
    post(WM_SHOW_TOAST);
}

/// Atualiza bandeja e painel (qualquer thread).
pub fn refresh_tip() {
    post(WM_REFRESH);
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

/// Texto traduzido já no formato do Win32 (termina em zero).
fn wtr(pt: &'static str, en: &'static str) -> Vec<u16> {
    wide(tr(pt, en))
}

fn pct_txt(p: Option<u8>) -> String {
    p.map(|v| format!("{v}%")).unwrap_or_else(|| "--".into())
}

fn here() -> bool {
    win::FONE_AQUI.load(Ordering::Relaxed)
}

fn ago(d: Duration) -> String {
    let s = d.as_secs();
    if s < 60 {
        if crate::i18n::is_pt() { format!("há {s} s") } else { format!("{s} s ago") }
    } else if s < 3600 {
        if crate::i18n::is_pt() { format!("há {} min", s / 60) } else { format!("{} min ago", s / 60) }
    } else {
        if crate::i18n::is_pt() { format!("há {} h", s / 3600) } else { format!("{} h ago", s / 3600) }
    }
}

fn last_event() -> Option<String> {
    let st = win::STATUS.lock().ok()?;
    st.last_event.as_ref().map(|(t, at)| format!("{t} · {}", ago(at.elapsed())))
}

fn tip_text() -> String {
    let where_ = if here() {
        tr("fone conectado a este computador", "headphones connected to this PC")
    } else {
        tr("fone conectado a outro dispositivo", "headphones connected to another device")
    };
    let (l, r, c) = (tr("E", "L"), tr("D", "R"), tr("Estojo", "Case"));
    match ble::fresh() {
        Some(s) => format!("EarHop — {where_}\n{l} {}  {r} {}  {c} {}", pct_txt(s.left), pct_txt(s.right), pct_txt(s.case)),
        None => format!("EarHop — {where_}"),
    }
}

// ------------------------------------------------------------------ desenho (GDI+)

struct G(*mut GpGraphics);

impl G {
    unsafe fn brush(c: u32) -> *mut GpBrush {
        let mut b: *mut GpSolidFill = std::ptr::null_mut();
        unsafe { GdipCreateSolidFill(c, &mut b) };
        b as *mut GpBrush
    }

    unsafe fn rr_path(x: f32, y: f32, w: f32, h: f32, r: f32) -> *mut GpPath {
        unsafe {
            let mut p = std::ptr::null_mut();
            GdipCreatePath(FillModeAlternate, &mut p);
            let d = (r * 2.0).max(0.1);
            GdipAddPathArc(p, x, y, d, d, 180.0, 90.0);
            GdipAddPathArc(p, x + w - d, y, d, d, 270.0, 90.0);
            GdipAddPathArc(p, x + w - d, y + h - d, d, d, 0.0, 90.0);
            GdipAddPathArc(p, x, y + h - d, d, d, 90.0, 90.0);
            GdipClosePathFigure(p);
            p
        }
    }

    unsafe fn fill_rr(&self, x: f32, y: f32, w: f32, h: f32, r: f32, color: u32) {
        unsafe {
            let p = Self::rr_path(x, y, w, h, r);
            let b = Self::brush(color);
            GdipFillPath(self.0, b, p);
            GdipDeleteBrush(b);
            GdipDeletePath(p);
        }
    }

    unsafe fn pen(color: u32, width: f32) -> *mut GpPen {
        unsafe {
            let mut pen = std::ptr::null_mut();
            GdipCreatePen1(color, width, UnitPixel, &mut pen);
            GdipSetPenStartCap(pen, LineCapRound);
            GdipSetPenEndCap(pen, LineCapRound);
            pen
        }
    }

    unsafe fn stroke_rr(&self, x: f32, y: f32, w: f32, h: f32, r: f32, color: u32, width: f32) {
        unsafe {
            let p = Self::rr_path(x, y, w, h, r);
            let pen = Self::pen(color, width);
            GdipDrawPath(self.0, pen, p);
            GdipDeletePen(pen);
            GdipDeletePath(p);
        }
    }

    unsafe fn line(&self, x1: f32, y1: f32, x2: f32, y2: f32, color: u32, width: f32) {
        unsafe {
            let pen = Self::pen(color, width);
            GdipDrawLine(self.0, pen, x1, y1, x2, y2);
            GdipDeletePen(pen);
        }
    }

    unsafe fn dot(&self, cx: f32, cy: f32, r: f32, color: u32) {
        unsafe {
            let b = Self::brush(color);
            GdipFillEllipse(self.0, b, cx - r, cy - r, r * 2.0, r * 2.0);
            GdipDeleteBrush(b);
        }
    }

    /// Texto numa caixa; align: 0 esquerda, 1 centro, 2 direita.
    unsafe fn text(&self, s: &str, x: f32, y: f32, w: f32, size: f32, bold: bool, color: u32, align: u8) {
        unsafe {
            let mut fam = std::ptr::null_mut();
            if GdipCreateFontFamilyFromName(w!("Segoe UI Variable Text"), std::ptr::null_mut(), &mut fam) != Status(0) {
                GdipCreateFontFamilyFromName(w!("Segoe UI"), std::ptr::null_mut(), &mut fam);
            }
            let mut font = std::ptr::null_mut();
            let style = if bold { FontStyleBold.0 } else { FontStyleRegular.0 };
            GdipCreateFont(fam, size, style, UnitPixel, &mut font);
            let mut fmt = std::ptr::null_mut();
            GdipCreateStringFormat(0x1000, 0, &mut fmt); // sem quebra de linha
            let a = match align {
                1 => StringAlignmentCenter,
                2 => StringAlignmentFar,
                _ => StringAlignmentNear,
            };
            GdipSetStringFormatAlign(fmt, a);
            let b = Self::brush(color);
            let ws: Vec<u16> = s.encode_utf16().collect();
            let rect = RectF { X: x, Y: y, Width: w, Height: size * 1.6 };
            GdipDrawString(self.0, PCWSTR(ws.as_ptr()), ws.len() as i32, font, &rect, fmt, b);
            GdipDeleteBrush(b);
            GdipDeleteStringFormat(fmt);
            GdipDeleteFont(font);
            GdipDeleteFontFamily(fam);
        }
    }

    /// Raio (carregando).
    unsafe fn zap(&self, x: f32, y: f32, s: f32, color: u32) {
        unsafe {
            let pts = [
                PointF { X: x + 7.0 * s, Y: y },
                PointF { X: x, Y: y + 9.0 * s },
                PointF { X: x + 5.0 * s, Y: y + 9.0 * s },
                PointF { X: x + 3.0 * s, Y: y + 16.0 * s },
                PointF { X: x + 10.0 * s, Y: y + 6.0 * s },
                PointF { X: x + 5.0 * s, Y: y + 6.0 * s },
            ];
            let b = Self::brush(color);
            GdipFillPolygon(self.0, b, pts.as_ptr(), pts.len() as i32, FillModeAlternate);
            GdipDeleteBrush(b);
        }
    }

    /// Ícones de aparelho no estilo de traço (como no canvas).
    unsafe fn device_icon(&self, kind: &str, x: f32, y: f32, s: f32) {
        unsafe {
            let c = 0xFFE0E0E0;
            let wdt = 1.6 * s;
            match kind {
                "pc" => {
                    self.stroke_rr(x + 9.0 * s, y + 10.0 * s, 14.0 * s, 10.0 * s, 1.5 * s, c, wdt);
                    self.line(x + 6.0 * s, y + 23.0 * s, x + 26.0 * s, y + 23.0 * s, c, wdt);
                }
                "tab" => {
                    self.stroke_rr(x + 10.0 * s, y + 7.0 * s, 12.0 * s, 18.0 * s, 2.0 * s, c, wdt);
                    self.dot(x + 16.0 * s, y + 21.5 * s, 0.9 * s, c);
                }
                _ => {
                    self.stroke_rr(x + 11.5 * s, y + 7.0 * s, 9.0 * s, 18.0 * s, 2.0 * s, c, wdt);
                    self.dot(x + 16.0 * s, y + 21.5 * s, 0.9 * s, c);
                }
            }
        }
    }

    unsafe fn app_icon(&self, x: f32, y: f32, size: f32) {
        unsafe {
            let icon = load_icon(256);
            let mut bmp: *mut GpBitmap = std::ptr::null_mut();
            if GdipCreateBitmapFromHICON(icon, &mut bmp) == Status(0) {
                GdipDrawImageRectI(self.0, bmp as *mut GpImage, x as i32, y as i32, size as i32, size as i32);
                GdipDisposeImage(bmp as *mut GpImage);
            }
        }
    }
}

fn ring_color(p: Option<u8>) -> u32 {
    match p {
        Some(v) if v <= 20 => 0xFFF87171,
        Some(v) if v <= 40 => 0xFFFBBF24,
        Some(_) => C_OK,
        None => 0xFF5A5A5A,
    }
}

struct Row {
    kind: String,
    name: String,
    state: String,
    here: bool,
}

fn rows() -> Vec<Row> {
    let me = std::env::var("COMPUTERNAME").unwrap_or_else(|_| "este PC".into());
    let mut v = vec![Row {
        kind: "pc".into(),
        name: format!("{} ({me})", tr("Este computador", "This PC")),
        state: if here() { tr("Fone conectado", "Headphones connected").into() } else { tr("Disponível", "Available").into() },
        here: here(),
    }];
    if let Ok(st) = win::STATUS.lock() {
        for (name, p) in st.peers.iter() {
            let online = p.seen.elapsed() < Duration::from_secs(35);
            let state = match (name.eq_ignore_ascii_case("iphone"), online) {
                (true, _) => tr("Via app Atalhos", "Via Shortcuts app").to_string(),
                (_, true) => tr("Disponível", "Available").to_string(),
                (_, false) => format!("{} {}", tr("Última atividade", "Last seen"), ago(p.seen.elapsed())),
            };
            v.push(Row { kind: p.kind.clone(), name: win::display_name(name, &p.kind), state, here: false });
        }
    }
    v
}

fn panel_height() -> f32 {
    16.0 + 36.0 + 146.0 + 14.0 + 24.0 + rows().len() as f32 * 44.0 + 12.0 + 32.0 + 16.0
}

/// Desenha numa memória e copia de uma vez (sem piscar).
unsafe fn with_buffer(hwnd: HWND, w: i32, h: i32, draw: impl FnOnce(&G)) {
    unsafe {
        let mut ps = PAINTSTRUCT::default();
        let hdc = BeginPaint(hwnd, &mut ps);
        let mem = CreateCompatibleDC(Some(hdc));
        let bmp = CreateCompatibleBitmap(hdc, w, h);
        let old = SelectObject(mem, bmp.into());
        let mut gp = std::ptr::null_mut();
        GdipCreateFromHDC(mem, &mut gp);
        GdipSetSmoothingMode(gp, SmoothingModeAntiAlias);
        GdipSetTextRenderingHint(gp, TextRenderingHintClearTypeGridFit);
        draw(&G(gp));
        GdipDeleteGraphics(gp);
        let _ = BitBlt(hdc, 0, 0, w, h, Some(mem), 0, 0, SRCCOPY);
        SelectObject(mem, old);
        let _ = DeleteObject(bmp.into());
        let _ = DeleteDC(mem);
        let _ = EndPaint(hwnd, &ps);
    }
}

unsafe fn paint_panel(hwnd: HWND) {
    let s = scale();
    let (w, h) = (PANEL_W * s, panel_height() * s);
    unsafe {
        with_buffer(hwnd, w as i32, h as i32, |g| {
            let mut hits = Vec::new();
            g.fill_rr(0.0, 0.0, w, h, 0.0, C_PANEL);

            // cabeçalho
            g.app_icon(16.0 * s, 14.0 * s, 20.0 * s);
            g.text("EarHop", 42.0 * s, 15.0 * s, 120.0 * s, 13.0 * s, true, C_TEXT, 0);
            g.text(&win::headset(), (PANEL_W - 176.0) * s, 16.0 * s, 160.0 * s, 12.0 * s, false, C_MUTED, 2);

            // cartão de estado
            let (cx, cy, cw) = (16.0 * s, 52.0 * s, (PANEL_W - 32.0) * s);
            g.fill_rr(cx, cy, cw, 146.0 * s, 6.0 * s, C_CARD);
            let here = here();
            g.dot(cx + 18.0 * s, cy + 18.0 * s, 4.0 * s, if here { C_OK } else { 0xFF7A7A7A });
            g.text(if here { tr("Conectado a este computador", "Connected to this PC") } else { tr("Conectado a outro dispositivo", "Connected to another device") }, cx + 30.0 * s, cy + 8.0 * s, cw - 44.0 * s, 14.0 * s, true, C_TEXT, 0);
            if let Some(ev) = last_event() {
                g.text(&ev, cx + 30.0 * s, cy + 27.0 * s, cw - 44.0 * s, 11.0 * s, false, C_MUTED, 0);
            }
            let st: PodsStatus = ble::fresh().unwrap_or_default();
            let tiles = [
                (tr("Esquerdo", "Left"), st.left, st.charging_left),
                (tr("Direito", "Right"), st.right, st.charging_right),
                (tr("Estojo", "Case"), st.case, st.charging_case),
            ];
            let gap = 8.0 * s;
            let tw = (cw - 28.0 * s - 2.0 * gap) / 3.0;
            for (i, (name, pct, charging)) in tiles.iter().enumerate() {
                let tx = cx + 14.0 * s + i as f32 * (tw + gap);
                let ty = cy + 46.0 * s;
                g.fill_rr(tx, ty, tw, 86.0 * s, 6.0 * s, C_TILE);
                g.text(name, tx + 10.0 * s, ty + 8.0 * s, tw - 20.0 * s, 12.0 * s, false, C_MUTED, 0);
                let label = pct_txt(*pct);
                g.text(&label, tx + 10.0 * s, ty + 28.0 * s, tw - 20.0 * s, 20.0 * s, true, C_TEXT, 0);
                if *charging {
                    let tx2 = tx + 10.0 * s + label.chars().count() as f32 * 11.5 * s + 4.0 * s;
                    g.zap(tx2, ty + 34.0 * s, s, C_ACCENT);
                }
                g.fill_rr(tx + 10.0 * s, ty + 68.0 * s, tw - 20.0 * s, 4.0 * s, 2.0 * s, 0xFF4A4A4A);
                if let Some(p) = pct {
                    let fw = (tw - 20.0 * s) * *p as f32 / 100.0;
                    let col = if *charging { C_ACCENT } else { ring_color(*pct) };
                    g.fill_rr(tx + 10.0 * s, ty + 68.0 * s, fw.max(4.0 * s), 4.0 * s, 2.0 * s, col);
                }
            }

            // aparelhos
            let mut y = cy + 146.0 * s + 14.0 * s;
            g.text(tr("Dispositivos", "Devices"), 16.0 * s, y, 200.0 * s, 12.0 * s, false, C_MUTED, 0);
            y += 24.0 * s;
            for r in rows() {
                g.fill_rr(24.0 * s, y + 6.0 * s, 32.0 * s, 32.0 * s, 6.0 * s, C_TILE);
                g.device_icon(&r.kind, 24.0 * s, y + 6.0 * s, s);
                g.text(&r.name, 68.0 * s, y + 4.0 * s, 220.0 * s, 13.0 * s, false, C_TEXT, 0);
                g.text(&r.state, 68.0 * s, y + 23.0 * s, 220.0 * s, 11.0 * s, false, C_MUTED, 0);
                if r.here {
                    g.dot((PANEL_W - 56.0) * s, y + 22.0 * s, 3.5 * s, C_ACCENT);
                    g.text(tr("Ativo", "Active"), (PANEL_W - 50.0) * s, y + 14.0 * s, 40.0 * s, 11.0 * s, false, C_ACCENT, 0);
                }
                y += 44.0 * s;
            }

            // botões
            y += 12.0 * s;
            let bw = (PANEL_W - 32.0 - 48.0) * s;
            g.fill_rr(16.0 * s, y, bw, 32.0 * s, 4.0 * s, C_ACCENT);
            g.text(if here { tr("Desconectar o fone", "Disconnect headphones") } else { tr("Conectar a este computador", "Connect to this PC") }, 16.0 * s, y + 7.0 * s, bw, 13.0 * s, true, 0xFF10121A, 1);
            hits.push((16.0 * s, y, bw, 32.0 * s, if here { 2 } else { 1 }));
            let gx = 16.0 * s + bw + 8.0 * s;
            g.fill_rr(gx, y, 40.0 * s, 32.0 * s, 4.0 * s, 0xFF3A3A3A);
            g.stroke_rr(gx + 13.0 * s, y + 9.0 * s, 14.0 * s, 14.0 * s, 7.0 * s, C_TEXT, 1.6 * s);
            g.dot(gx + 20.0 * s, y + 16.0 * s, 2.5 * s, C_TEXT);
            hits.push((gx, y, 40.0 * s, 32.0 * s, 3));
            *HITS.lock().unwrap() = hits;
        });
    }
}

unsafe fn paint_toast(hwnd: HWND) {
    let s = scale();
    let (w, h) = (TOAST_W * s, TOAST_H * s);
    let title = TITLE.lock().unwrap().clone();
    let sub = match (last_event(), ble::fresh()) {
        (Some(ev), Some(b)) => format!("{ev} · {} {} {} {}", tr("E", "L"), pct_txt(b.left), tr("D", "R"), pct_txt(b.right)),
        (Some(ev), None) => ev,
        (None, Some(b)) => format!("{} {}  {} {}  {} {}", tr("E", "L"), pct_txt(b.left), tr("D", "R"), pct_txt(b.right), tr("Estojo", "Case"), pct_txt(b.case)),
        (None, None) => win::headset(),
    };
    unsafe {
        with_buffer(hwnd, w as i32, h as i32, |g| {
            g.fill_rr(0.0, 0.0, w, h, 0.0, C_TOAST);
            g.app_icon(16.0 * s, 18.0 * s, 32.0 * s);
            g.text(&title, 60.0 * s, 14.0 * s, w - 76.0 * s, 14.0 * s, true, 0xFF1A1A1A, 0);
            g.text(&sub, 60.0 * s, 36.0 * s, w - 76.0 * s, 12.0 * s, false, 0xFF5C5C5C, 0);
        });
    }
}

// ------------------------------------------------------------------ janelas

fn work_area() -> RECT {
    let mut area = RECT::default();
    unsafe {
        let _ = SystemParametersInfoW(SPI_GETWORKAREA, 0, Some(&mut area as *mut _ as *mut _), Default::default());
    }
    area
}

unsafe fn round_corners(hwnd: HWND) {
    unsafe {
        let pref = DWMWCP_ROUND;
        let _ = DwmSetWindowAttribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE, &pref as *const _ as *const _, 4);
    }
}

static LAST_H: AtomicU32 = AtomicU32::new(0);

unsafe fn place_panel(p: HWND) {
    let s = scale();
    let (w, h) = ((PANEL_W * s) as i32, (panel_height() * s) as i32);
    LAST_H.store(h as u32, Ordering::Relaxed);
    let a = work_area();
    unsafe {
        let _ = SetWindowPos(p, Some(HWND_TOPMOST), a.right - w - (12.0 * s) as i32, a.bottom - h - (12.0 * s) as i32, w, h, SWP_SHOWWINDOW);
    }
}

unsafe fn show_panel() {
    let Some(p) = hwnd_of(&PANEL) else { return };
    unsafe {
        if let Some(t) = hwnd_of(&TOAST) {
            let _ = ShowWindow(t, SW_HIDE);
        }
        place_panel(p);
        let _ = SetForegroundWindow(p);
        let _ = InvalidateRect(Some(p), None, false);
        SetTimer(Some(p), TIMER_TICK, 1000, None);
    }
}

unsafe fn hide_panel() {
    if let Some(p) = hwnd_of(&PANEL) {
        unsafe {
            let _ = KillTimer(Some(p), TIMER_TICK);
            let _ = ShowWindow(p, SW_HIDE);
        }
    }
}

unsafe fn show_toast() {
    let Some(t) = hwnd_of(&TOAST) else { return };
    let s = scale();
    let (w, h) = ((TOAST_W * s) as i32, (TOAST_H * s) as i32);
    let a = work_area();
    unsafe {
        let _ = SetWindowPos(t, Some(HWND_TOPMOST), a.right - w - (12.0 * s) as i32, a.bottom - h - (12.0 * s) as i32, w, h, SWP_NOACTIVATE | SWP_SHOWWINDOW);
        let _ = InvalidateRect(Some(t), None, false);
        SetTimer(Some(t), TIMER_HIDE, 4500, None);
    }
}

unsafe fn tray(hwnd: HWND, msg: NOTIFY_ICON_MESSAGE) {
    unsafe {
        let mut nid = NOTIFYICONDATAW {
            cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: hwnd,
            uID: 1,
            uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
            uCallbackMessage: WM_TRAY,
            hIcon: load_icon(32),
            ..Default::default()
        };
        let tip = wide(&tip_text());
        let n = tip.len().min(127);
        nid.szTip[..n].copy_from_slice(&tip[..n]);
        let _ = Shell_NotifyIconW(msg, &nid);
    }
}

static ICON_SMALL: AtomicIsize = AtomicIsize::new(0);
static ICON_BIG: AtomicIsize = AtomicIsize::new(0);

/// Ícone do app (carregado uma vez por tamanho e reaproveitado).
fn load_icon(size: i32) -> HICON {
    let cache = if size <= 32 { &ICON_SMALL } else { &ICON_BIG };
    let v = cache.load(Ordering::Relaxed);
    if v != 0 {
        return HICON(v as *mut _);
    }
    let h = load_icon_uncached(size);
    cache.store(h.0 as isize, Ordering::Relaxed);
    h
}

fn load_icon_uncached(size: i32) -> HICON {
    unsafe {
        if let Ok(exe) = std::env::current_exe() {
            let ico = exe.with_file_name("airswitch.ico");
            let p = wide(&ico.to_string_lossy());
            if let Ok(h) = LoadImageW(None, PCWSTR(p.as_ptr()), IMAGE_ICON, size, size, LR_LOADFROMFILE) {
                return HICON(h.0);
            }
        }
        LoadIconW(None, IDI_APPLICATION).unwrap_or_default()
    }
}

unsafe fn menu(hwnd: HWND) {
    unsafe {
        let Ok(m) = CreatePopupMenu() else { return };
        let _ = AppendMenuW(m, MF_STRING, ID_CLAIM, PCWSTR(wtr("Conectar a este computador", "Connect to this PC").as_ptr()));
        let _ = AppendMenuW(m, MF_STRING, ID_RELEASE, PCWSTR(wtr("Desconectar o fone", "Disconnect headphones").as_ptr()));
        let _ = AppendMenuW(m, MF_SEPARATOR, 0, PCWSTR::null());
        let auto = if win::AUTO.load(Ordering::Relaxed) { MF_CHECKED } else { MF_UNCHECKED };
        let _ = AppendMenuW(m, MF_STRING | auto, ID_AUTO, PCWSTR(wtr("Troca automática", "Automatic switching").as_ptr()));
        // submenu com os fones pareados; o atual fica marcado
        let choices = win::headset_choices();
        let current = win::headset();
        if let Ok(sub) = CreatePopupMenu() {
            if choices.is_empty() {
                let _ = AppendMenuW(sub, MF_STRING | MF_GRAYED, 0, PCWSTR(wtr("Nenhum fone Bluetooth pareado", "No paired Bluetooth headphones").as_ptr()));
            }
            for (i, c) in choices.iter().enumerate().take(50) {
                let t = wide(c);
                let mark = if c.to_lowercase().contains(&current.to_lowercase()) { MF_CHECKED } else { MF_UNCHECKED };
                let _ = AppendMenuW(sub, MF_STRING | mark, ID_HEADSET0 + i, PCWSTR(t.as_ptr()));
            }
            let _ = AppendMenuW(m, MF_POPUP, sub.0 as usize, PCWSTR(wtr("Fone de ouvido", "Headphones").as_ptr()));
        }
        // avisos (balões)
        if let Ok(sub) = CreatePopupMenu() {
            let ck = |on: bool| if on { MF_CHECKED } else { MF_UNCHECKED };
            let _ = AppendMenuW(sub, MF_STRING | ck(win::flag("notice_connect", true)), ID_NOTICE_CONNECT, PCWSTR(wtr("Ao conectar o fone", "When the headphones connect").as_ptr()));
            let _ = AppendMenuW(sub, MF_STRING | ck(win::flag("notice_case", true)), ID_NOTICE_CASE, PCWSTR(wtr("Ao abrir o estojo (bateria)", "When the case opens (battery)").as_ptr()));
            let _ = AppendMenuW(m, MF_POPUP, sub.0 as usize, PCWSTR(wtr("Avisos", "Notifications").as_ptr()));
        }
        let _ = AppendMenuW(m, MF_STRING, ID_GROUP, PCWSTR(wtr("Código do grupo…", "Group code…").as_ptr()));
        let _ = AppendMenuW(m, MF_STRING, ID_LOG, PCWSTR(wtr("Abrir registro de eventos", "Open event log").as_ptr()));
        let _ = AppendMenuW(m, MF_SEPARATOR, 0, PCWSTR::null());
        let _ = AppendMenuW(m, MF_STRING, ID_QUIT, PCWSTR(wtr("Encerrar o EarHop", "Quit EarHop").as_ptr()));
        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let _ = SetForegroundWindow(hwnd);
        let cmd = TrackPopupMenu(m, TPM_RETURNCMD | TPM_RIGHTBUTTON, pt.x, pt.y, None, hwnd, None).0 as usize;
        let _ = DestroyMenu(m);
        match cmd {
            ID_CLAIM => win::manual_claim(),
            ID_RELEASE => win::manual_release(),
            ID_AUTO => win::set_auto(!win::AUTO.load(Ordering::Relaxed)),
            ID_GROUP => open_group_window(),
            ID_NOTICE_CONNECT => win::set_flag("notice_connect", !win::flag("notice_connect", true)),
            ID_NOTICE_CASE => win::set_flag("notice_case", !win::flag("notice_case", true)),
            c if c >= ID_HEADSET0 && c < ID_HEADSET0 + choices.len() => {
                let name = &choices[c - ID_HEADSET0];
                if !name.to_lowercase().contains(&current.to_lowercase()) {
                    win::set_headset(name);
                    // reinicia para o agente passar a usar o fone novo
                    if let Ok(exe) = std::env::current_exe() {
                        let _ = std::process::Command::new(exe).arg("--restart").spawn();
                    }
                    tray(hwnd, NIM_DELETE);
                    PostQuitMessage(0);
                }
            }
            ID_LOG => {
                let base = std::env::var("LOCALAPPDATA").unwrap_or_default();
                let _ = std::process::Command::new("notepad").arg(format!("{base}\\airswitch\\agent.log")).spawn();
            }
            ID_QUIT => {
                tray(hwnd, NIM_DELETE);
                PostQuitMessage(0);
            }
            _ => {}
        }
    }
}

fn is(hwnd: HWND, a: &AtomicIsize) -> bool {
    hwnd.0 as isize == a.load(Ordering::Relaxed)
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_PAINT if is(hwnd, &PANEL) => {
                paint_panel(hwnd);
                LRESULT(0)
            }
            WM_PAINT if is(hwnd, &TOAST) => {
                paint_toast(hwnd);
                LRESULT(0)
            }
            WM_ERASEBKGND => LRESULT(1),
            WM_ACTIVATE if is(hwnd, &PANEL) && (wp.0 & 0xFFFF) as u32 == WA_INACTIVE => {
                hide_panel();
                LRESULT(0)
            }
            WM_SHOW_TOAST => {
                show_toast();
                tray(hwnd, NIM_MODIFY);
                LRESULT(0)
            }
            WM_REFRESH => {
                tray(hwnd, NIM_MODIFY);
                if IsWindowVisible(hwnd).as_bool() {
                    // só reposiciona se a altura mudou (novo aparelho); senão apenas redesenha
                    let h = (panel_height() * scale()) as i32;
                    if h != LAST_H.load(Ordering::Relaxed) as i32 {
                        place_panel(hwnd);
                    }
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            WM_TIMER if wp.0 == TIMER_HIDE => {
                let _ = KillTimer(Some(hwnd), TIMER_HIDE);
                let _ = ShowWindow(hwnd, SW_HIDE);
                LRESULT(0)
            }
            WM_TIMER if wp.0 == TIMER_TICK => {
                let _ = InvalidateRect(Some(hwnd), None, false);
                LRESULT(0)
            }
            WM_LBUTTONDOWN if is(hwnd, &TOAST) => {
                let _ = ShowWindow(hwnd, SW_HIDE);
                show_panel();
                LRESULT(0)
            }
            WM_LBUTTONDOWN if is(hwnd, &PANEL) => {
                let (x, y) = ((lp.0 & 0xFFFF) as i16 as f32, ((lp.0 >> 16) & 0xFFFF) as i16 as f32);
                let hit = HITS
                    .lock()
                    .unwrap()
                    .iter()
                    .find(|(hx, hy, hw, hh, _)| x >= *hx && x <= hx + hw && y >= *hy && y <= hy + hh)
                    .map(|h| h.4);
                match hit {
                    Some(1) => win::manual_claim(),
                    Some(2) => win::manual_release(),
                    Some(3) => menu(hwnd),
                    _ => {}
                }
                LRESULT(0)
            }
            WM_SHOW_PANEL => {
                show_panel();
                LRESULT(0)
            }
            WM_TRAY => {
                match lp.0 as u32 {
                    WM_RBUTTONUP => menu(hwnd),
                    WM_LBUTTONUP => {
                        if IsWindowVisible(hwnd).as_bool() {
                            hide_panel();
                        } else {
                            show_panel();
                        }
                    }
                    _ => {}
                }
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wp, lp),
        }
    }
}

/// Garante uma só cópia do agente. Se já houver uma rodando, abre o painel dela e devolve true
/// (útil quando o usuário clica no atalho do menu Iniciar com o EarHop já aberto).
pub fn already_running() -> bool {
    unsafe {
        // reiniciando (troca de fone): espera a cópia antiga fechar
        let restarting = std::env::args().any(|a| a == "--restart");
        let mut h = CreateMutexW(None, false, w!("Local\\EarHopAgent"));
        for _ in 0..50 {
            if !(restarting && GetLastError() == ERROR_ALREADY_EXISTS) {
                break;
            }
            if let Ok(old) = h {
                let _ = CloseHandle(old);
            }
            std::thread::sleep(Duration::from_millis(100));
            h = CreateMutexW(None, false, w!("Local\\EarHopAgent"));
        }
        if GetLastError() == ERROR_ALREADY_EXISTS {
            if let Ok(hw) = FindWindowW(w!("EarHopWindow"), PCWSTR::null()) {
                let _ = PostMessageW(Some(hw), WM_SHOW_PANEL, WPARAM(0), LPARAM(0));
            }
            return true;
        }
        std::mem::forget(h); // o mutex vive enquanto o processo viver
        false
    }
}

/// Cria as janelas e o ícone da bandeja e roda o laço de mensagens (thread principal).
pub fn run() -> windows::core::Result<()> {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        SCALE_BITS.store((GetDpiForSystem() as f32 / 96.0).to_bits(), Ordering::Relaxed);

        let mut token = 0usize;
        let input = GdiplusStartupInput { GdiplusVersion: 1, ..Default::default() };
        GdiplusStartup(&mut token, &input, std::ptr::null_mut());

        let hinst: HINSTANCE = GetModuleHandleW(PCWSTR::null())?.into();
        let class = w!("EarHopWindow");
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(wndproc),
            hInstance: hinst,
            lpszClassName: class,
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            ..Default::default()
        };
        RegisterClassExW(&wc);

        let panel = CreateWindowExW(WS_EX_TOPMOST | WS_EX_TOOLWINDOW, class, w!("EarHop"), WS_POPUP, 0, 0, 10, 10, None, None, Some(hinst), None)?;
        let toast = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            class,
            w!("EarHop"),
            WS_POPUP,
            0,
            0,
            10,
            10,
            None,
            None,
            Some(hinst),
            None,
        )?;
        round_corners(panel);
        round_corners(toast);
        PANEL.store(panel.0 as isize, Ordering::Relaxed);
        TOAST.store(toast.0 as isize, Ordering::Relaxed);
        tray(panel, NIM_ADD);

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            // Tab e Enter na janela do código do grupo
            let g = GROUP_WIN.load(Ordering::Relaxed);
            if g != 0 && IsDialogMessageW(HWND(g as _), &msg).as_bool() {
                continue;
            }
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        Ok(())
    }
}

// ------------------------------------------------------------ código do grupo

static GROUP_WIN: AtomicIsize = AtomicIsize::new(0);
const IDC_CODE: usize = 101;
const IDC_URL: usize = 102;
const IDC_COPY: usize = 103;
const IDC_SAVE: usize = 104;
const IDC_CANCEL: usize = 105;
const EM_SETSEL: u32 = 0x00B1;
const EM_SETLIMITTEXT: u32 = 0x00C5;

unsafe fn ui_font(pt: f32, bold: bool) -> HFONT {
    unsafe {
        let mut lf = LOGFONTW { lfHeight: -((pt * 96.0 / 72.0 * scale()).round() as i32), lfWeight: if bold { 600 } else { 400 }, ..Default::default() };
        lf.lfQuality = CLEARTYPE_QUALITY;
        for (i, c) in "Segoe UI".encode_utf16().enumerate() {
            lf.lfFaceName[i] = c;
        }
        CreateFontIndirectW(&lf)
    }
}

/// Janela simples (controles nativos do Windows) para ver e trocar o código do grupo.
unsafe fn open_group_window() {
    unsafe {
        let old = GROUP_WIN.load(Ordering::Relaxed);
        if old != 0 {
            let _ = SetForegroundWindow(HWND(old as _));
            return;
        }
        let hinst: HINSTANCE = GetModuleHandleW(PCWSTR::null()).map(Into::into).unwrap_or_default();
        let class = w!("EarHopGroup");
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(group_proc),
            hInstance: hinst,
            lpszClassName: class,
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            hbrBackground: GetSysColorBrush(COLOR_WINDOW),
            hIcon: LoadImageW(Some(hinst), PCWSTR(1 as _), IMAGE_ICON, 0, 0, LR_DEFAULTSIZE).map(|h| HICON(h.0)).unwrap_or_default(),
            ..Default::default()
        };
        RegisterClassExW(&wc); // falha sem problema se já registrada

        let k = scale();
        let px = |v: f32| (v * k).round() as i32;
        let (w, h) = (px(460.0), px(300.0));
        let (sw, sh) = (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN));
        let Ok(hwnd) = CreateWindowExW(
            WS_EX_DLGMODALFRAME,
            class,
            PCWSTR(wtr("EarHop — código do grupo", "EarHop — group code").as_ptr()),
            WS_CAPTION | WS_SYSMENU | WS_VISIBLE,
            (sw - w) / 2,
            (sh - h) / 2,
            w,
            h,
            None,
            None,
            Some(hinst),
            None,
        ) else {
            return;
        };
        GROUP_WIN.store(hwnd.0 as isize, Ordering::Relaxed);

        let mut rc = RECT::default();
        let _ = GetClientRect(hwnd, &mut rc);
        let cw = rc.right;
        let m = px(20.0);
        let f_text = ui_font(10.0, false);
        let f_code = ui_font(20.0, true);
        let child = |cls: PCWSTR, text: &str, style: u32, x: i32, y: i32, cw_: i32, ch: i32, id: usize, font: HFONT, ex: WINDOW_EX_STYLE| {
            let t = wide(text);
            if let Ok(c) = CreateWindowExW(
                ex,
                cls,
                PCWSTR(t.as_ptr()),
                WINDOW_STYLE(style) | WS_CHILD | WS_VISIBLE,
                x,
                y,
                cw_,
                ch,
                Some(hwnd),
                Some(HMENU(id as _)),
                Some(hinst),
                None,
            ) {
                SendMessageW(c, WM_SETFONT, Some(WPARAM(font.0 as usize)), Some(LPARAM(1)));
            }
        };
        child(
            w!("STATIC"),
            tr(
                "Utilize o mesmo código em todos os seus dispositivos. Mensagens de dispositivos com outro código são ignoradas.",
                "Use the same code on all your devices. Messages from devices with a different code are ignored.",
            ),
            0,
            m,
            m,
            cw - 2 * m,
            px(40.0),
            0,
            f_text,
            WINDOW_EX_STYLE(0),
        );
        child(
            w!("EDIT"),
            &crate::group::pretty(&win::group_code()),
            (ES_CENTER | ES_AUTOHSCROLL) as u32 | WS_TABSTOP.0,
            m,
            px(66.0),
            cw - 2 * m,
            px(44.0),
            IDC_CODE,
            f_code,
            WS_EX_CLIENTEDGE,
        );
        child(w!("STATIC"), tr("Endereço para o atalho do iPhone:", "Address for the iPhone Shortcut:"), 0, m, px(124.0), cw - 2 * m, px(20.0), 0, f_text, WINDOW_EX_STYLE(0));
        child(
            w!("EDIT"),
            &win::iphone_url(),
            (ES_READONLY | ES_AUTOHSCROLL) as u32 | WS_TABSTOP.0,
            m,
            px(146.0),
            cw - 2 * m - px(96.0),
            px(26.0),
            IDC_URL,
            f_text,
            WS_EX_CLIENTEDGE,
        );
        child(w!("BUTTON"), tr("Copiar", "Copy"), WS_TABSTOP.0, cw - m - px(88.0), px(145.0), px(88.0), px(28.0), IDC_COPY, f_text, WINDOW_EX_STYLE(0));
        let by = rc.bottom - m - px(30.0);
        child(w!("BUTTON"), tr("Cancelar", "Cancel"), WS_TABSTOP.0, cw - m - px(100.0), by, px(100.0), px(30.0), IDC_CANCEL, f_text, WINDOW_EX_STYLE(0));
        child(
            w!("BUTTON"),
            tr("Salvar", "Save"),
            BS_DEFPUSHBUTTON as u32 | WS_TABSTOP.0,
            cw - m - px(208.0),
            by,
            px(100.0),
            px(30.0),
            IDC_SAVE,
            f_text,
            WINDOW_EX_STYLE(0),
        );
        if let Ok(e) = GetDlgItem(Some(hwnd), IDC_CODE as i32) {
            SendMessageW(e, EM_SETLIMITTEXT, Some(WPARAM(20)), None);
            let _ = SetFocus(Some(e));
            SendMessageW(e, EM_SETSEL, Some(WPARAM(0)), Some(LPARAM(-1)));
        }
        let _ = SetForegroundWindow(hwnd);
    }
}

unsafe extern "system" fn group_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_CTLCOLORSTATIC => LRESULT(GetSysColorBrush(COLOR_WINDOW).0 as isize),
            WM_COMMAND => {
                match wp.0 & 0xFFFF {
                    IDC_COPY => {
                        if let Ok(e) = GetDlgItem(Some(hwnd), IDC_URL as i32) {
                            SendMessageW(e, EM_SETSEL, Some(WPARAM(0)), Some(LPARAM(-1)));
                            SendMessageW(e, WM_COPY, None, None);
                        }
                    }
                    IDC_SAVE | 1 /* IDOK: Enter */ => {
                        let mut buf = [0u16; 64];
                        let n = GetDlgItem(Some(hwnd), IDC_CODE as i32).map(|e| GetWindowTextW(e, &mut buf)).unwrap_or(0);
                        let text = String::from_utf16_lossy(&buf[..n.max(0) as usize]);
                        if win::set_group(&text) {
                            let _ = DestroyWindow(hwnd);
                        } else {
                            MessageBoxW(Some(hwnd), PCWSTR(wtr("O código deve conter 12 dígitos.", "The code must have 12 digits.").as_ptr()), w!("EarHop"), MB_ICONWARNING | MB_OK);
                        }
                    }
                    IDC_CANCEL | 2 /* IDCANCEL: Esc */ => {
                        let _ = DestroyWindow(hwnd);
                    }
                    _ => {}
                }
                LRESULT(0)
            }
            WM_CLOSE => {
                let _ = DestroyWindow(hwnd);
                LRESULT(0)
            }
            WM_DESTROY => {
                GROUP_WIN.store(0, Ordering::Relaxed);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wp, lp),
        }
    }
}
