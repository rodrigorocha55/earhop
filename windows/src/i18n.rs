//! Idioma da interface: português quando o Windows está em português; inglês nos demais casos.
//! Uso: `tr("Texto em português", "English text")`.

use std::sync::OnceLock;

static PT: OnceLock<bool> = OnceLock::new();

#[cfg(windows)]
fn detect() -> bool {
    // LANGID: os 10 bits baixos são o idioma principal; 0x16 = português
    let id = unsafe { windows::Win32::Globalization::GetUserDefaultUILanguage() };
    id & 0x3FF == 0x16
}

#[cfg(not(windows))]
fn detect() -> bool {
    std::env::var("LANG").map(|l| l.starts_with("pt")).unwrap_or(false)
}

pub fn is_pt() -> bool {
    *PT.get_or_init(detect)
}

pub fn tr(pt: &'static str, en: &'static str) -> &'static str {
    if is_pt() { pt } else { en }
}
