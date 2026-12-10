//! airswitch — biblioteca compartilhada pelo comando de linha (airswitch.exe)
//! e pelo agente em segundo plano (airswitch-agent.exe).

pub mod ble;
pub mod group;
pub mod i18n;
#[cfg(windows)]
pub mod ui;

#[cfg(windows)]
pub mod win {
    use std::collections::{HashMap, HashSet};
    use std::io::{Read, Write};
    use std::net::{TcpListener, UdpSocket};
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::Arc;
    use std::thread;
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

    use windows::core::{Interface, Result, PCWSTR, PWSTR};
    use windows::Media::Control::{
        GlobalSystemMediaTransportControlsSessionManager as MediaManager,
        GlobalSystemMediaTransportControlsSessionPlaybackStatus as PlaybackStatus,
    };
    use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
    use windows::Win32::Media::Audio::*;
    use windows::Win32::Media::KernelStreaming::*;
    use windows::Win32::System::Com::StructuredStorage::PropVariantToStringAlloc;
    use windows::Win32::System::Com::*;

    /// O fone está conectado a este PC? (atualizado pelo agente; lido pela bandeja)
    pub static FONE_AQUI: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

    /// Aparelhos vistos na rede (nome → tipo, visto por último) e o último evento de troca.
    pub struct Peer {
        pub kind: String, // "pc", "tab", "phone"
        pub seen: Instant,
    }
    pub struct Status {
        pub peers: std::collections::BTreeMap<String, Peer>,
        pub last_event: Option<(String, Instant)>, // ex.: ("do iPhone", quando)
        pub last_released_by: Option<(String, Instant)>,
    }
    pub static STATUS: std::sync::Mutex<Status> = std::sync::Mutex::new(Status {
        peers: std::collections::BTreeMap::new(),
        last_event: None,
        last_released_by: None,
    });

    /// Troca automática ligada? (persistida em %LOCALAPPDATA%\airswitch\config.txt)
    pub static AUTO: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
    static NEEDLE: std::sync::OnceLock<String> = std::sync::OnceLock::new();

    fn config_path() -> std::path::PathBuf {
        let base = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| ".".into());
        std::path::Path::new(&base).join("airswitch").join("config.txt")
    }

    /// config.txt: uma linha `chave=valor` por opção (auto, group).
    fn read_config() -> std::collections::BTreeMap<String, String> {
        std::fs::read_to_string(config_path())
            .unwrap_or_default()
            .lines()
            .filter_map(|l| l.split_once('=').map(|(k, v)| (k.trim().to_string(), v.trim().to_string())))
            .collect()
    }

    fn save_config(key: &str, value: &str) {
        let mut c = read_config();
        c.insert(key.into(), value.into());
        let p = config_path();
        if let Some(d) = p.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let text: String = c.iter().map(|(k, v)| format!("{k}={v}\n")).collect();
        let _ = std::fs::write(p, text);
    }

    /// Código do grupo (12 dígitos). Só aparelhos com o mesmo código obedecem uns aos outros.
    static GROUP: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

    pub fn load_config() {
        let c = read_config();
        AUTO.store(c.get("auto").map(|v| v != "off").unwrap_or(true), Ordering::Relaxed);
        let code = match c.get("group").and_then(|g| crate::group::normalize(g)) {
            Some(g) => g,
            None => {
                let g = crate::group::new_code();
                save_config("group", &g);
                log_line(&format!("código do grupo criado: {}", crate::group::pretty(&g)));
                g
            }
        };
        *GROUP.lock().unwrap() = code;
    }

    /// Os 12 dígitos do código do grupo (carrega da configuração na primeira vez).
    pub fn group_code() -> String {
        let g = GROUP.lock().unwrap().clone();
        if !g.is_empty() {
            return g;
        }
        load_config();
        GROUP.lock().unwrap().clone()
    }

    /// Troca o código do grupo. Devolve false se não tiver 12 dígitos.
    pub fn set_group(code: &str) -> bool {
        let Some(g) = crate::group::normalize(code) else { return false };
        save_config("group", &g);
        log_line(&format!("código do grupo alterado para {}", crate::group::pretty(&g)));
        *GROUP.lock().unwrap() = g;
        true
    }

    /// Nome (ou parte do nome) do fone controlado. Padrão: "AirPods".
    pub fn headset() -> String {
        read_config().get("headset").filter(|h| !h.is_empty()).cloned().unwrap_or_else(|| "AirPods".into())
    }

    pub fn set_headset(name: &str) {
        save_config("headset", name.trim());
        log_line(&format!("fone escolhido: {}", name.trim()));
    }

    /// Fones de ouvido Bluetooth pareados com este PC (para o menu "Fone").
    /// O Windows chama a saída de "Fones de ouvido (Nome do fone)": fica só o nome entre parênteses.
    pub fn headset_choices() -> Vec<String> {
        let mut v: Vec<String> = list_bt()
            .unwrap_or_default()
            .into_iter()
            .filter(|e| matches!(e.profile, Profile::Music))
            .map(|e| match (e.name.rfind('('), e.name.rfind(')')) {
                (Some(a), Some(b)) if b > a + 1 => e.name[a + 1..b].trim().to_string(),
                _ => e.name.clone(),
            })
            .collect();
        v.sort();
        v.dedup();
        v
    }

    /// Endereço para colocar no atalho do iPhone.
    pub fn iphone_url() -> String {
        format!("http://{}:{HTTP_PORT}/release?k={}", local_ip(), group_code())
    }

    /// Opção liga/desliga salva na configuração (ex.: avisos).
    pub fn flag(key: &str, default: bool) -> bool {
        read_config().get(key).map(|v| v != "off").unwrap_or(default)
    }

    pub fn set_flag(key: &str, on: bool) {
        save_config(key, if on { "on" } else { "off" });
        log_line(&format!("{key} {}", if on { "ligado" } else { "desligado" }));
    }

    pub fn set_auto(on: bool) {
        AUTO.store(on, Ordering::Relaxed);
        save_config("auto", if on { "on" } else { "off" });
        log_line(&format!("troca automática {}", if on { "ligada" } else { "desligada" }));
    }

    pub fn display_name(name: &str, kind: &str) -> String {
        match kind {
            "phone" if name.eq_ignore_ascii_case("iphone") => "iPhone".into(),
            _ => name.to_string(),
        }
    }

    fn note_peer(name: &str, kind: &str) {
        if let Ok(mut st) = STATUS.lock() {
            st.peers.insert(name.to_string(), Peer { kind: kind.to_string(), seen: Instant::now() });
        }
    }

    fn note_event(text: String) {
        if let Ok(mut st) = STATUS.lock() {
            st.last_event = Some((text, Instant::now()));
        }
    }

    /// Ações da bandeja (rodam em outra thread).
    pub fn manual_claim() {
        let Some(n) = NEEDLE.get().cloned() else { return };
        thread::spawn(move || {
            com_init();
            let t = Instant::now();
            broadcast(&format!("CLAIM {}", host_name()));
            connect(&n);
            if wait_connected(&n, Duration::from_secs(20)).is_some() {
                note_event(format!("{} {:.1} s", crate::i18n::tr("Conectado manualmente em", "Connected manually in"), t.elapsed().as_secs_f32()));
                FONE_AQUI.store(true, Ordering::Relaxed);
                if let Some(f) = ON_CONNECTED.get() {
                    f("");
                }
            }
        });
    }

    pub fn manual_release() {
        let Some(n) = NEEDLE.get().cloned() else { return };
        thread::spawn(move || {
            com_init();
            release(&n, crate::i18n::tr("desconexão manual", "manual disconnect"));
        });
    }

    /// Gancho para a interface: chamado com um título quando o fone chega a este PC.
    pub static ON_CONNECTED: std::sync::OnceLock<fn(&str)> = std::sync::OnceLock::new();

    const UDP_PORT: u16 = 47800;
    const HTTP_PORT: u16 = 47801;

    // ------------------------------------------------------------------ log

    fn ts() -> String {
        let ms = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis();
        // hora local aproximada (UTC-3, Brasil) só para leitura do log
        let s = (ms / 1000) as i64 - 3 * 3600;
        format!("{:02}:{:02}:{:02}.{:03}", (s / 3600).rem_euclid(24), (s / 60) % 60, s % 60, ms % 1000)
    }

    static LOG_FILE: std::sync::Mutex<Option<std::fs::File>> = std::sync::Mutex::new(None);

    /// Grava o log também em arquivo (usado pelo agente em segundo plano).
    pub fn log_to_file(path: &std::path::Path) {
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
            *LOG_FILE.lock().unwrap() = Some(f);
        }
    }

    pub fn log_line(msg: &str) {
        emit(format!("[{}] {}", ts(), msg));
    }

    fn emit(line: String) {
        println!("{line}");
        if let Some(f) = LOG_FILE.lock().unwrap().as_mut() {
            let _ = writeln!(f, "{line}");
        }
    }

    macro_rules! log {
        ($($a:tt)*) => { emit(format!("[{}] {}", ts(), format!($($a)*))) };
    }

    // ------------------------------------------------------- Bluetooth/áudio

    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    enum Profile {
        Music,   // BTHENUM (A2DP)
        Headset, // BTHHFENUM (viva-voz)
    }

    struct BtEndpoint {
        name: String,
        state: DEVICE_STATE,
        profile: Profile,
        filter_id: String,
        ks: IKsControl,
    }

    pub fn com_init() {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
    }

    fn take_pwstr(p: PWSTR) -> String {
        unsafe {
            let s = p.to_string().unwrap_or_default();
            CoTaskMemFree(Some(p.0 as *const _));
            s
        }
    }

    fn friendly_name(dev: &IMMDevice) -> String {
        unsafe {
            dev.OpenPropertyStore(STGM_READ)
                .and_then(|store| store.GetValue(&PKEY_Device_FriendlyName))
                .and_then(|v| PropVariantToStringAlloc(&v))
                .map(take_pwstr)
                .unwrap_or_else(|_| "(sem nome)".into())
        }
    }

    fn bt_filters(enumerator: &IMMDeviceEnumerator, dev: &IMMDevice) -> Vec<(String, Profile, IKsControl)> {
        let mut out = Vec::new();
        unsafe {
            let Ok(topo) = dev.Activate::<IDeviceTopology>(CLSCTX_ALL, None) else { return out };
            for i in 0..topo.GetConnectorCount().unwrap_or(0) {
                let Ok(conn) = topo.GetConnector(i) else { continue };
                let Ok(other) = conn.GetConnectedTo() else { continue };
                let Ok(part) = other.cast::<IPart>() else { continue };
                let Ok(ftopo) = part.GetTopologyObject() else { continue };
                let Ok(fid) = ftopo.GetDeviceId().map(take_pwstr) else { continue };
                let low = fid.to_ascii_lowercase();
                let profile = if low.contains("bthhfenum") {
                    Profile::Headset
                } else if low.contains("bthenum") {
                    Profile::Music
                } else {
                    continue;
                };
                let wide: Vec<u16> = fid.encode_utf16().chain(Some(0)).collect();
                let Ok(fdev) = enumerator.GetDevice(PCWSTR(wide.as_ptr())) else { continue };
                if let Ok(ks) = fdev.Activate::<IKsControl>(CLSCTX_ALL, None) {
                    out.push((fid, profile, ks));
                }
            }
        }
        out
    }

    fn list_bt() -> Result<Vec<BtEndpoint>> {
        let mut v = Vec::new();
        unsafe {
            let enumerator: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
            let coll = enumerator.EnumAudioEndpoints(
                eAll,
                DEVICE_STATE(DEVICE_STATE_ACTIVE.0 | DEVICE_STATE_UNPLUGGED.0),
            )?;
            for i in 0..coll.GetCount()? {
                let dev = coll.Item(i)?;
                let state = dev.GetState().unwrap_or(DEVICE_STATE(0));
                let name = friendly_name(&dev);
                for (filter_id, profile, ks) in bt_filters(&enumerator, &dev) {
                    v.push(BtEndpoint { name: name.clone(), state, profile, filter_id, ks });
                }
            }
        }
        Ok(v)
    }

    fn matching(needle: &str) -> Vec<BtEndpoint> {
        let n = needle.to_lowercase();
        list_bt()
            .unwrap_or_default()
            .into_iter()
            .filter(|e| e.name.to_lowercase().contains(&n))
            .collect()
    }

    fn send(ks: &IKsControl, prop: KSPROPERTY_BTAUDIO) -> Result<()> {
        let mut id = KSIDENTIFIER::default();
        id.Anonymous.Anonymous = KSIDENTIFIER_0_0 {
            Set: KSPROPSETID_BtAudio,
            Id: prop.0 as u32,
            Flags: KSPROPERTY_TYPE_GET,
        };
        let mut returned = 0u32;
        unsafe {
            ks.KsProperty(&id, std::mem::size_of::<KSIDENTIFIER>() as u32, std::ptr::null_mut(), 0, &mut returned)
        }
    }

    /// O fone está conectado aqui (saída de música ativa)?
    fn is_connected(needle: &str) -> bool {
        matching(needle)
            .iter()
            .any(|e| e.profile == Profile::Music && e.state == DEVICE_STATE_ACTIVE)
    }

    /// Conecta música e viva-voz. (Teste mostrou que só a música, sozinha,
    /// não conecta no driver Bluetooth do Windows — o pedido precisa ir aos dois.)
    fn connect(needle: &str) -> bool {
        let eps = matching(needle);
        let mut seen = HashSet::new();
        let mut ok = false;
        // mesma ordem do protótipo que funcionou: música, depois viva-voz
        for want in [Profile::Music, Profile::Headset] {
            for e in eps.iter().filter(|e| e.profile == want) {
                if seen.insert(e.filter_id.clone()) {
                    match send(&e.ks, KSPROPERTY_ONESHOT_RECONNECT) {
                        Ok(()) => ok = true,
                        Err(err) => log!("falha ao conectar {:?}: {err}", e.profile),
                    }
                }
            }
        }
        ok
    }

    /// Estado de cada perfil: (música ativa, viva-voz ativo)
    fn profile_states(needle: &str) -> (bool, bool) {
        let eps = matching(needle);
        let on = |p| eps.iter().any(|e: &BtEndpoint| e.profile == p && e.state == DEVICE_STATE_ACTIVE);
        (on(Profile::Music), on(Profile::Headset))
    }

    fn disconnect(needle: &str) {
        let mut seen = HashSet::new();
        for e in matching(needle) {
            if seen.insert(e.filter_id.clone()) {
                if let Err(err) = send(&e.ks, KSPROPERTY_ONESHOT_DISCONNECT) {
                    log!("falha ao desconectar {}: {err}", e.name);
                }
            }
        }
    }

    /// Espera a música ficar ativa, registrando quando cada perfil liga.
    /// (Sem reenvio: reenviar no meio da conexão a reinicia e atrasa tudo.)
    fn wait_connected(needle: &str, limit: Duration) -> Option<Duration> {
        let t = Instant::now();
        let mut hs_seen = false;
        while t.elapsed() < limit {
            let (music, hs) = profile_states(needle);
            if hs && !hs_seen {
                hs_seen = true;
                log!("  viva-voz ativo em {} ms", t.elapsed().as_millis());
            }
            if music {
                log!("  música ativa em {} ms", t.elapsed().as_millis());
                return Some(t.elapsed());
            }
            thread::sleep(Duration::from_millis(250));
        }
        let (music, hs) = profile_states(needle);
        log!("  tempo esgotado: música={music} viva-voz={hs}");
        None
    }

    // ---------------------------------------------------------------- rede

    fn host_name() -> String {
        std::env::var("COMPUTERNAME").unwrap_or_else(|_| "windows".into())
    }

    /// IP desta máquina na rede local (o sistema escolhe a interface de saída).
    fn local_ip() -> String {
        UdpSocket::bind("0.0.0.0:0")
            .and_then(|s| s.connect("8.8.8.8:80").map(|_| s))
            .and_then(|s| s.local_addr())
            .map(|a| a.ip().to_string())
            .unwrap_or_else(|_| "?".into())
    }

    fn broadcast(msg: &str) {
        if let Ok(sock) = UdpSocket::bind("0.0.0.0:0") {
            let _ = sock.set_broadcast(true);
            let signed = crate::group::sign(&group_code(), msg);
            let _ = sock.send_to(signed.as_bytes(), ("255.255.255.255", UDP_PORT));
        }
    }

    /// Momento (ms desde o início) do último "pegar o fone" deste PC —
    /// evita soltar o fone logo depois de pegá-lo por causa de mensagens atrasadas.
    struct Shared {
        start: Instant,
        last_claim_ms: AtomicU64,
    }

    /// Pausa tudo que estiver tocando neste PC (antes de soltar o fone,
    /// para o som não sair pelos alto-falantes).
    fn pause_all() -> usize {
        let Ok(mgr) = MediaManager::RequestAsync().and_then(|op| op.join()) else { return 0 };
        let Ok(sessions) = mgr.GetSessions() else { return 0 };
        let mut n = 0;
        for s in &sessions {
            let playing = s
                .GetPlaybackInfo()
                .and_then(|i| i.PlaybackStatus())
                .map(|st| st == PlaybackStatus::Playing)
                .unwrap_or(false);
            if playing && s.TryPauseAsync().and_then(|op| op.join()).unwrap_or(false) {
                n += 1;
            }
        }
        n
    }

    fn release(needle: &str, why: &str) {
        let t = Instant::now();
        if is_connected(needle) {
            let paused = pause_all();
            if paused > 0 {
                log!("reprodução pausada em {paused} app(s)");
            }
            disconnect(needle);
            broadcast(&format!("RELEASED {}", host_name()));
            note_event(format!("{} {why}", crate::i18n::tr("Transferido para", "Moved to")));
            log!("fone desconectado ({why}) — comando em {} ms", t.elapsed().as_millis());
        } else {
            log!("pedido de desconexão ({why}), mas o fone não está conectado a este computador");
        }
    }

    fn udp_listener(needle: String, me: String, shared: Arc<Shared>) {
        com_init();
        let sock = match UdpSocket::bind(("0.0.0.0", UDP_PORT)) {
            Ok(s) => s,
            Err(e) => return log!("UDP {UDP_PORT} indisponível: {e}"),
        };
        let mut buf = [0u8; 512];
        let mut verifier = crate::group::Verifier::new();
        let mut warned: HashSet<(std::net::IpAddr, u8)> = HashSet::new();
        loop {
            let Ok((n, from)) = sock.recv_from(&mut buf) else { continue };
            let raw = String::from_utf8_lossy(&buf[..n]).to_string();
            let msg = match verifier.check(&group_code(), &raw) {
                Ok(m) => m,
                Err(e) => {
                    use crate::group::Reject;
                    let (kind, text) = match e {
                        Reject::Format => (0, "dispositivo com versão anterior do EarHop (sem código do grupo)".to_string()),
                        Reject::WrongGroup => (1, "mensagem de outro grupo (código diferente)".to_string()),
                        Reject::Clock(d) => (2, format!("diferença de {d} s no relógio; verifique a data e a hora dos dispositivos")),
                        Reject::Repeated => continue,
                    };
                    if warned.insert((from.ip(), kind)) {
                        log!("mensagem de {} ignorada: {text}", from.ip());
                    }
                    continue;
                }
            };
            let mut parts = msg.splitn(2, ' ');
            let (cmd, rest) = (parts.next().unwrap_or(""), parts.next().unwrap_or("").trim());
            match cmd {
                "HELLO" => {
                    // HELLO <tipo> <nome>
                    let mut p = rest.splitn(2, ' ');
                    let (kind, name) = (p.next().unwrap_or(""), p.next().unwrap_or("").trim());
                    if !name.is_empty() && name != me {
                        note_peer(name, kind);
                    }
                }
                "RELEASED" if rest != me => {
                    if let Ok(mut st) = STATUS.lock() {
                        st.last_released_by = Some((rest.to_string(), Instant::now()));
                    }
                }
                "CLAIM" if rest != me => {
                    let who = rest;
                    if who.eq_ignore_ascii_case("iphone") {
                        note_peer("iPhone", "phone");
                    }
                    let since = shared.start.elapsed().as_millis() as u64 - shared.last_claim_ms.load(Ordering::Relaxed);
                    if since < 1500 {
                        log!("pedido de {who} ignorado: o fone acabou de ser conectado a este computador");
                        continue;
                    }
                    let _ = from;
                    release(&needle, who);
                }
                _ => {}
            }
        }
    }

    /// Anuncia este PC na rede a cada 10 s (a bandeja dos outros mostra quem está online).
    fn hello_loop(me: String) {
        loop {
            broadcast(&format!("HELLO pc {me}"));
            thread::sleep(Duration::from_secs(10));
        }
    }

    fn http_listener(needle: String, me: String, shared: Arc<Shared>) {
        com_init();
        let srv = match TcpListener::bind(("0.0.0.0", HTTP_PORT)) {
            Ok(s) => s,
            Err(e) => return log!("HTTP {HTTP_PORT} indisponível: {e}"),
        };
        for stream in srv.incoming().flatten() {
            let mut s = stream;
            let _ = s.set_read_timeout(Some(Duration::from_secs(2)));
            let mut buf = [0u8; 1024];
            let n = s.read(&mut buf).unwrap_or(0);
            let req = String::from_utf8_lossy(&buf[..n]);
            let path = req.split_whitespace().nth(1).unwrap_or("/");
            let allowed = crate::group::url_ok(&group_code(), path);
            if !allowed && path != "/" {
                log!("pedido HTTP recusado ({}): código do grupo ausente ou errado", s.peer_addr().map(|a| a.ip().to_string()).unwrap_or_default());
            }
            let body = match path {
                _ if !allowed => "EarHop: codigo do grupo ausente ou errado. Use /release?k=<codigo>".to_string(),
                p if p.starts_with("/release") => {
                    // o iPhone vai pegar o fone: todos soltam
                    broadcast("CLAIM iphone");
                    let _ = &shared;
                    note_peer("iPhone", "phone");
                    release(&needle, "iPhone");
                    "ok".to_string()
                }
                p if p.starts_with("/status") => {
                    format!("{me}: fone {}", if is_connected(&needle) { "aqui" } else { "fora" })
                }
                _ => "airswitch: use /release ou /status".to_string(),
            };
            let resp = format!(
                "HTTP/1.1 {}\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                if allowed { "200 OK" } else { "403 Forbidden" },
                body.len(),
                body
            );
            let _ = s.write_all(resp.as_bytes());
        }
    }

    // --------------------------------------------------------------- mídia

    /// Pega o fone para este PC: pausa, avisa, conecta, espera, retoma.
    fn claim(needle: &str, me: &str, mgr: &MediaManager, app: &str, shared: &Shared) {
        let t0 = Instant::now();
        shared.last_claim_ms.store(shared.start.elapsed().as_millis() as u64, Ordering::Relaxed);

        // 1) pausa o app que começou a tocar (para não perder o começo)
        let session = mgr
            .GetSessions()
            .ok()
            .and_then(|v| v.into_iter().find(|s| s.SourceAppUserModelId().map(|h| h.to_string_lossy() == app).unwrap_or(false)));
        if let Some(s) = &session {
            let _ = s.TryPauseAsync().and_then(|op| op.join());
        }
        let t_pause = t0.elapsed();

        // 2) avisa a rede para soltarem o fone
        broadcast(&format!("CLAIM {me}"));

        // 3) conecta
        connect(needle);
        let t_cmd = t0.elapsed();

        // 4) espera conectar e retoma
        match wait_connected(needle, Duration::from_secs(20)) {
            Some(_) => {
                thread::sleep(Duration::from_millis(250)); // Windows troca a saída padrão
                if let Some(s) = &session {
                    let _ = s.TryPlayAsync().and_then(|op| op.join());
                }
                let src = STATUS
                    .lock()
                    .ok()
                    .and_then(|st| st.last_released_by.clone())
                    .filter(|(_, at)| at.elapsed() < Duration::from_secs(25))
                    .map(|(n, _)| n);
                let took = t0.elapsed().as_secs_f32();
                note_event(match &src {
                    Some(n) if crate::i18n::is_pt() => format!("Recebido de {n} em {took:.1} s"),
                    Some(n) => format!("Received from {n} in {took:.1} s"),
                    None => format!("{} {took:.1} s", crate::i18n::tr("Conectado em", "Connected in")),
                });
                if let Some(f) = ON_CONNECTED.get() {
                    f(crate::i18n::tr("Fone conectado a este computador", "Headphones connected to this PC"));
                }
                log!(
                    "fone conectado em {} ms  (pausa {} ms, comando {} ms)  app={app}",
                    t0.elapsed().as_millis(),
                    t_pause.as_millis(),
                    t_cmd.as_millis()
                );
            }
            None => {
                log!("o fone não conectou em 20 s; a reprodução foi retomada");
                if let Some(s) = &session {
                    let _ = s.TryPlayAsync().and_then(|op| op.join());
                }
            }
        }
    }

    fn snapshot(mgr: &MediaManager) -> HashMap<String, PlaybackStatus> {
        let mut m = HashMap::new();
        if let Ok(ss) = mgr.GetSessions() {
            for s in &ss {
                if let (Ok(a), Ok(st)) = (
                    s.SourceAppUserModelId().map(|h| h.to_string_lossy()),
                    s.GetPlaybackInfo().and_then(|i| i.PlaybackStatus()),
                ) {
                    m.insert(a, st);
                }
            }
        }
        m
    }

    pub fn agent(needle: String) -> Result<()> {
        let me = host_name();
        let shared = Arc::new(Shared { start: Instant::now(), last_claim_ms: AtomicU64::new(0) });
        let _ = NEEDLE.set(needle.clone());
        load_config();
        {
            let m = me.clone();
            thread::spawn(move || hello_loop(m));
        }

        {
            let (n, m, s) = (needle.clone(), me.clone(), shared.clone());
            thread::spawn(move || udp_listener(n, m, s));
        }
        {
            let (n, m, s) = (needle.clone(), me.clone(), shared.clone());
            thread::spawn(move || http_listener(n, m, s));
        }

        let mgr = MediaManager::RequestAsync()?.join()?;
        log!("serviço iniciado em {me} — fone \"{needle}\" — UDP {UDP_PORT}, HTTP {HTTP_PORT}");
        log!("fone {}", if is_connected(&needle) { "conectado a este computador" } else { "conectado a outro dispositivo" });
        log!("código do grupo: {}", crate::group::pretty(&group_code()));
        log!("endereço para o iPhone: {}", iphone_url());

        let mut last: HashMap<String, PlaybackStatus> = snapshot(&mgr);
        let mut cooldown_until = Instant::now();
        let mut was_here = is_connected(&needle);
        FONE_AQUI.store(was_here, Ordering::Relaxed);
        let mut last_check = Instant::now();
        loop {
            thread::sleep(Duration::from_millis(150));

            // fone saiu sem aviso (ex.: puxado pela Central de Controle do iPhone):
            // pausa para o som não ir para os alto-falantes
            if last_check.elapsed() > Duration::from_millis(600) {
                last_check = Instant::now();
                let here = is_connected(&needle);
                if here != was_here {
                    FONE_AQUI.store(here, Ordering::Relaxed);
                    if let Some(f) = ON_CONNECTED.get() {
                        f(""); // só atualiza a bandeja
                    }
                }
                if was_here && !here {
                    let n = pause_all();
                    log!("o fone foi desconectado deste computador — reprodução pausada em {n} app(s)");
                    last = snapshot(&mgr);
                }
                was_here = here;
            }

            let Ok(sessions) = mgr.GetSessions() else { continue };
            let mut now: HashMap<String, PlaybackStatus> = HashMap::new();
            let mut started: Option<String> = None;
            for s in &sessions {
                let Ok(app) = s.SourceAppUserModelId().map(|h| h.to_string_lossy()) else { continue };
                let Ok(st) = s.GetPlaybackInfo().and_then(|i| i.PlaybackStatus()) else { continue };
                let was = last.get(&app).copied();
                if st == PlaybackStatus::Playing && was != Some(PlaybackStatus::Playing) {
                    started = Some(app.clone());
                }
                now.insert(app, st);
            }
            last = now;

            if let Some(app) = started {
                if Instant::now() < cooldown_until {
                    continue; // é o nosso próprio "retomar"
                }
                if is_connected(&needle) {
                    continue; // fone já está aqui
                }
                if !AUTO.load(Ordering::Relaxed) {
                    continue; // troca automática desligada
                }
                log!("reprodução iniciada em {app}");
                claim(&needle, &me, &mgr, &app, &shared);
                cooldown_until = Instant::now() + Duration::from_secs(2);
                // re-lê o estado depois do nosso pause/play
                last = snapshot(&mgr);
            }
        }
    }

    // ----------------------------------------------------------------- CLI

    fn state_str(s: DEVICE_STATE) -> &'static str {
        if s == DEVICE_STATE_ACTIVE {
            "conectado"
        } else if s == DEVICE_STATE_UNPLUGGED {
            "desconectado"
        } else {
            "?"
        }
    }

    pub fn run() -> Result<()> {
        com_init();
        let args: Vec<String> = std::env::args().skip(1).collect();
        let cmd = args.first().map(String::as_str).unwrap_or("agent");
        let needle = args.get(1).cloned().unwrap_or_else(|| "AirPods".into());

        match cmd {
            "list" => {
                let eps = list_bt()?;
                if eps.is_empty() {
                    println!("Nenhuma saída de áudio Bluetooth encontrada.");
                }
                for e in &eps {
                    println!("[{}] {:?} {}\n    filtro: {}", state_str(e.state), e.profile, e.name, e.filter_id);
                }
            }
            "connect" => {
                let t = Instant::now();
                broadcast(&format!("CLAIM {}", host_name()));
                if connect(&needle) {
                    match wait_connected(&needle, Duration::from_secs(20)) {
                        Some(_) => println!("Conectado em {} ms", t.elapsed().as_millis()),
                        None => println!("Comando enviado, mas não conectou em 20 s"),
                    }
                } else {
                    println!("Nenhum dispositivo com \"{needle}\". Rode `airswitch list`.");
                }
            }
            "disconnect" => {
                let t = Instant::now();
                disconnect(&needle);
                println!("Comando de desconectar enviado em {} ms", t.elapsed().as_millis());
            }
            "agent" => agent(needle)?,
            _ => println!("Uso: airswitch [agent | list | connect [nome] | disconnect [nome]]"),
        }
        Ok(())
    }
}
