//! Leitura da bateria do AirPods pelo anúncio BLE da Apple (fabricante 0x004C, tipo 0x07).
//! Código próprio, a partir da documentação pública do formato:
//!  [0]=0x07, [1]=tamanho, [2]=prefixo, [3..4]=modelo, [5]=estado,
//!  [6]=bateria dos fones (nibbles), [7]=flags de carga (alto) + estojo (baixo).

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
        rssi,
    })
}

struct Last {
    status: PodsStatus,
    at: Instant,
}

static LAST: Mutex<Option<Last>> = Mutex::new(None);
static LAST_STRONG: Mutex<Option<Instant>> = Mutex::new(None);

/// Último estado lido há menos de 30 s.
pub fn fresh() -> Option<PodsStatus> {
    LAST.lock()
        .ok()?
        .as_ref()
        .filter(|l| l.at.elapsed() < Duration::from_secs(30))
        .map(|l| l.status)
}

#[cfg(windows)]
pub fn start(on_status: impl Fn(PodsStatus, bool) + Send + Sync + 'static) -> windows::core::Result<()> {
    use windows::Devices::Bluetooth::Advertisement::{
        BluetoothLEAdvertisementReceivedEventArgs, BluetoothLEAdvertisementWatcher, BluetoothLEScanningMode,
    };
    use windows::Foundation::TypedEventHandler;
    use windows::Storage::Streams::DataReader;

    let watcher = BluetoothLEAdvertisementWatcher::new()?;
    watcher.SetScanningMode(BluetoothLEScanningMode::Passive)?;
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
                    let mut strong = LAST_STRONG.lock().unwrap();
                    let appeared = rssi > -60 && strong.map(|t| now - t > Duration::from_secs(30)).unwrap_or(true);
                    if rssi > -60 {
                        *strong = Some(now);
                    }
                    drop(strong);
                    *LAST.lock().unwrap() = Some(Last { status: st, at: now });
                    on_status(st, appeared);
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
