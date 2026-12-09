//! Código do grupo: só aparelhos com o mesmo código obedecem às mensagens uns dos outros.
//! Assim dois usuários do EarHop no mesmo Wi-Fi não roubam o fone um do outro.
//!
//! Mensagem na rede:  `EH1 <segundos unix> <nonce 8 hex> <mac 32 hex> <conteúdo>`
//! mac = HMAC-SHA256(chave = os 12 dígitos do código, texto = "EH1 <ts> <nonce> <conteúdo>"),
//! primeiros 16 bytes em hex. Aceita até 60 s de diferença de relógio e descarta repetições.
//! O Android (Group.kt) faz exatamente o mesmo.

use hmac::{Hmac, Mac};
use sha2::Sha256;
use std::collections::VecDeque;
use std::hash::{BuildHasher, Hasher};

pub const DIGITS: usize = 12;
const WINDOW_S: i64 = 60;

/// Só os dígitos; válido se tiver exatamente 12.
pub fn normalize(code: &str) -> Option<String> {
    let d: String = code.chars().filter(|c| c.is_ascii_digit()).collect();
    (d.len() == DIGITS).then_some(d)
}

/// "123456789012" → "1234 5678 9012"
pub fn pretty(code: &str) -> String {
    code.as_bytes().chunks(4).map(|c| String::from_utf8_lossy(c).to_string()).collect::<Vec<_>>().join(" ")
}

/// 64 bits aleatórios (o RandomState da biblioteca padrão é semeado pelo sistema operacional).
fn random_u64() -> u64 {
    let mut h = std::collections::hash_map::RandomState::new().build_hasher();
    h.write_u128(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos());
    h.finish()
}

pub fn new_code() -> String {
    let n = (random_u64() as u128) << 64 | random_u64() as u128;
    format!("{:012}", n % 1_000_000_000_000)
}

fn mac(code: &str, signed: &str) -> String {
    let mut m = Hmac::<Sha256>::new_from_slice(code.as_bytes()).expect("HMAC aceita qualquer chave");
    m.update(signed.as_bytes());
    m.finalize().into_bytes()[..16].iter().map(|b| format!("{b:02x}")).collect()
}

pub fn sign_at(code: &str, payload: &str, ts: i64, nonce: &str) -> String {
    let signed = format!("EH1 {ts} {nonce} {payload}");
    format!("EH1 {ts} {nonce} {} {payload}", mac(code, &signed))
}

pub fn now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

pub fn sign(code: &str, payload: &str) -> String {
    sign_at(code, payload, now(), &format!("{:08x}", random_u64() as u32))
}

/// Por que uma mensagem foi recusada (para o registro).
#[derive(Debug, PartialEq)]
pub enum Reject {
    Format,
    WrongGroup,
    Clock(i64),
    Repeated,
}

/// Lembra os últimos nonces para descartar mensagens repetidas.
pub struct Verifier {
    seen: VecDeque<String>,
}

impl Verifier {
    pub const fn new() -> Self {
        Self { seen: VecDeque::new() }
    }

    pub fn check_at(&mut self, code: &str, msg: &str, now: i64) -> Result<String, Reject> {
        let mut p = msg.trim().splitn(5, ' ');
        let (Some("EH1"), Some(ts), Some(nonce), Some(got), Some(payload)) = (p.next(), p.next(), p.next(), p.next(), p.next())
        else {
            return Err(Reject::Format);
        };
        let ts: i64 = ts.parse().map_err(|_| Reject::Format)?;
        let want = mac(code, &format!("EH1 {ts} {nonce} {payload}"));
        // comparação sem atalho (tempo constante)
        if got.len() != want.len() || got.bytes().zip(want.bytes()).fold(0u8, |a, (x, y)| a | (x ^ y)) != 0 {
            return Err(Reject::WrongGroup);
        }
        if (now - ts).abs() > WINDOW_S {
            return Err(Reject::Clock(now - ts));
        }
        let key = format!("{ts}{nonce}");
        if self.seen.contains(&key) {
            return Err(Reject::Repeated);
        }
        self.seen.push_back(key);
        while self.seen.len() > 256 {
            self.seen.pop_front();
        }
        Ok(payload.to_string())
    }

    pub fn check(&mut self, code: &str, msg: &str) -> Result<String, Reject> {
        self.check_at(code, msg, now())
    }
}

/// Valor de `k=` na URL (o atalho do iPhone manda `/release?k=123456789012`).
pub fn query_key(path: &str) -> Option<&str> {
    path.split_once('?')?.1.split('&').find_map(|kv| kv.strip_prefix("k="))
}

/// O `k=` da URL confere com o código? (aceita espaços/traços, como "1234-5678-9012")
pub fn url_ok(code: &str, path: &str) -> bool {
    query_key(path).map(|k| k.replace("%20", "")).and_then(|k| normalize(&k)).is_some_and(|k| k == code)
}

#[cfg(test)]
mod tests {
    use super::*;
    const CODE: &str = "123456789012";

    #[test]
    fn mesmo_resultado_do_android() {
        // vetor calculado em Python (hmac + hashlib) — o Android tem o mesmo teste
        let m = sign_at(CODE, "CLAIM NOTE", 1765296000, "a1b2c3d4");
        assert_eq!(m, "EH1 1765296000 a1b2c3d4 79e5e8150fd3ce77683606518566773e CLAIM NOTE");
    }

    #[test]
    fn aceita_o_proprio_grupo_e_recusa_outro() {
        let mut v = Verifier::new();
        let m = sign_at(CODE, "HELLO pc NOTE AVELL", 1000, "00000001");
        assert_eq!(v.check_at(CODE, &m, 1010), Ok("HELLO pc NOTE AVELL".into()));
        let mut v2 = Verifier::new();
        assert_eq!(v2.check_at("999999999999", &m, 1010), Err(Reject::WrongGroup));
    }

    #[test]
    fn recusa_repetida_atrasada_e_sem_assinatura() {
        let mut v = Verifier::new();
        let m = sign_at(CODE, "CLAIM x", 1000, "00000002");
        assert!(v.check_at(CODE, &m, 1000).is_ok());
        assert_eq!(v.check_at(CODE, &m, 1001), Err(Reject::Repeated));
        assert_eq!(v.check_at(CODE, &sign_at(CODE, "CLAIM x", 1000, "00000003"), 1100), Err(Reject::Clock(100)));
        assert_eq!(v.check_at(CODE, "CLAIM x", 1000), Err(Reject::Format));
        let adulterada = m.replace("CLAIM x", "CLAIM y");
        assert_eq!(Verifier::new().check_at(CODE, &adulterada, 1000), Err(Reject::WrongGroup));
    }

    #[test]
    fn codigo_e_url() {
        assert_eq!(normalize("1234 5678-9012").as_deref(), Some(CODE));
        assert_eq!(normalize("1234"), None);
        assert_eq!(pretty(CODE), "1234 5678 9012");
        assert!(url_ok(CODE, "/release?k=123456789012"));
        assert!(url_ok(CODE, "/release?x=1&k=1234-5678-9012"));
        assert!(!url_ok(CODE, "/release?k=123456789013"));
        assert!(!url_ok(CODE, "/release"));
        let c = new_code();
        assert_eq!(c.len(), 12);
        assert!(normalize(&c).is_some());
    }
}
