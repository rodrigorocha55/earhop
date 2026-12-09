//! Agente em segundo plano: sem janela de console, log em
//! %LOCALAPPDATA%\airswitch\agent.log. É este que vai na inicialização do Windows.
#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(not(windows))]
fn main() {}

#[cfg(windows)]
fn main() {
    use airswitch::win;
    let base = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| ".".into());
    let log = std::path::Path::new(&base).join("airswitch").join("agent.log");
    // mantém o log pequeno: recomeça se passar de 1 MB
    if std::fs::metadata(&log).map(|m| m.len() > 1_000_000).unwrap_or(false) {
        let _ = std::fs::remove_file(&log);
    }
    win::log_to_file(&log);
    win::com_init();
    let needle = std::env::args().nth(1).unwrap_or_else(|| "AirPods".into());
    if let Err(e) = win::agent(needle) {
        win::log_line(&format!("agente parou: {e}"));
    }
}
