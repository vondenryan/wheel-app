//! Liga as entradas do volante ao motor e ao teclado. Sem threads nem HID, para ser testável.

use crate::keys::Keyboard;
use std::collections::BTreeSet;
use wheel_core::config::{Action, Profile};
use wheel_core::engine::{Engine, Event};

pub struct Session {
    engine: Engine,
    keyboard: Keyboard,
    pressed: BTreeSet<&'static str>,
    active: BTreeSet<String>,
    paused: bool,
}

impl Session {
    pub fn new(profile: &Profile) -> Self {
        Self {
            engine: Engine::new(profile.bindings.clone(), profile.chord_window_ms),
            keyboard: Keyboard::default(),
            pressed: BTreeSet::new(),
            active: BTreeSet::new(),
            paused: false,
        }
    }

    /// Identificadores das funções acionadas agora.
    pub fn active(&self) -> &BTreeSet<String> {
        &self.active
    }

    pub fn next_deadline(&self) -> Option<u64> {
        self.engine.next_deadline()
    }

    pub fn update(&mut self, pressed: &BTreeSet<&'static str>, now: u64) {
        let before = std::mem::replace(&mut self.pressed, pressed.clone());
        if self.paused {
            return;
        }
        // Solta antes de apertar: no câmbio, a marcha antiga sai antes de a nova entrar.
        for control in before.difference(pressed) {
            let events = self.engine.input(control, false, now);
            self.run(events);
        }
        for control in pressed.difference(&before) {
            let events = self.engine.input(control, true, now);
            self.run(events);
        }
    }

    pub fn tick(&mut self, now: u64) {
        let events = self.engine.tick(now);
        self.run(events);
    }

    pub fn set_profile(&mut self, profile: &Profile) {
        // As ações em andamento terminam com a configuração antiga, que as iniciou.
        let old = self.engine.bindings().to_vec();
        let events = self.engine.replace(profile.bindings.clone(), profile.chord_window_ms);
        self.apply(events, &old);
    }

    /// Em pausa, o app mostra os botões mas não envia teclas.
    pub fn set_paused(&mut self, paused: bool) {
        if self.paused == paused {
            return;
        }
        self.paused = paused;
        let events = self.engine.reset();
        self.run(events);
        if !paused {
            for control in &self.pressed {
                self.engine.hold(control);
            }
        }
    }

    pub fn disconnect(&mut self) {
        self.pressed.clear();
        let events = self.engine.reset();
        self.run(events);
    }

    fn run(&mut self, events: Vec<Event>) {
        if !events.is_empty() {
            let bindings = self.engine.bindings().to_vec();
            self.apply(events, &bindings);
        }
    }

    fn apply(&mut self, events: Vec<Event>, bindings: &[wheel_core::config::Binding]) {
        for event in events {
            let (Event::Start(i) | Event::End(i)) = event;
            let Action::Keys { keys } = &bindings[i].action;
            if matches!(event, Event::Start(_)) {
                self.keyboard.press(keys);
                self.active.insert(bindings[i].id.clone());
            } else {
                self.keyboard.release(keys);
                self.active.remove(&bindings[i].id);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wheel_core::config::{Binding, Config};
    use wheel_device::g920;

    fn profile() -> Profile {
        let bind = |id: &str, controls: &[&str], key: &str| Binding {
            id: id.into(),
            name: String::new(),
            controls: controls.iter().map(|c| c.to_string()).collect(),
            action: Action::Keys { keys: vec![key.into()] },
            exclusive: true,
            simultaneous: false,
        };
        let mut p = Config::default().profiles.remove(0);
        p.bindings = vec![
            bind("a", &["g920/a"], "F21"),
            bind("b", &["g920/b"], "F22"),
            bind("ab", &["g920/a", "g920/b"], "F23"),
        ];
        p
    }

    /// Relatório real do G920 com os botões indicados nos bits.
    fn report(b1: u8) -> BTreeSet<&'static str> {
        g920::decode(&[1, 0x0F | b1, 0, 0, 0, 0x80, 0xFF, 0xFF, 0xFF, 7]).unwrap().pressed
    }

    fn active(s: &Session) -> Vec<&str> {
        s.active().iter().map(String::as_str).collect()
    }

    #[test]
    fn hid_reports_drive_the_third_button() {
        let mut s = Session::new(&profile());
        s.update(&report(0x10), 0);
        assert!(active(&s).is_empty());
        s.update(&report(0x30), 20);
        assert_eq!(active(&s), ["ab"]);
        s.update(&report(0x20), 300);
        s.tick(1000);
        assert!(active(&s).is_empty());
        s.update(&report(0), 1100);
        s.update(&report(0x10), 1200);
        s.tick(1260);
        assert_eq!(active(&s), ["a"]);
        s.disconnect();
        assert!(active(&s).is_empty());
    }

    #[test]
    fn button_held_across_pause_still_forms_the_chord() {
        let mut s = Session::new(&profile());
        s.set_paused(true);
        s.update(&report(0x10), 0);
        s.set_paused(false);
        s.tick(1000);
        assert!(active(&s).is_empty(), "retomar não aciona o que já estava pressionado");
        s.update(&report(0x30), 2000);
        assert_eq!(active(&s), ["ab"]);
        s.set_paused(false);
        assert_eq!(active(&s), ["ab"], "retomar sem estar em pausa não solta nada");
    }

    #[test]
    fn pause_and_profile_change_release_actions() {
        let mut s = Session::new(&profile());
        s.update(&report(0x30), 0);
        assert_eq!(active(&s), ["ab"]);
        s.set_paused(true);
        assert!(active(&s).is_empty());
        s.update(&report(0), 10);
        s.update(&report(0x30), 20);
        assert!(active(&s).is_empty());
        s.set_paused(false);
        s.update(&report(0), 30);
        s.update(&report(0x30), 40);
        assert_eq!(active(&s), ["ab"]);
        s.set_profile(&Config::default().profiles[0]);
        assert!(active(&s).is_empty());
    }
}
