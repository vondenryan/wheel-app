use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Identificador de um controle físico, no formato `dispositivo/controle` (ex.: `g920/a`).
/// O prefixo permite combinar, no futuro, controles de periféricos diferentes.
pub type ControlId = String;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Action {
    /// Mantém as teclas pressionadas enquanto o botão estiver ativo.
    /// Os nomes seguem `KeyboardEvent.code` (ex.: `ControlLeft`, `KeyP`).
    Keys { keys: Vec<String> },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Binding {
    pub id: String,
    #[serde(default)]
    pub name: String,
    /// Um controle = botão comum. Dois ou mais = combinação.
    pub controls: BTreeSet<ControlId>,
    pub action: Action,
    /// Só para combinações: bloqueia as funções individuais dos participantes.
    #[serde(default = "yes")]
    pub exclusive: bool,
    /// Só para combinações: todos precisam ser apertados dentro da janela de tempo.
    #[serde(default)]
    pub simultaneous: bool,
}

fn yes() -> bool {
    true
}

impl Binding {
    pub fn is_chord(&self) -> bool {
        self.controls.len() > 1
    }
}

pub const WINDOW_MS: std::ops::RangeInclusive<u64> = 20..=300;
pub const RANGE: std::ops::RangeInclusive<u16> = 40..=900;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WheelSettings {
    /// Ângulo total de rotação, em graus.
    pub range: u16,
    /// Força geral do force feedback, em porcentagem.
    pub strength: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub id: String,
    pub name: String,
    /// Executáveis que ativam este perfil (ex.: `acc.exe`).
    #[serde(default)]
    pub apps: Vec<String>,
    pub wheel: WheelSettings,
    /// Quanto tempo um botão espera pelo par antes de agir sozinho.
    pub chord_window_ms: u64,
    #[serde(default)]
    pub bindings: Vec<Binding>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Config {
    pub version: u32,
    pub active_profile: String,
    pub profiles: Vec<Profile>,
}

impl Default for Config {
    fn default() -> Self {
        let profile = Profile {
            id: "padrao".into(),
            name: "Padrão".into(),
            apps: vec![],
            wheel: WheelSettings { range: 900, strength: 100 },
            chord_window_ms: 60,
            bindings: vec![],
        };
        Self { version: 1, active_profile: profile.id.clone(), profiles: vec![profile] }
    }
}

impl Config {
    pub fn active(&self) -> &Profile {
        self.profiles.iter().find(|p| p.id == self.active_profile).unwrap_or(&self.profiles[0])
    }

    pub fn profile_for_app(&self, exe: &str) -> Option<&Profile> {
        self.profiles.iter().find(|p| p.apps.iter().any(|a| a.trim().eq_ignore_ascii_case(exe)))
    }

    /// `known_key` informa se o sistema sabe enviar aquela tecla.
    pub fn validate(&self, known_key: impl Fn(&str) -> bool) -> Result<(), String> {
        if self.version != 1 {
            return Err(format!("versão de configuração desconhecida: {}", self.version));
        }
        let mut ids = BTreeSet::new();
        if !self.profiles.iter().all(|p| ids.insert(&p.id)) {
            return Err("há dois perfis com o mesmo identificador".into());
        }
        if !ids.contains(&self.active_profile) {
            return Err("o perfil ativo não existe".into());
        }
        for p in &self.profiles {
            let fail = |why: String| Err(format!("perfil “{}”: {why}", p.name));
            if !RANGE.contains(&p.wheel.range) {
                return fail(format!("a rotação deve ficar entre {} e {} graus", RANGE.start(), RANGE.end()));
            }
            if p.wheel.strength > 100 {
                return fail("a força deve ficar entre 0 e 100%".into());
            }
            if !WINDOW_MS.contains(&p.chord_window_ms) {
                return fail(format!("a espera deve ficar entre {} e {} ms", WINDOW_MS.start(), WINDOW_MS.end()));
            }
            let mut triggers = BTreeSet::new();
            for b in &p.bindings {
                if b.controls.is_empty() {
                    return fail("há uma função sem botão".into());
                }
                if !triggers.insert(&b.controls) {
                    return fail("há duas funções para os mesmos botões".into());
                }
                let Action::Keys { keys } = &b.action;
                if keys.is_empty() {
                    return fail("há uma função sem tecla".into());
                }
                if let Some(key) = keys.iter().find(|k| !known_key(k)) {
                    return fail(format!("tecla não suportada: {key}"));
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn binding(keys: &[&str]) -> Binding {
        Binding {
            id: "1".into(),
            name: String::new(),
            controls: ["g920/a".to_string()].into(),
            action: Action::Keys { keys: keys.iter().map(|k| k.to_string()).collect() },
            exclusive: true,
            simultaneous: false,
        }
    }

    #[test]
    fn default_is_valid_and_round_trips() {
        let mut c = Config::default();
        c.profiles[0].bindings.push(binding(&["KeyP"]));
        c.validate(|_| true).unwrap();
        let json = serde_json::to_string(&c).unwrap();
        assert!(json.contains(r#""action":{"type":"keys","keys":["KeyP"]}"#));
        assert_eq!(serde_json::from_str::<Config>(&json).unwrap(), c);
    }

    #[test]
    fn rejects_bad_configs() {
        type Edit = fn(&mut Config);
        let edits: [Edit; 8] = [
            |c| c.version = 2,
            |c| c.active_profile = "x".into(),
            |c| c.profiles.clear(),
            |c| c.profiles.push(c.profiles[0].clone()),
            |c| c.profiles[0].wheel.range = 10,
            |c| c.profiles[0].chord_window_ms = 0,
            |c| c.profiles[0].bindings = vec![binding(&["KeyP"]), binding(&["KeyO"])],
            |c| c.profiles[0].bindings = vec![binding(&["Nope"])],
        ];
        for (i, edit) in edits.iter().enumerate() {
            let mut c = Config::default();
            edit(&mut c);
            assert!(c.validate(|k| k != "Nope").is_err(), "caso {i}");
        }
    }

    #[test]
    fn finds_profile_by_app() {
        let mut c = Config::default();
        c.profiles[0].apps = vec![" ACC.exe".into()];
        assert!(c.profile_for_app("acc.EXE").is_some());
        assert!(c.profile_for_app("outro.exe").is_none());
    }
}
