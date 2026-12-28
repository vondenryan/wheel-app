//! Acesso aos periféricos. Cada modelo tem um módulo que descreve seus controles e
//! traduz os relatórios HID; `hidpp` é o protocolo de configuração comum da Logitech.
mod finder;
pub mod g920;
pub mod hidpp;
#[cfg(windows)]
pub mod mode_switch;

pub use finder::{is_present, Finder};
use serde::Serialize;
use std::collections::BTreeSet;

/// Um controle que pode ser usado em botões e combinações.
#[derive(Debug, Clone, Serialize)]
pub struct Control {
    pub id: &'static str,
    pub label: &'static str,
    pub group: &'static str,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct InputState {
    pub pressed: BTreeSet<&'static str>,
    /// -1.0 (esquerda) a 1.0 (direita).
    pub steering: f32,
    /// 0.0 (solto) a 1.0 (fundo).
    pub throttle: f32,
    pub brake: f32,
    pub clutch: f32,
}
