//! Logitech G920 em modo PC (HID).

use crate::{Control, InputState};

pub const VENDOR_ID: u16 = 0x046D;
/// Modo Xbox: o volante liga assim e não expõe HID.
pub const PID_XBOX: u16 = 0xC261;
/// Modo PC.
pub const PID_HID: u16 = 0xC262;

/// Posição no vetor = número do botão HID menos 1.
/// Os botões 1 a 11 foram conferidos no aparelho. As marchas seguem a tabela da Logitech.
pub const BUTTONS: [Control; 19] = [
    c("g920/a", "A", "Volante"),
    c("g920/b", "B", "Volante"),
    c("g920/x", "X", "Volante"),
    c("g920/y", "Y", "Volante"),
    c("g920/paddle-right", "Borboleta direita (RB)", "Volante"),
    c("g920/paddle-left", "Borboleta esquerda (LB)", "Volante"),
    c("g920/menu", "Menu", "Volante"),
    c("g920/view", "Exibir", "Volante"),
    c("g920/rsb", "RSB", "Volante"),
    c("g920/lsb", "LSB", "Volante"),
    c("g920/xbox", "Xbox", "Volante"),
    c("g920/button12", "Botão 12", "Volante"),
    c("g920/gear1", "1ª marcha", "Câmbio"),
    c("g920/gear2", "2ª marcha", "Câmbio"),
    c("g920/gear3", "3ª marcha", "Câmbio"),
    c("g920/gear4", "4ª marcha", "Câmbio"),
    c("g920/gear5", "5ª marcha", "Câmbio"),
    c("g920/gear6", "6ª marcha", "Câmbio"),
    c("g920/reverse", "Ré", "Câmbio"),
];

pub const DPAD: [Control; 4] = [
    c("g920/dpad-up", "Direcional cima", "Direcional"),
    c("g920/dpad-right", "Direcional direita", "Direcional"),
    c("g920/dpad-down", "Direcional baixo", "Direcional"),
    c("g920/dpad-left", "Direcional esquerda", "Direcional"),
];

const fn c(id: &'static str, label: &'static str, group: &'static str) -> Control {
    Control { id, label, group }
}

/// O aparelho declara um botão 12, mas não há botão físico para ele.
pub fn controls() -> impl Iterator<Item = &'static Control> {
    BUTTONS.iter().filter(|b| b.id != "g920/button12").chain(DPAD.iter())
}

/// Traduz o relatório 0x01 (10 bytes). Devolve `None` para qualquer outro relatório.
pub fn decode(report: &[u8]) -> Option<InputState> {
    if report.len() < 9 || report[0] != 0x01 {
        return None;
    }
    let bits = u32::from_le_bytes([report[1], report[2], report[3], 0]);
    let mut state = InputState {
        steering: (f32::from(u16::from_le_bytes([report[4], report[5]])) - 32768.0) / 32768.0,
        throttle: pedal(report[6]),
        brake: pedal(report[7]),
        clutch: pedal(report[8]),
        ..Default::default()
    };
    // 0 = cima, em sentido horário a cada 45 graus; valores ímpares são diagonais.
    let hat = (bits & 0x0F) as usize;
    if hat < 8 {
        state.pressed.insert(DPAD[hat / 2].id);
        if hat % 2 == 1 {
            state.pressed.insert(DPAD[(hat / 2 + 1) % 4].id);
        }
    }
    for (i, button) in BUTTONS.iter().enumerate() {
        if bits >> (i + 4) & 1 == 1 {
            state.pressed.insert(button.id);
        }
    }
    Some(state)
}

/// Os pedais são invertidos: 0xFF solto, 0x00 no fundo.
fn pedal(raw: u8) -> f32 {
    f32::from(0xFF - raw) / 255.0
}

#[cfg(test)]
mod tests {
    use super::*;

    const IDLE: [u8; 10] = [0x01, 0x0F, 0, 0, 0x00, 0x80, 0xFF, 0xFF, 0xFF, 0x07];

    fn pressed(b1: u8, b2: u8, b3: u8) -> Vec<&'static str> {
        let mut r = IDLE;
        (r[1], r[2], r[3]) = (b1, b2, b3);
        decode(&r).unwrap().pressed.into_iter().collect()
    }

    #[test]
    fn idle_is_neutral() {
        assert_eq!(decode(&IDLE), Some(InputState::default()));
    }

    #[test]
    fn buttons_and_gears() {
        assert_eq!(pressed(0x1F, 0, 0), ["g920/a"]);
        assert_eq!(pressed(0x0F, 0x03, 0), ["g920/paddle-left", "g920/paddle-right"]);
        assert_eq!(pressed(0x0F, 0x04, 0), ["g920/menu"]);
        assert_eq!(pressed(0x0F, 0x40, 0), ["g920/xbox"]);
        assert_eq!(pressed(0x0F, 0, 0x01), ["g920/gear1"]);
        assert_eq!(pressed(0x0F, 0, 0x40), ["g920/reverse"]);
        assert!(pressed(0x0F, 0, 0x80).is_empty(), "bit de preenchimento");
    }

    #[test]
    fn dpad_diagonals() {
        assert_eq!(pressed(0x00, 0, 0), ["g920/dpad-up"]);
        assert_eq!(pressed(0x01, 0, 0), ["g920/dpad-right", "g920/dpad-up"]);
        assert_eq!(pressed(0x07, 0, 0), ["g920/dpad-left", "g920/dpad-up"]);
    }

    #[test]
    fn axes() {
        let s = decode(&[1, 0x0F, 0, 0, 0, 0, 0, 0xFF, 0x80, 7]).unwrap();
        assert_eq!((s.steering, s.throttle, s.brake), (-1.0, 1.0, 0.0));
        assert!((s.clutch - 0.498).abs() < 0.01);
    }

    #[test]
    fn rejects_other_reports() {
        assert_eq!(decode(&[0x11; 20]), None);
        assert_eq!(decode(&[0x01, 0]), None);
        assert_eq!(decode(&[]), None);
    }
}
