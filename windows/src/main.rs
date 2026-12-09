//! airswitch — protótipo: conecta/desconecta fones Bluetooth (ex.: AirPods) no Windows.
//!
//! Uso:
//!   airswitch list                 lista as saídas de áudio Bluetooth
//!   airswitch connect [nome]       conecta (padrão: "AirPods")
//!   airswitch disconnect [nome]    desconecta (padrão: "AirPods")
//!
//! Técnica: para cada endpoint de áudio, segue a topologia até o filtro de
//! kernel streaming do driver Bluetooth e envia KSPROPERTY_ONESHOT_RECONNECT /
//! KSPROPERTY_ONESHOT_DISCONNECT (KSPROPSETID_BtAudio) via IKsControl —
//! o mesmo que o Windows faz ao clicar em "Conectar" nas Configurações.

#[cfg(not(windows))]
fn main() {
    eprintln!("airswitch só roda no Windows.");
}

#[cfg(windows)]
fn main() {
    if let Err(e) = win::run() {
        eprintln!("Erro: {e}");
        std::process::exit(1);
    }
}

#[cfg(windows)]
mod win {
    use std::collections::HashSet;
    use windows::core::{Interface, Result, PCWSTR, PWSTR};
    use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
    use windows::Win32::Media::Audio::*;
    use windows::Win32::Media::KernelStreaming::*;
    use windows::Win32::System::Com::StructuredStorage::PropVariantToStringAlloc;
    use windows::Win32::System::Com::*;

    struct BtEndpoint {
        name: String,
        state: DEVICE_STATE,
        filter_id: String,
        ks: IKsControl,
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

    /// Encontra os filtros KS Bluetooth ligados a um endpoint de áudio.
    fn bt_filters(
        enumerator: &IMMDeviceEnumerator,
        dev: &IMMDevice,
    ) -> Vec<(String, IKsControl)> {
        let mut out = Vec::new();
        unsafe {
            let Ok(topo) = dev.Activate::<IDeviceTopology>(CLSCTX_ALL, None) else {
                return out;
            };
            let count = topo.GetConnectorCount().unwrap_or(0);
            for i in 0..count {
                let Ok(conn) = topo.GetConnector(i) else { continue };
                let Ok(other) = conn.GetConnectedTo() else { continue };
                let Ok(part) = other.cast::<IPart>() else { continue };
                let Ok(ftopo) = part.GetTopologyObject() else { continue };
                let Ok(fid) = ftopo.GetDeviceId().map(take_pwstr) else { continue };
                // Filtros de áudio Bluetooth: BTHENUM (A2DP) ou BTHHFENUM (viva-voz).
                if !fid.to_ascii_lowercase().contains("bth") {
                    continue;
                }
                let wide: Vec<u16> = fid.encode_utf16().chain(Some(0)).collect();
                let Ok(fdev) = enumerator.GetDevice(PCWSTR(wide.as_ptr())) else { continue };
                if let Ok(ks) = fdev.Activate::<IKsControl>(CLSCTX_ALL, None) {
                    out.push((fid, ks));
                }
            }
        }
        out
    }

    fn list_bt() -> Result<Vec<BtEndpoint>> {
        let mut v = Vec::new();
        unsafe {
            let enumerator: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
            let coll = enumerator
                .EnumAudioEndpoints(
                    eAll,
                    DEVICE_STATE(DEVICE_STATE_ACTIVE.0 | DEVICE_STATE_UNPLUGGED.0),
                )?;
            for i in 0..coll.GetCount()? {
                let dev = coll.Item(i)?;
                let state = dev.GetState().unwrap_or(DEVICE_STATE(0));
                let name = friendly_name(&dev);
                for (filter_id, ks) in bt_filters(&enumerator, &dev) {
                    v.push(BtEndpoint { name: name.clone(), state, filter_id, ks });
                }
            }
        }
        Ok(v)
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
            ks.KsProperty(
                &id,
                std::mem::size_of::<KSIDENTIFIER>() as u32,
                std::ptr::null_mut(),
                0,
                &mut returned,
            )
        }
    }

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
        unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).ok()? };
        let args: Vec<String> = std::env::args().skip(1).collect();
        let cmd = args.first().map(String::as_str).unwrap_or("list");
        let filter = args.get(1).cloned().unwrap_or_else(|| "AirPods".into());

        let eps = list_bt()?;
        match cmd {
            "list" => {
                if eps.is_empty() {
                    println!("Nenhuma saída de áudio Bluetooth encontrada.");
                }
                for e in &eps {
                    println!("[{}] {}\n    filtro: {}", state_str(e.state), e.name, e.filter_id);
                }
            }
            "connect" | "disconnect" => {
                let prop = if cmd == "connect" {
                    KSPROPERTY_ONESHOT_RECONNECT
                } else {
                    KSPROPERTY_ONESHOT_DISCONNECT
                };
                let needle = filter.to_lowercase();
                let mut seen = HashSet::new();
                let mut hits = 0;
                for e in eps.iter().filter(|e| e.name.to_lowercase().contains(&needle)) {
                    if !seen.insert(e.filter_id.clone()) {
                        continue;
                    }
                    hits += 1;
                    match send(&e.ks, prop) {
                        Ok(()) => println!("OK   {cmd}: {}", e.name),
                        Err(err) => println!("FALHA {cmd}: {} ({err})", e.name),
                    }
                }
                if hits == 0 {
                    println!("Nenhum dispositivo com \"{filter}\" no nome. Rode `airswitch list`.");
                }
            }
            _ => println!("Uso: airswitch [list | connect [nome] | disconnect [nome]]"),
        }
        Ok(())
    }
}
