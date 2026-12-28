//! HID++ 2.0, só o necessário para ajustar o volante.
//!
//! Constantes conferidas com `drivers/hid/hid-logitech-hidpp.c` do kernel Linux.
//! Evitamos de propósito o comando de reset: ele apagaria os efeitos do jogo em execução.

use std::time::{Duration, Instant};

/// O G920 responde sempre neste relatório, mesmo a pedidos feitos no longo (0x11),
/// então usamos só a coleção dele nos dois sentidos. Verificado no aparelho (rev. 96.04).
const REPORT: u8 = 0x12;
const REPORT_LEN: usize = 64;
pub const USAGE_PAGE: u16 = 0xFF43;
pub const USAGE: u16 = 0x0604;
/// Dispositivo ligado por cabo.
const DEVICE_INDEX: u8 = 0xFF;
/// Identifica nossas respostas entre as do jogo e do G HUB (o Linux usa 1).
const SOFTWARE_ID: u8 = 0x0B;
const ERROR_FEATURE: u8 = 0xFF;
const FORCE_FEEDBACK: u16 = 0x8123;
const TIMEOUT: Duration = Duration::from_millis(1000);

const GET_APERTURE: u8 = 5;
const SET_APERTURE: u8 = 6;
const GET_GAINS: u8 = 7;
const SET_GAINS: u8 = 8;

pub const RANGE_MIN: u16 = 40;
pub const RANGE_MAX: u16 = 900;

pub trait Transport {
    fn write(&self, data: &[u8]) -> Result<(), String>;
    /// Lê um relatório; devolve 0 se o tempo esgotar.
    fn read(&self, buf: &mut [u8], timeout: Duration) -> Result<usize, String>;
}

impl Transport for hidapi::HidDevice {
    fn write(&self, data: &[u8]) -> Result<(), String> {
        hidapi::HidDevice::write(self, data).map(|_| ()).map_err(|e| e.to_string())
    }
    fn read(&self, buf: &mut [u8], timeout: Duration) -> Result<usize, String> {
        self.read_timeout(buf, timeout.as_millis() as i32).map_err(|e| e.to_string())
    }
}

pub struct Wheel<T> {
    transport: T,
    feature: u8,
}

impl<T: Transport> Wheel<T> {
    pub fn connect(transport: T) -> Result<Self, String> {
        let [hi, lo] = FORCE_FEEDBACK.to_be_bytes();
        let feature = call(&transport, 0, 0, &[hi, lo])?[0];
        if feature == 0 {
            return Err("o volante não oferece o recurso de force feedback".into());
        }
        Ok(Self { transport, feature })
    }

    /// Ângulo total de rotação, em graus.
    pub fn range(&self) -> Result<u16, String> {
        let p = call(&self.transport, self.feature, GET_APERTURE, &[])?;
        Ok(u16::from_be_bytes([p[0], p[1]]))
    }

    pub fn set_range(&self, degrees: u16) -> Result<(), String> {
        let [hi, lo] = degrees.clamp(RANGE_MIN, RANGE_MAX).to_be_bytes();
        call(&self.transport, self.feature, SET_APERTURE, &[hi, lo]).map(|_| ())
    }

    /// Força geral do force feedback, em porcentagem.
    pub fn strength(&self) -> Result<u8, String> {
        let p = call(&self.transport, self.feature, GET_GAINS, &[])?;
        let gain = u32::from(u16::from_be_bytes([p[0], p[1]]));
        Ok(((gain * 100 + 32767) / 65535) as u8)
    }

    pub fn set_strength(&self, percent: u8) -> Result<(), String> {
        // Os dois bytes seguintes são o "boost"; preservamos o valor atual.
        let now = call(&self.transport, self.feature, GET_GAINS, &[])?;
        let [hi, lo] = ((u32::from(percent.min(100)) * 65535 / 100) as u16).to_be_bytes();
        call(&self.transport, self.feature, SET_GAINS, &[hi, lo, now[2], now[3]]).map(|_| ())
    }
}

fn call(t: &impl Transport, feature: u8, function: u8, params: &[u8]) -> Result<[u8; 16], String> {
    let tag = function << 4 | SOFTWARE_ID;
    let mut request = [0u8; REPORT_LEN];
    request[..4].copy_from_slice(&[REPORT, DEVICE_INDEX, feature, tag]);
    request[4..4 + params.len()].copy_from_slice(params);
    t.write(&request)?;

    let start = Instant::now();
    let mut buf = [0u8; 64];
    while let Some(left) = TIMEOUT.checked_sub(start.elapsed()) {
        let n = t.read(&mut buf, left)?;
        if n < REPORT_LEN || buf[0] != REPORT || buf[1] != DEVICE_INDEX {
            continue;
        }
        if buf[2] == ERROR_FEATURE && buf[3] == feature && buf[4] == tag {
            return Err(format!("o volante recusou o comando (erro HID++ {:#04x})", buf[5]));
        }
        if buf[2] == feature && buf[3] == tag {
            return Ok(buf[4..20].try_into().unwrap());
        }
    }
    Err("o volante não respondeu".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::collections::VecDeque;

    #[derive(Default)]
    struct Fake {
        sent: RefCell<Vec<Vec<u8>>>,
        replies: RefCell<VecDeque<Vec<u8>>>,
    }

    impl Transport for &Fake {
        fn write(&self, data: &[u8]) -> Result<(), String> {
            self.sent.borrow_mut().push(data.to_vec());
            Ok(())
        }
        fn read(&self, buf: &mut [u8], _: Duration) -> Result<usize, String> {
            let r = self.replies.borrow_mut().pop_front().ok_or("sem resposta")?;
            buf[..r.len()].copy_from_slice(&r);
            Ok(r.len())
        }
    }

    fn reply(fake: &Fake, head: &[u8]) {
        let mut r = head.to_vec();
        r.resize(REPORT_LEN, 0);
        fake.replies.borrow_mut().push_back(r);
    }

    #[test]
    fn discovers_feature_and_sets_range() {
        let fake = Fake::default();
        reply(&fake, &[0x12, 0xFF, 0x00, 0x0B, 0x09]);
        let wheel = Wheel::connect(&fake).unwrap();
        // Resposta de outro programa (software id 1) precisa ser ignorada.
        reply(&fake, &[0x12, 0xFF, 0x09, 0x61]);
        reply(&fake, &[0x12, 0xFF, 0x09, 0x6B]);
        wheel.set_range(540).unwrap();
        let sent = fake.sent.borrow();
        assert_eq!(sent[0][..6], [0x12, 0xFF, 0x00, 0x0B, 0x81, 0x23]);
        assert_eq!(sent[1][..6], [0x12, 0xFF, 0x09, 0x6B, 0x02, 0x1C]);
        assert!(sent.iter().all(|r| r.len() == REPORT_LEN));
    }

    #[test]
    fn strength_round_trips_and_keeps_boost() {
        let fake = Fake::default();
        let wheel = Wheel { transport: &fake, feature: 9 };
        reply(&fake, &[0x12, 0xFF, 9, 0x7B, 0xFF, 0xFF, 0x12, 0x34]);
        reply(&fake, &[0x12, 0xFF, 9, 0x8B]);
        wheel.set_strength(75).unwrap();
        let sent = fake.sent.borrow()[1].clone();
        assert_eq!(sent[6..8], [0x12, 0x34]);
        reply(&fake, &[0x12, 0xFF, 9, 0x7B, sent[4], sent[5]]);
        assert_eq!(wheel.strength().unwrap(), 75);
    }

    #[test]
    fn reports_device_error() {
        let fake = Fake::default();
        let wheel = Wheel { transport: &fake, feature: 9 };
        reply(&fake, &[0x12, 0xFF, 0xFF, 9, 0x6B, 0x03]);
        assert!(wheel.set_range(900).unwrap_err().contains("0x03"));
    }

    #[test]
    fn missing_feature_is_an_error() {
        let fake = Fake::default();
        reply(&fake, &[0x12, 0xFF, 0x00, 0x0B, 0x00]);
        assert!(Wheel::connect(&fake).is_err());
    }
}
