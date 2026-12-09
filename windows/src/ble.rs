//! Leitura da bateria do AirPods pelo anúncio BLE da Apple (fabricante 0x004C, tipo 0x07).
//! Código próprio, a partir da documentação pública do formato:
//!  [0]=0x07, [1]=tamanho, [2]=prefixo, [3..4]=modelo, [5]=estado,
//!  [6]=bateria dos fones (nibbles), [7]=flags de carga (alto) + estojo (baixo),
//!  [8]=contador de abertura da tampa (muda quando o estojo é aberto).

use std::sync::Mutex;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, Default)]
pub struct PodsStatus {
    pub left: Option<u8>,
    pub right: Option<u8>,
    pub case: Option<u8>,
    pub charging_left: bool,
    pub charging_right: bool,
    pub charging_case: bool,
    /// algum fone está no ouvido (fora do estojo)
    pub in_ear: bool,
    pub rssi: i16,
}

pub fn parse(d: &[u8], rssi: i16) -> Option<PodsStatus> {
    if d.len() < 9 || d[0] != 0x07 {
        return None;
    }
    let status = d[5];
    let flip = status & 0x20 == 0;
    let (hi, lo) = (d[6] >> 4, d[6] & 0x0F);
    let pct = |v: u8| if v <= 10 { Some(v * 10) } else { None };
    let flags = d[7] >> 4;
    Some(PodsStatus {
        left: pct(if flip { hi } else { lo }),
        right: pct(if flip { lo } else { hi }),
        case: pct(d[7] & 0x0F),
        charging_left: flags & (if flip { 0b10 } else { 0b01 }) != 0,
        charging_right: flags & (if flip { 0b01 } else { 0b10 }) != 0,
        charging_case: flags & 0b100 != 0,
        in_ear: status & 0x0A != 0,
        rssi,
    })
}

struct Last {
    status: PodsStatus,
    at: Instant,
}

static LAST: Mutex<Option<Last>> = Mutex::new(None);
static LAST_STRONG: Mutex<Option<Instant>> = Mutex::new(None);

/// Aviso de "AirPods detectados": só quando a tampa do estojo é aberta (o byte 8 muda),
/// não a cada anúncio que o estojo fechado manda de tempos em tempos.
struct LidWatch {
    lid: Option<u8>,
    last_notice: Option<Instant>,
    /// quando a tampa foi aberta pela última vez
    last_open: Option<Instant>,
}
static LID: Mutex<LidWatch> = Mutex::new(LidWatch { lid: None, last_notice: None, last_open: None });

/// Com o estojo fechado, o anúncio traz valores de bateria que não batem com os reais.
/// Só aceitamos leituras logo depois de abrir a tampa (45 s) ou com algum fone no ouvido.
fn reading_trusted(w: &LidWatch, st: &PodsStatus, now: Instant) -> bool {
    st.in_ear || w.last_open.map(|t| now - t < Duration::from_secs(45)).unwrap_or(false)
}

/// Devolve true se este anúncio indica que a tampa acabou de ser aberta.
fn lid_opened(w: &mut LidWatch, lid: u8, now: Instant) -> bool {
    let changed = match w.lid {
        None => true, // primeira leitura desde que o programa abriu
        Some(prev) => prev != lid,
    };
    w.lid = Some(lid);
    if changed {
        w.last_open = Some(now);
    }
    let cooled = w.last_notice.map(|t| now - t > Duration::from_secs(60)).unwrap_or(true);
    if changed && cooled {
        w.last_notice = Some(now);
        true
    } else {
        false
    }
}

/// Último estado confiável lido há menos de 10 min (o estojo fechado não atualiza a leitura).
pub fn fresh() -> Option<PodsStatus> {
    LAST.lock()
        .ok()?
        .as_ref()
        .filter(|l| l.at.elapsed() < Duration::from_secs(600))
        .map(|l| l.status)
}

/// Estabiliza as leituras: o AirPods alterna qual fone transmite e às vezes manda
/// valores "desconhecidos"; aqui fica a moda das últimas leituras de cada campo,
/// só do aparelho com sinal mais forte (para não misturar com o fone de outra pessoa).
pub struct Stabilizer {
    locked: Option<(u64, i16, Instant)>, // endereço, sinal, visto por último
    hist: [std::collections::VecDeque<u8>; 3],
    flags: [std::collections::VecDeque<bool>; 3],
    shown: Option<PodsStatus>,
}

impl Stabilizer {
    pub const fn new() -> Self {
        Self {
            locked: None,
            hist: [std::collections::VecDeque::new(), std::collections::VecDeque::new(), std::collections::VecDeque::new()],
            flags: [std::collections::VecDeque::new(), std::collections::VecDeque::new(), std::collections::VecDeque::new()],
            shown: None,
        }
    }

    fn mode_u8(h: &std::collections::VecDeque<u8>) -> Option<u8> {
        let mut best: Option<(u8, usize)> = None;
        for v in h {
            let n = h.iter().filter(|x| *x == v).count();
            if best.map(|(_, bn)| n > bn).unwrap_or(true) {
                best = Some((*v, n));
            }
        }
        best.map(|(v, _)| v)
    }

    fn mode_bool(h: &std::collections::VecDeque<bool>) -> bool {
        h.iter().filter(|b| **b).count() * 2 > h.len()
    }

    /// Recebe uma leitura; devolve o novo estado só quando o que se mostra mudou.
    pub fn feed(&mut self, addr: u64, st: PodsStatus) -> Option<PodsStatus> {
        let now = Instant::now();
        match self.locked {
            Some((a, rssi, seen)) if a != addr => {
                // troca de aparelho só se o atual sumiu ou o novo está bem mais perto
                if seen.elapsed() < Duration::from_secs(20) && st.rssi < rssi + 10 {
                    return None;
                }
                self.hist.iter_mut().for_each(|h| h.clear());
                self.flags.iter_mut().for_each(|h| h.clear());
            }
            // mesmo aparelho, mas parado há mais de 15 s (estojo fechado): começa do zero,
            // para o valor novo aparecer já na primeira leitura
            Some((_, _, seen)) if seen.elapsed() > Duration::from_secs(15) => {
                self.hist.iter_mut().for_each(|h| h.clear());
                self.flags.iter_mut().for_each(|h| h.clear());
            }
            _ => {}
        }
        self.locked = Some((addr, st.rssi, now));
        for (i, v) in [st.left, st.right, st.case].into_iter().enumerate() {
            if let Some(v) = v {
                self.hist[i].push_back(v);
                if self.hist[i].len() > 7 {
                    self.hist[i].pop_front();
                }
            }
        }
        for (i, f) in [st.charging_left, st.charging_right, st.charging_case].into_iter().enumerate() {
            self.flags[i].push_back(f);
            if self.flags[i].len() > 7 {
                self.flags[i].pop_front();
            }
        }
        let out = PodsStatus {
            left: Self::mode_u8(&self.hist[0]),
            right: Self::mode_u8(&self.hist[1]),
            case: Self::mode_u8(&self.hist[2]),
            charging_left: Self::mode_bool(&self.flags[0]),
            charging_right: Self::mode_bool(&self.flags[1]),
            charging_case: Self::mode_bool(&self.flags[2]),
            in_ear: st.in_ear,
            rssi: st.rssi,
        };
        *LAST.lock().unwrap() = Some(Last { status: out, at: now });
        let changed = self.shown.map(|s| (s.left, s.right, s.case, s.charging_left, s.charging_right, s.charging_case)
            != (out.left, out.right, out.case, out.charging_left, out.charging_right, out.charging_case)).unwrap_or(true);
        self.shown = Some(out);
        changed.then_some(out)
    }
}

static STAB: Mutex<Stabilizer> = Mutex::new(Stabilizer::new());

#[cfg(windows)]
pub fn start(on_status: impl Fn(PodsStatus, bool) + Send + Sync + 'static) -> windows::core::Result<()> {
    use windows::Devices::Bluetooth::Advertisement::{
        BluetoothLEAdvertisementReceivedEventArgs, BluetoothLEAdvertisementWatcher, BluetoothLEManufacturerData,
        BluetoothLEScanningMode,
    };
    use windows::Foundation::TypedEventHandler;
    use windows::Storage::Streams::{DataReader, DataWriter};

    let watcher = BluetoothLEAdvertisementWatcher::new()?;
    // Varredura ativa: o Windows escaneia com mais frequência, e a bateria aparece mais rápido
    // ao abrir o estojo. O filtro (Apple, tipo 0x07) deixa o rádio descartar o resto sozinho.
    watcher.SetScanningMode(BluetoothLEScanningMode::Active)?;
    let _ = watcher.SetAllowExtendedAdvertisements(true);
    {
        let w = DataWriter::new()?;
        w.WriteBytes(&[0x07])?;
        let md = BluetoothLEManufacturerData::Create(0x004C, &w.DetachBuffer()?)?;
        watcher.AdvertisementFilter()?.Advertisement()?.ManufacturerData()?.Append(&md)?;
    }
    watcher.Received(&TypedEventHandler::<BluetoothLEAdvertisementWatcher, BluetoothLEAdvertisementReceivedEventArgs>::new(
        move |_, args| {
            let args = args.ok()?;
            let rssi = args.RawSignalStrengthInDBm()?;
            if rssi < -70 {
                return Ok(()); // longe demais (pode ser o fone de outra pessoa)
            }
            for md in &args.Advertisement()?.ManufacturerData()? {
                if md.CompanyId()? != 0x004C {
                    continue;
                }
                let buf = md.Data()?;
                let reader = DataReader::FromBuffer(&buf)?;
                let mut bytes = vec![0u8; reader.UnconsumedBufferLength()? as usize];
                reader.ReadBytes(&mut bytes)?;
                if let Some(st) = parse(&bytes, rssi) {
                    let now = Instant::now();
                    if rssi > -60 {
                        *LAST_STRONG.lock().unwrap() = Some(now);
                    }
                    // só o fone que está perto conta para o aviso (evita o de outra pessoa)
                    let (appeared, trusted) = {
                        let mut w = LID.lock().unwrap();
                        let appeared = rssi > -60 && lid_opened(&mut w, bytes[8], now);
                        (appeared, reading_trusted(&w, &st, now))
                    };
                    if !trusted {
                        continue; // estojo fechado: ignora esta leitura e mantém a última boa
                    }
                    let addr = args.BluetoothAddress().unwrap_or(0);
                    let changed = STAB.lock().unwrap().feed(addr, st);
                    if let Some(shown) = changed {
                        on_status(shown, appeared);
                    } else if appeared {
                        if let Some(shown) = fresh() {
                            on_status(shown, true);
                        }
                    }
                }
            }
            Ok(())
        },
    ))?;
    watcher.Start()?;
    // o watcher precisa continuar vivo enquanto o programa roda
    std::mem::forget(watcher);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aviso_so_quando_a_tampa_abre() {
        let mut w = LidWatch { lid: None, last_notice: None, last_open: None };
        let t0 = Instant::now();
        assert!(lid_opened(&mut w, 0x31, t0)); // primeira vez
        for k in 1..10 {
            // estojo fechado repetindo o mesmo valor: nenhum aviso
            assert!(!lid_opened(&mut w, 0x31, t0 + Duration::from_secs(70 * k)));
        }
        assert!(lid_opened(&mut w, 0x32, t0 + Duration::from_secs(800))); // abriu
        assert!(!lid_opened(&mut w, 0x33, t0 + Duration::from_secs(820))); // de novo em menos de 1 min
    }

    #[test]
    fn ignora_leitura_do_estojo_fechado() {
        let mut w = LidWatch { lid: None, last_notice: None, last_open: None };
        let t0 = Instant::now();
        let fechado = PodsStatus::default();
        let no_ouvido = PodsStatus { in_ear: true, ..Default::default() };
        lid_opened(&mut w, 0x10, t0);
        assert!(reading_trusted(&w, &fechado, t0 + Duration::from_secs(10))); // logo após abrir
        assert!(!reading_trusted(&w, &fechado, t0 + Duration::from_secs(120))); // estojo já fechado
        assert!(reading_trusted(&w, &no_ouvido, t0 + Duration::from_secs(120))); // fone em uso
    }

    #[test]
    fn decodifica_bateria() {
        // tipo 0x07, tam 0x19, prefixo, modelo 0x2027, estado 0x00 (flip), bateria E=8 D=7, carga estojo, estojo=5
        let d = [0x07, 0x19, 0x01, 0x27, 0x20, 0x00, 0x87, 0x45, 0x00];
        let s = parse(&d, -50).unwrap();
        assert_eq!(s.left, Some(80));
        assert_eq!(s.right, Some(70));
        assert_eq!(s.case, Some(50));
        assert!(s.charging_case && !s.charging_left && !s.charging_right);
    }

    #[test]
    fn valor_15_e_desconhecido() {
        let d = [0x07, 0x19, 0x01, 0x27, 0x20, 0x20, 0xF9, 0x0F, 0x00];
        let s = parse(&d, -50).unwrap();
        assert_eq!(s.left, Some(90)); // sem flip: esquerdo no nibble baixo
        assert_eq!(s.right, None);
        assert_eq!(s.case, None);
    }
}

#[cfg(test)]
mod stab_tests {
    use super::*;

    fn st(l: Option<u8>, r: Option<u8>, rssi: i16) -> PodsStatus {
        PodsStatus { left: l, right: r, case: Some(50), rssi, ..Default::default() }
    }

    #[test]
    fn leituras_alternadas_nao_piscam() {
        let mut s = Stabilizer::new();
        assert!(s.feed(1, st(Some(80), Some(70), -50)).is_some()); // primeira mostra
        // ruído: uma leitura trocada não muda o que se mostra
        assert!(s.feed(1, st(Some(70), Some(80), -50)).is_none());
        assert!(s.feed(1, st(Some(80), Some(70), -50)).is_none());
        assert!(s.feed(1, st(None, None, -50)).is_none());
    }

    #[test]
    fn ignora_outro_aparelho_mais_longe() {
        let mut s = Stabilizer::new();
        s.feed(1, st(Some(80), Some(70), -50));
        assert!(s.feed(2, st(Some(10), Some(10), -55)).is_none());
        assert_eq!(fresh().unwrap().left, Some(80));
    }
}
