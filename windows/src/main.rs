//! airswitch — agente do Windows.
//!
//! Comandos:
//!   airswitch list                 lista as saídas de áudio Bluetooth
//!   airswitch connect [nome]       conecta (só música/A2DP) e mede o tempo
//!   airswitch disconnect [nome]    desconecta
//!   airswitch agent [nome]         modo automático (padrão do nome: "AirPods")
//!
//! Modo agente:
//!   * detecta quando um app começa a tocar (sessões de mídia do Windows);
//!   * se o fone não está aqui: pausa, avisa a rede ("CLAIM"), conecta, retoma;
//!   * quando outro aparelho manda "CLAIM", solta o fone na hora;
//!   * HTTP na porta 47801 para o iPhone (Atalhos): GET /release, GET /status.
//!
//! Técnica de conexão: KSPROPERTY_ONESHOT_RECONNECT / DISCONNECT (KSPROPSETID_BtAudio)
//! enviado ao filtro de kernel streaming do driver Bluetooth via IKsControl.

#[cfg(not(windows))]
fn main() {
    eprintln!("airswitch só roda no Windows.");
}

#[cfg(windows)]
fn main() {
    if let Err(e) = airswitch::win::run() {
        eprintln!("Erro: {e}");
        std::process::exit(1);
    }
}

