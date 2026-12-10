//! Agente em segundo plano: sem janela de console, ícone na bandeja, balão de bateria,
//! log em %LOCALAPPDATA%\airswitch\agent.log. É este que vai na inicialização do Windows.
#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(not(windows))]
fn main() {}

#[cfg(windows)]
fn main() {
    use airswitch::{ble, ui, win};
    if ui::already_running() {
        return;
    }
    let base = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| ".".into());
    let log = std::path::Path::new(&base).join("airswitch").join("agent.log");
    if std::fs::metadata(&log).map(|m| m.len() > 1_000_000).unwrap_or(false) {
        let _ = std::fs::remove_file(&log);
    }
    win::log_to_file(&log);
    win::com_init();

    // fone chegou / mudou de lugar → balão ou só atualiza a bandeja
    let _ = win::ON_CONNECTED.set(|title: &str| {
        if title.is_empty() {
            ui::refresh_tip();
        } else {
            if win::flag("notice_connect", true) {
                ui::show_balloon(title);
            }
            ui::refresh_tip();
        }
    });

    // leitura da bateria por BLE
    if let Err(e) = ble::start(|_st, appeared| {
        ui::refresh_tip();
        if appeared && win::flag("notice_case", true) {
            ui::show_balloon(airswitch::i18n::tr("AirPods detectados", "AirPods nearby"));
        }
    }) {
        win::log_line(&format!("BLE indisponível: {e}"));
    }

    // agente (rede, mídia, Bluetooth) em outra thread
    let needle = win::headset();
    std::thread::spawn(move || {
        win::com_init();
        if let Err(e) = win::agent(needle) {
            win::log_line(&format!("serviço interrompido: {e}"));
        }
    });

    // interface na thread principal
    if let Err(e) = ui::run() {
        win::log_line(&format!("interface interrompida: {e}"));
    }
}
