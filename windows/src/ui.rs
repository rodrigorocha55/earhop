//! Interface do agente no Windows: ícone na bandeja + balão flutuante com a bateria.
//! Win32 puro + GDI+ (sem dependências extras).

use std::sync::atomic::{AtomicIsize, Ordering};
use std::sync::Mutex;

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Graphics::GdiPlus::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::ble::{self, PodsStatus};

const WM_SHOW_BALLOON: u32 = WM_APP + 1;
const WM_TRAY: u32 = WM_APP + 2;
const WM_REFRESH_TIP: u32 = WM_APP + 3;
const ID_SHOW: usize = 1;
const ID_LOG: usize = 2;
const ID_QUIT: usize = 3;
const TIMER_HIDE: usize = 1;

static HWND_RAW: AtomicIsize = AtomicIsize::new(0);
static TITLE: Mutex<String> = Mutex::new(String::new());
static SCALE_BITS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0x3F80_0000); // 1.0

fn scale() -> f32 {
    f32::from_bits(SCALE_BITS.load(Ordering::Relaxed))
}

fn hwnd() -> Option<HWND> {
    let v = HWND_RAW.load(Ordering::Relaxed);
    (v != 0).then(|| HWND(v as *mut _))
}

/// Pede para mostrar o balão (pode ser chamado de qualquer thread).
pub fn show_balloon(title: &str) {
    *TITLE.lock().unwrap() = title.to_string();
    if let Some(h) = hwnd() {
        unsafe {
            let _ = PostMessageW(Some(h), WM_SHOW_BALLOON, WPARAM(0), LPARAM(0));
        }
    }
}

/// Atualiza o texto do ícone da bandeja (qualquer thread).
pub fn refresh_tip() {
    if let Some(h) = hwnd() {
        unsafe {
            let _ = PostMessageW(Some(h), WM_REFRESH_TIP, WPARAM(0), LPARAM(0));
        }
    }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

fn pct_txt(p: Option<u8>, charging: bool) -> String {
    let base = p.map(|v| format!("{v}%")).unwrap_or_else(|| "--".into());
    if charging { format!("{base} ⚡") } else { base }
}

fn tip_text() -> String {
    let here = if crate::win::FONE_AQUI.load(Ordering::Relaxed) { "fone aqui" } else { "fone em outro aparelho" };
    match ble::fresh() {
        Some(s) => format!(
            "AirSwitch — {here}\nE {}  D {}  Estojo {}",
            pct_txt(s.left, s.charging_left),
            pct_txt(s.right, s.charging_right),
            pct_txt(s.case, s.charging_case)
        ),
        None => format!("AirSwitch — {here}"),
    }
}

// ------------------------------------------------------------------ desenho

struct G(*mut GpGraphics);

impl G {
    unsafe fn brush(c: u32) -> *mut GpBrush {
        let mut b = std::ptr::null_mut();
        unsafe { GdipCreateSolidFill(c, &mut b) };
        b as *mut GpBrush
    }

    unsafe fn round_rect(&self, x: f32, y: f32, w: f32, h: f32, r: f32, color: u32) {
        unsafe {
            let mut p = std::ptr::null_mut();
            GdipCreatePath(FillModeAlternate, &mut p);
            let d = r * 2.0;
            GdipAddPathArc(p, x, y, d, d, 180.0, 90.0);
            GdipAddPathArc(p, x + w - d, y, d, d, 270.0, 90.0);
            GdipAddPathArc(p, x + w - d, y + h - d, d, d, 0.0, 90.0);
            GdipAddPathArc(p, x, y + h - d, d, d, 90.0, 90.0);
            GdipClosePathFigure(p);
            let b = Self::brush(color);
            GdipFillPath(self.0, b, p);
            GdipDeleteBrush(b);
            GdipDeletePath(p);
        }
    }

    unsafe fn ellipse(&self, x: f32, y: f32, w: f32, h: f32, color: u32) {
        unsafe {
            let b = Self::brush(color);
            GdipFillEllipse(self.0, b, x, y, w, h);
            GdipDeleteBrush(b);
        }
    }

    unsafe fn arc(&self, cx: f32, cy: f32, r: f32, width: f32, start: f32, sweep: f32, color: u32) {
        unsafe {
            let mut pen = std::ptr::null_mut();
            GdipCreatePen1(color, width, UnitPixel, &mut pen);
            GdipSetPenStartCap(pen, LineCapRound);
            GdipSetPenEndCap(pen, LineCapRound);
            GdipDrawArc(self.0, pen, cx - r, cy - r, r * 2.0, r * 2.0, start, sweep);
            GdipDeletePen(pen);
        }
    }

    unsafe fn text(&self, s: &str, x: f32, y: f32, w: f32, size: f32, bold: bool, color: u32) {
        unsafe {
            let mut fam = std::ptr::null_mut();
            GdipCreateFontFamilyFromName(w!("Segoe UI"), std::ptr::null_mut(), &mut fam);
            let mut font = std::ptr::null_mut();
            let style = if bold { FontStyleBold.0 } else { FontStyleRegular.0 };
            GdipCreateFont(fam, size, style, UnitPixel, &mut font);
            let mut fmt = std::ptr::null_mut();
            GdipCreateStringFormat(0, 0, &mut fmt);
            GdipSetStringFormatAlign(fmt, StringAlignmentCenter);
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

    /// Fone genérico (mesmo desenho do ícone): corpo, haste, ponteira.
    unsafe fn bud(&self, cx: f32, cy: f32, k: f32, mirror: bool) {
        unsafe {
            GdipTranslateWorldTransform(self.0, cx, cy, MatrixOrderPrepend);
            if mirror {
                GdipScaleWorldTransform(self.0, -1.0, 1.0, MatrixOrderPrepend);
            }
            GdipRotateWorldTransform(self.0, 14.0, MatrixOrderPrepend);
            self.round_rect(-16.0 * k, -6.0 * k, 32.0 * k, 96.0 * k, 16.0 * k, 0xFFF4F7FB);
            self.ellipse(-44.0 * k, -74.0 * k, 88.0 * k, 88.0 * k, 0xFFFFFFFF);
            self.ellipse(20.0 * k, -62.0 * k, 40.0 * k, 48.0 * k, 0xFFB9C8DA);
            GdipResetWorldTransform(self.0);
        }
    }

    unsafe fn case_icon(&self, cx: f32, cy: f32, s: f32) {
        unsafe {
            self.round_rect(cx - 26.0 * s, cy - 20.0 * s, 52.0 * s, 40.0 * s, 13.0 * s, 0xFFF4F7FB);
            self.round_rect(cx - 22.0 * s, cy - 8.0 * s, 44.0 * s, 1.5 * s, 0.7 * s, 0xFF9FB3C8);
            self.ellipse(cx - 2.5 * s, cy + 3.0 * s, 5.0 * s, 5.0 * s, 0xFF34D399);
        }
    }
}

fn ring_color(p: Option<u8>) -> u32 {
    match p {
        None => 0xFF64748B,
        Some(v) if v <= 20 => 0xFFF87171,
        Some(v) if v <= 40 => 0xFFFBBF24,
        _ => 0xFF34D399,
    }
}

unsafe fn paint(hwnd: HWND) {
    unsafe {
        let s = scale();
        let mut ps = PAINTSTRUCT::default();
        let hdc = BeginPaint(hwnd, &mut ps);
        let mut gp = std::ptr::null_mut();
        GdipCreateFromHDC(hdc, &mut gp);
        let g = G(gp);
        GdipSetSmoothingMode(gp, SmoothingModeAntiAlias);
        GdipSetTextRenderingHint(gp, TextRenderingHintAntiAlias);

        let (w, h) = (360.0 * s, 200.0 * s);
        g.round_rect(0.0, 0.0, w, h, 24.0 * s, 0xFF15203A);
        let title = TITLE.lock().unwrap().clone();
        g.text(&title, 0.0, 12.0 * s, w, 17.0 * s, true, 0xFFFFFFFF);

        let st: PodsStatus = ble::fresh().unwrap_or_default();
        let items = [
            ("Esquerdo", st.left, st.charging_left),
            ("Direito", st.right, st.charging_right),
            ("Estojo", st.case, st.charging_case),
        ];
        let col = w / 3.0;
        let cy = 92.0 * s;
        let r = 36.0 * s;
        for (i, (name, pct, charging)) in items.iter().enumerate() {
            let cx = col * i as f32 + col / 2.0;
            g.arc(cx, cy, r, 5.0 * s, 0.0, 360.0, 0x33FFFFFF);
            if let Some(p) = pct {
                g.arc(cx, cy, r, 5.0 * s, -90.0, 360.0 * *p as f32 / 100.0, ring_color(*pct));
            }
            match i {
                0 => g.bud(cx, cy - 3.0 * s, 0.32 * s, false),
                1 => g.bud(cx, cy - 3.0 * s, 0.32 * s, true),
                _ => g.case_icon(cx, cy, 0.8 * s),
            }
            g.text(&pct_txt(*pct, *charging), cx - col / 2.0, cy + r + 8.0 * s, col, 15.0 * s, true, 0xFFFFFFFF);
            g.text(name, cx - col / 2.0, cy + r + 30.0 * s, col, 12.0 * s, false, 0xFF94A3B8);
        }
        GdipDeleteGraphics(gp);
        let _ = EndPaint(hwnd, &ps);
    }
}

// ------------------------------------------------------------------ janela

unsafe fn show_now(hwnd: HWND) {
    unsafe {
        let s = scale();
        let (w, h) = ((360.0 * s) as i32, (200.0 * s) as i32);
        let mut area = RECT::default();
        let _ = SystemParametersInfoW(SPI_GETWORKAREA, 0, Some(&mut area as *mut _ as *mut _), Default::default());
        let x = area.right - w - (16.0 * s) as i32;
        let y = area.bottom - h - (16.0 * s) as i32;
        let rgn = CreateRoundRectRgn(0, 0, w + 1, h + 1, (48.0 * s) as i32, (48.0 * s) as i32);
        SetWindowRgn(hwnd, Some(rgn), true);
        let _ = SetWindowPos(hwnd, Some(HWND_TOPMOST), x, y, w, h, SWP_NOACTIVATE | SWP_SHOWWINDOW);
        let _ = InvalidateRect(Some(hwnd), None, true);
        SetTimer(Some(hwnd), TIMER_HIDE, 4500, None);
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
            hIcon: load_icon(),
            ..Default::default()
        };
        let tip = wide(&tip_text());
        let n = tip.len().min(127);
        nid.szTip[..n].copy_from_slice(&tip[..n]);
        let _ = Shell_NotifyIconW(msg, &nid);
    }
}

fn load_icon() -> HICON {
    unsafe {
        // ícone ao lado do exe (copiado pelo install.ps1); senão o ícone padrão
        if let Ok(exe) = std::env::current_exe() {
            let ico = exe.with_file_name("airswitch.ico");
            let p = wide(&ico.to_string_lossy());
            if let Ok(h) = LoadImageW(None, PCWSTR(p.as_ptr()), IMAGE_ICON, 32, 32, LR_LOADFROMFILE) {
                return HICON(h.0);
            }
        }
        LoadIconW(None, IDI_APPLICATION).unwrap_or_default()
    }
}

unsafe fn menu(hwnd: HWND) {
    unsafe {
        let Ok(m) = CreatePopupMenu() else { return };
        let _ = AppendMenuW(m, MF_STRING, ID_SHOW, w!("Mostrar bateria"));
        let _ = AppendMenuW(m, MF_STRING, ID_LOG, w!("Abrir registro (log)"));
        let _ = AppendMenuW(m, MF_SEPARATOR, 0, PCWSTR::null());
        let _ = AppendMenuW(m, MF_STRING, ID_QUIT, w!("Sair do AirSwitch"));
        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let _ = SetForegroundWindow(hwnd);
        let cmd = TrackPopupMenu(m, TPM_RETURNCMD | TPM_RIGHTBUTTON, pt.x, pt.y, None, hwnd, None).0 as usize;
        let _ = DestroyMenu(m);
        match cmd {
            ID_SHOW => {
                *TITLE.lock().unwrap() = "AirPods".into();
                show_now(hwnd);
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

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_PAINT => {
                paint(hwnd);
                LRESULT(0)
            }
            WM_SHOW_BALLOON => {
                show_now(hwnd);
                LRESULT(0)
            }
            WM_REFRESH_TIP => {
                tray(hwnd, NIM_MODIFY);
                LRESULT(0)
            }
            WM_TIMER if wp.0 == TIMER_HIDE => {
                let _ = KillTimer(Some(hwnd), TIMER_HIDE);
                let _ = ShowWindow(hwnd, SW_HIDE);
                LRESULT(0)
            }
            WM_LBUTTONDOWN => {
                let _ = ShowWindow(hwnd, SW_HIDE);
                LRESULT(0)
            }
            WM_TRAY => {
                match lp.0 as u32 {
                    WM_RBUTTONUP => menu(hwnd),
                    WM_LBUTTONUP => {
                        *TITLE.lock().unwrap() = "AirPods".into();
                        show_now(hwnd);
                    }
                    _ => {}
                }
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wp, lp),
        }
    }
}

/// Cria a janela e o ícone da bandeja e roda o laço de mensagens (thread principal).
pub fn run() -> windows::core::Result<()> {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        SCALE_BITS.store((GetDpiForSystem() as f32 / 96.0).to_bits(), Ordering::Relaxed);

        let mut token = 0usize;
        let input = GdiplusStartupInput { GdiplusVersion: 1, ..Default::default() };
        GdiplusStartup(&mut token, &input, std::ptr::null_mut());

        let hinst: HINSTANCE = GetModuleHandleW(PCWSTR::null())?.into();
        let class = w!("AirSwitchBalloon");
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(wndproc),
            hInstance: hinst,
            lpszClassName: class,
            hCursor: LoadCursorW(None, IDC_HAND).unwrap_or_default(),
            ..Default::default()
        };
        RegisterClassExW(&wc);
        let hwnd = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_LAYERED | WS_EX_NOACTIVATE,
            class,
            w!("AirSwitch"),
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
        let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), 245, LWA_ALPHA);
        HWND_RAW.store(hwnd.0 as isize, Ordering::Relaxed);
        tray(hwnd, NIM_ADD);

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        Ok(())
    }
}
