//! Transforma apertar/soltar de controles em início/fim de ações, incluindo combinações.
//!
//! O motor não lê relógio nem envia teclas: recebe o tempo em milissegundos e devolve eventos.

use crate::config::{Binding, ControlId};
use std::collections::{BTreeMap, BTreeSet};

/// Duração mínima de um toque que ficou retido à espera de uma combinação.
/// Jogos leem a entrada uma vez por quadro e perderiam um toque instantâneo.
const MIN_TAP_MS: u64 = 40;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    Start(usize),
    End(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Single {
    /// Retido até o prazo, porque pode virar parte de uma combinação.
    Pending { deadline: u64 },
    Active,
    /// Usado por uma combinação: a função individual só volta após soltar.
    Consumed,
}

struct Held {
    since: u64,
    single: Single,
}

pub struct Engine {
    bindings: Vec<Binding>,
    window_ms: u64,
    held: BTreeMap<ControlId, Held>,
    /// Combinações ativas.
    chords: BTreeSet<usize>,
    /// Toques curtos já soltos, com o instante em que a ação termina.
    taps: BTreeMap<usize, u64>,
}

impl Engine {
    pub fn new(bindings: Vec<Binding>, window_ms: u64) -> Self {
        Self { bindings, window_ms, held: BTreeMap::new(), chords: BTreeSet::new(), taps: BTreeMap::new() }
    }

    pub fn bindings(&self) -> &[Binding] {
        &self.bindings
    }

    /// Troca a configuração. Botões ainda pressionados são ignorados até serem soltos.
    pub fn replace(&mut self, bindings: Vec<Binding>, window_ms: u64) -> Vec<Event> {
        let events = self.end_all();
        for held in self.held.values_mut() {
            held.single = Single::Consumed;
        }
        self.bindings = bindings;
        self.window_ms = window_ms;
        events
    }

    /// Solta tudo; usado quando o dispositivo é desconectado.
    pub fn reset(&mut self) -> Vec<Event> {
        let events = self.end_all();
        self.held.clear();
        events
    }

    /// Registra um botão que já estava pressionado, sem acionar nada. Ele ainda pode
    /// completar uma combinação, mas sua função individual só volta após soltar.
    pub fn hold(&mut self, control: &str) {
        self.held.insert(control.to_owned(), Held { since: 0, single: Single::Consumed });
    }

    pub fn next_deadline(&self) -> Option<u64> {
        let pending = self.held.values().filter_map(|h| match h.single {
            Single::Pending { deadline } => Some(deadline),
            _ => None,
        });
        pending.chain(self.taps.values().copied()).min()
    }

    pub fn tick(&mut self, now: u64) -> Vec<Event> {
        let mut out = Vec::new();
        self.taps.retain(|&binding, &mut end| {
            if end <= now {
                out.push(Event::End(binding));
            }
            end > now
        });
        let due: Vec<ControlId> = self
            .held
            .iter()
            .filter(|(_, h)| matches!(h.single, Single::Pending { deadline } if deadline <= now))
            .map(|(c, _)| c.clone())
            .collect();
        for control in due {
            self.activate_single(&control, &mut out);
        }
        out
    }

    pub fn input(&mut self, control: &str, pressed: bool, now: u64) -> Vec<Event> {
        let mut out = self.tick(now);
        if pressed {
            if !self.held.contains_key(control) {
                self.press(control, now, &mut out);
            }
        } else if self.held.contains_key(control) {
            self.release(control, now, &mut out);
        }
        out
    }

    fn press(&mut self, control: &str, now: u64, out: &mut Vec<Event>) {
        let waits = self.bindings.iter().any(|b| b.is_chord() && b.exclusive && b.controls.contains(control));
        let single = Single::Pending { deadline: now + self.window_ms };
        self.held.insert(control.to_owned(), Held { since: now, single });

        let chord = self.matching_chord(control, now);
        if let Some(index) = chord {
            self.start_chord(index, out);
        }
        let still_pending = matches!(self.held[control].single, Single::Pending { .. });
        if still_pending && (!waits || chord.is_some()) {
            self.activate_single(control, out);
        }
    }

    /// A maior combinação completada por `control`.
    fn matching_chord(&self, control: &str, now: u64) -> Option<usize> {
        let complete = |b: &Binding| {
            b.controls.iter().all(|c| {
                self.held.get(c).is_some_and(|h| !b.simultaneous || now - h.since <= self.window_ms)
            })
        };
        // Um controle em uso por outra combinação só pode migrar para uma que a contenha.
        let free = |b: &Binding| {
            self.chords.iter().map(|&i| &self.bindings[i]).all(|active| {
                active.controls.is_disjoint(&b.controls) || active.controls.is_subset(&b.controls)
            })
        };
        self.bindings
            .iter()
            .enumerate()
            .filter(|(_, b)| b.is_chord() && b.controls.contains(control) && complete(b) && free(b))
            .max_by_key(|(i, b)| (b.controls.len(), std::cmp::Reverse(*i)))
            .map(|(i, _)| i)
    }

    fn start_chord(&mut self, index: usize, out: &mut Vec<Event>) {
        let chord = self.bindings[index].clone();
        let smaller: Vec<usize> =
            self.chords.iter().copied().filter(|&i| self.bindings[i].controls.is_subset(&chord.controls)).collect();
        for i in smaller {
            self.chords.remove(&i);
            out.push(Event::End(i));
        }
        if chord.exclusive {
            for control in &chord.controls {
                let was = std::mem::replace(&mut self.held.get_mut(control).unwrap().single, Single::Consumed);
                if let Some(i) = self.single_binding(control) {
                    if was == Single::Active || self.taps.remove(&i).is_some() {
                        out.push(Event::End(i));
                    }
                }
            }
        }
        self.chords.insert(index);
        out.push(Event::Start(index));
    }

    fn release(&mut self, control: &str, now: u64, out: &mut Vec<Event>) {
        let ended: Vec<usize> =
            self.chords.iter().copied().filter(|&i| self.bindings[i].controls.contains(control)).collect();
        for i in ended {
            self.chords.remove(&i);
            out.push(Event::End(i));
        }
        let held = self.held.remove(control).unwrap();
        let Some(i) = self.single_binding(control) else { return };
        match held.single {
            Single::Active => out.push(Event::End(i)),
            Single::Pending { .. } => {
                self.finish_tap(i, out);
                out.push(Event::Start(i));
                self.taps.insert(i, now + MIN_TAP_MS);
            }
            Single::Consumed => {}
        }
    }

    fn activate_single(&mut self, control: &str, out: &mut Vec<Event>) {
        self.held.get_mut(control).unwrap().single = Single::Active;
        if let Some(i) = self.single_binding(control) {
            self.finish_tap(i, out);
            out.push(Event::Start(i));
        }
    }

    /// Encerra um toque anterior do mesmo botão antes de iniciar outro.
    fn finish_tap(&mut self, index: usize, out: &mut Vec<Event>) {
        if self.taps.remove(&index).is_some() {
            out.push(Event::End(index));
        }
    }

    fn single_binding(&self, control: &str) -> Option<usize> {
        self.bindings.iter().position(|b| b.controls.len() == 1 && b.controls.contains(control))
    }

    fn end_all(&mut self) -> Vec<Event> {
        let mut out: Vec<Event> = std::mem::take(&mut self.taps).into_keys().map(Event::End).collect();
        out.extend(std::mem::take(&mut self.chords).into_iter().map(Event::End));
        for (control, held) in &self.held {
            if held.single == Single::Active {
                out.extend(self.single_binding(control).map(Event::End));
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::Event::{End, Start};
    use super::*;
    use crate::config::Action;

    fn bind(controls: &[&str], exclusive: bool, simultaneous: bool) -> Binding {
        Binding {
            id: controls.join("+"),
            name: String::new(),
            controls: controls.iter().map(|c| c.to_string()).collect(),
            action: Action::Keys { keys: vec![] },
            exclusive,
            simultaneous,
        }
    }

    /// 0 = A, 1 = B, 2 = A+B
    fn engine(exclusive: bool, simultaneous: bool) -> Engine {
        Engine::new(vec![bind(&["a"], true, false), bind(&["b"], true, false), bind(&["a", "b"], exclusive, simultaneous)], 60)
    }

    #[test]
    fn chord_acts_as_third_button_only() {
        let mut e = engine(true, false);
        assert_eq!(e.input("a", true, 0), []);
        assert_eq!(e.input("b", true, 30), [Start(2)]);
        assert_eq!(e.tick(500), []);
        assert_eq!(e.input("a", false, 600), [End(2)]);
        assert_eq!(e.tick(900), [], "o botão que sobrou não pode disparar sozinho");
        assert_eq!(e.input("b", false, 1000), []);
        assert_eq!(e.next_deadline(), None);
    }

    #[test]
    fn single_fires_after_window_and_holds() {
        let mut e = engine(true, false);
        assert_eq!(e.input("a", true, 0), []);
        assert_eq!(e.next_deadline(), Some(60));
        assert_eq!(e.tick(60), [Start(0)]);
        assert_eq!(e.input("a", false, 200), [End(0)]);
    }

    #[test]
    fn quick_tap_is_not_lost() {
        let mut e = engine(true, false);
        e.input("a", true, 0);
        assert_eq!(e.input("a", false, 20), [Start(0)]);
        assert_eq!(e.next_deadline(), Some(60));
        assert_eq!(e.tick(60), [End(0)]);
    }

    #[test]
    fn fast_double_tap_ends_first_before_second() {
        let mut e = engine(true, false);
        e.input("a", true, 0);
        assert_eq!(e.input("a", false, 10), [Start(0)]);
        e.input("a", true, 20);
        assert_eq!(e.input("a", false, 30), [End(0), Start(0)]);
        assert_eq!(e.tick(70), [End(0)]);
    }

    #[test]
    fn button_without_chord_has_no_delay() {
        let mut e = Engine::new(vec![bind(&["x"], true, false), bind(&["a", "b"], true, false)], 60);
        assert_eq!(e.input("x", true, 0), [Start(0)]);
        assert_eq!(e.input("x", false, 1), [End(0)]);
    }

    #[test]
    fn late_second_press_replaces_active_single() {
        let mut e = engine(true, false);
        e.input("a", true, 0);
        e.tick(60);
        assert_eq!(e.input("b", true, 500), [End(0), Start(2)]);
    }

    #[test]
    fn simultaneous_rejects_late_second_press() {
        let mut e = engine(true, true);
        e.input("a", true, 0);
        e.tick(60);
        assert_eq!(e.input("b", true, 500), []);
        assert_eq!(e.tick(560), [Start(1)]);
    }

    #[test]
    fn non_exclusive_fires_everything_without_delay() {
        let mut e = engine(false, false);
        assert_eq!(e.input("a", true, 0), [Start(0)]);
        assert_eq!(e.input("b", true, 10), [Start(2), Start(1)]);
        assert_eq!(e.input("b", false, 20), [End(2), End(1)]);
    }

    #[test]
    fn chord_can_repeat_while_one_button_stays_held() {
        let mut e = engine(true, false);
        e.input("a", true, 0);
        e.input("b", true, 10);
        assert_eq!(e.input("b", false, 100), [End(2)]);
        assert_eq!(e.input("b", true, 200), [Start(2)]);
    }

    #[test]
    fn larger_chord_replaces_smaller() {
        let mut e = Engine::new(vec![bind(&["a", "b"], true, false), bind(&["a", "b", "c"], true, false)], 60);
        e.input("a", true, 0);
        assert_eq!(e.input("b", true, 10), [Start(0)]);
        assert_eq!(e.input("c", true, 20), [End(0), Start(1)]);
    }

    #[test]
    fn overlapping_chord_does_not_steal_a_button_in_use() {
        let mut e = Engine::new(vec![bind(&["a", "b"], true, false), bind(&["a", "c"], true, false)], 60);
        e.input("a", true, 0);
        e.input("b", true, 10);
        assert_eq!(e.input("c", true, 20), []);
    }

    #[test]
    fn replace_and_reset_release_everything() {
        let mut e = engine(true, false);
        e.input("a", true, 0);
        e.input("b", true, 10);
        assert_eq!(e.replace(vec![bind(&["a"], true, false)], 60), [End(2)]);
        assert_eq!(e.input("a", true, 20), []);
        assert_eq!(e.input("a", false, 30), []);
        assert_eq!(e.input("a", true, 40), [Start(0)]);
        assert_eq!(e.reset(), [End(0)]);
        assert_eq!(e.input("a", true, 50), [Start(0)]);
    }

    /// Qualquer sequência de entradas precisa parear Start/End, sem tecla presa.
    #[test]
    fn random_sequences_never_leave_actions_stuck() {
        let bindings = vec![
            bind(&["a"], true, false),
            bind(&["b"], true, false),
            bind(&["c"], true, false),
            bind(&["a", "b"], true, false),
            bind(&["b", "c"], false, false),
            bind(&["a", "c"], true, true),
            bind(&["a", "b", "c"], true, false),
        ];
        let mut seed = 12345u64;
        let mut next = move || {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            seed >> 33
        };
        for _ in 0..2000 {
            let mut e = Engine::new(bindings.clone(), 60);
            let mut active = BTreeSet::new();
            let mut now = 0;
            let mut apply = |events: Vec<Event>| {
                for event in events {
                    match event {
                        Start(i) => assert!(active.insert(i), "início duplicado de {i}"),
                        End(i) => assert!(active.remove(&i), "fim sem início de {i}"),
                    }
                }
                active.len()
            };
            for _ in 0..40 {
                now += next() % 50;
                let control = ["a", "b", "c"][(next() % 3) as usize];
                apply(e.input(control, next() % 2 == 0, now));
            }
            for control in ["a", "b", "c"] {
                apply(e.input(control, false, now));
            }
            assert_eq!(apply(e.tick(now + 1000)), 0);
        }
    }
}
