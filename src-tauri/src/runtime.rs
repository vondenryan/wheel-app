//! Threads que conversam com o volante. A de entrada nunca espera pela de ajustes,
//! para que uma resposta lenta do volante não atrase os botões.

use crate::session::Session;
use crate::{store, system};
use hidapi::HidDevice;
use serde::Serialize;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender, TryRecvError};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};
use wheel_core::config::{Config, WheelSettings};
use wheel_device::{g920, hidpp, is_present, mode_switch, Finder, InputState};

const GHUB: &str = "lghub_agent.exe";
const RECONNECT_EVERY: Duration = Duration::from_millis(1500);
const CHECK_PRESENCE_EVERY: Duration = Duration::from_millis(500);
const RETRY_SETTINGS_EVERY: Duration = Duration::from_secs(2);
const WATCH_EVERY: Duration = Duration::from_secs(1);
const UI_EVERY: Duration = Duration::from_millis(33);
const MAX_WAIT_MS: u64 = 10;

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub connected: bool,
    pub ghub_running: bool,
    /// Valores lidos do volante depois de aplicar os ajustes.
    pub range: Option<u16>,
    pub strength: Option<u8>,
    pub error: Option<String>,
    /// Aviso sobre a leitura dos perfis salvos.
    pub notice: Option<String>,
}

#[derive(Clone, Serialize)]
struct Input<'a> {
    state: &'a InputState,
    active: Vec<&'a str>,
}

enum Command {
    Reload,
    Pause(bool),
}

pub struct Runtime {
    pub config: Mutex<Config>,
    pub status: Mutex<Status>,
    store: store::Store,
    input: Mutex<Sender<Command>>,
    settings: Mutex<Sender<WheelSettings>>,
    app: AppHandle,
}

impl Runtime {
    pub fn start(app: AppHandle, store: store::Store) -> Arc<Self> {
        let (config, notice) = store.load();
        let (input, input_rx) = mpsc::channel();
        let (settings, settings_rx) = mpsc::channel();
        let runtime = Arc::new(Self {
            config: Mutex::new(config),
            status: Mutex::new(Status { notice, ..Default::default() }),
            store,
            input: Mutex::new(input),
            settings: Mutex::new(settings),
            app,
        });
        let r = runtime.clone();
        std::thread::spawn(move || r.input_loop(input_rx));
        let r = runtime.clone();
        std::thread::spawn(move || r.settings_loop(settings_rx));
        let r = runtime.clone();
        std::thread::spawn(move || r.watch_loop());
        runtime
    }

    pub fn save(&self, new: Config) -> Result<(), String> {
        store::check(&new)?;
        let mut config = self.config.lock().unwrap();
        self.store.save(&new)?;
        let wheel_changed = config.active().wheel != new.active().wheel;
        *config = new;
        drop(config);
        self.changed(wheel_changed);
        Ok(())
    }

    pub fn set_paused(&self, paused: bool) {
        let _ = self.input.lock().unwrap().send(Command::Pause(paused));
    }

    /// Só envia ajustes ao volante quando mudaram: escrever durante o jogo pode
    /// interromper o force feedback por um instante.
    fn changed(&self, wheel: bool) {
        let _ = self.input.lock().unwrap().send(Command::Reload);
        if wheel {
            self.apply_settings();
        }
    }

    fn apply_settings(&self) {
        let wheel = self.config.lock().unwrap().active().wheel.clone();
        let _ = self.settings.lock().unwrap().send(wheel);
    }

    fn set_status(&self, edit: impl FnOnce(&mut Status)) {
        let mut status = self.status.lock().unwrap();
        let before = status.clone();
        edit(&mut status);
        if *status != before {
            let _ = self.app.emit("status", &*status);
        }
    }

    fn input_loop(&self, commands: Receiver<Command>) {
        let start = Instant::now();
        let now = || start.elapsed().as_millis() as u64;
        let mut session = Session::new(self.config.lock().unwrap().active());
        let mut finder = Finder::default();
        let mut device: Option<HidDevice> = None;
        let mut next_attempt = Instant::now();
        let mut checked_at = Instant::now();
        let mut state = InputState::default();
        let mut shown = (InputState::default(), Vec::new());
        let mut shown_at = Instant::now();
        loop {
            loop {
                match commands.try_recv() {
                    Ok(Command::Reload) => session.set_profile(self.config.lock().unwrap().active()),
                    Ok(Command::Pause(paused)) => session.set_paused(paused),
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => return,
                }
            }
            if let Some(wheel) = &device {
                let wait = session.next_deadline().map_or(MAX_WAIT_MS, |d| d.saturating_sub(now()).min(MAX_WAIT_MS));
                let mut buf = [0u8; 64];
                let read = wheel.read_timeout(&mut buf, wait as i32);
                if let Some(new) = read.as_ref().ok().and_then(|&n| g920::decode(&buf[..n])) {
                    session.update(&new.pressed, now());
                    state = new;
                }
                let mut lost = read.is_err();
                if !lost && checked_at.elapsed() >= CHECK_PRESENCE_EVERY {
                    checked_at = Instant::now();
                    lost = !is_present(wheel);
                }
                if lost {
                    device = None;
                    state = InputState::default();
                    session.disconnect();
                    self.set_status(|s| {
                        (s.connected, s.range, s.strength, s.error) = (false, None, None, None);
                    });
                }
            } else if Instant::now() >= next_attempt {
                next_attempt = Instant::now() + RECONNECT_EVERY;
                match connect(&mut finder) {
                    Ok(Some(wheel)) => {
                        device = Some(wheel);
                        self.set_status(|s| (s.connected, s.error) = (true, None));
                        self.apply_settings();
                    }
                    Ok(None) => self.set_status(|s| s.error = None),
                    Err(e) => self.set_status(|s| s.error = Some(e)),
                }
            } else {
                std::thread::sleep(Duration::from_millis(MAX_WAIT_MS));
            }
            session.tick(now());

            let active: Vec<String> = session.active().iter().cloned().collect();
            if shown_at.elapsed() >= UI_EVERY && (shown.0 != state || shown.1 != active) {
                let input = Input { state: &state, active: active.iter().map(String::as_str).collect() };
                let _ = self.app.emit("input", input);
                shown = (state.clone(), active);
                shown_at = Instant::now();
            }
        }
    }

    fn settings_loop(&self, requests: Receiver<WheelSettings>) {
        let mut finder = Finder::default();
        let mut pending: Option<WheelSettings> = None;
        loop {
            // Logo após conectar, o canal de ajustes pode demorar para aparecer; por isso insiste.
            let request = match &pending {
                Some(_) => requests.recv_timeout(RETRY_SETTINGS_EVERY),
                None => requests.recv().map_err(|_| RecvTimeoutError::Disconnected),
            };
            match request {
                Ok(newer) => pending = Some(requests.try_iter().last().unwrap_or(newer)),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return,
            }
            if !self.status.lock().unwrap().connected {
                pending = None;
            }
            let Some(wanted) = &pending else { continue };
            match apply(&mut finder, wanted) {
                Ok((range, strength)) => {
                    pending = None;
                    self.set_status(|s| (s.range, s.strength, s.error) = (Some(range), Some(strength), None));
                }
                Err(e) => self.set_status(|s| s.error = Some(format!("Ajustes não aplicados: {e}. Tentando de novo."))),
            }
        }
    }

    /// Detecta o G HUB aberto e troca de perfil conforme o jogo em primeiro plano.
    fn watch_loop(&self) {
        let mut last_app = None;
        let mut ghub_was_running = false;
        loop {
            let ghub = system::is_running(GHUB);
            self.set_status(|s| s.ghub_running = ghub);
            // O G HUB pode ter deixado os ajustes dele no volante.
            if ghub_was_running && !ghub {
                self.apply_settings();
            }
            ghub_was_running = ghub;
            let app = system::foreground_app();
            if app != last_app {
                if let Some(exe) = &app {
                    self.switch_for(exe);
                }
                last_app = app;
            }
            std::thread::sleep(WATCH_EVERY);
        }
    }

    /// Fora de um jogo conhecido, mantém o perfil atual: alternar janelas não mexe no volante.
    fn switch_for(&self, exe: &str) {
        let mut config = self.config.lock().unwrap();
        let Some(id) = config.profile_for_app(exe).map(|p| p.id.clone()) else { return };
        if id == config.active_profile {
            return;
        }
        let before = config.active().wheel.clone();
        config.active_profile = id;
        let wheel_changed = config.active().wheel != before;
        let _ = self.app.emit("config", &*config);
        drop(config);
        self.changed(wheel_changed);
    }
}

fn connect(finder: &mut Finder) -> Result<Option<HidDevice>, String> {
    if let Some(wheel) = finder.open(g920::VENDOR_ID, g920::PID_HID, 0x01, 0x04)? {
        return Ok(Some(wheel));
    }
    // Se o volante estiver em modo Xbox, ele se reconecta em modo PC e a próxima tentativa o encontra.
    mode_switch::switch_g920_to_hid()?;
    Ok(None)
}

fn apply(finder: &mut Finder, wanted: &WheelSettings) -> Result<(u16, u8), String> {
    let device = finder
        .open(g920::VENDOR_ID, g920::PID_HID, hidpp::USAGE_PAGE, hidpp::USAGE)?
        .ok_or("canal de ajustes não encontrado")?;
    let wheel = hidpp::Wheel::connect(device)?;
    wheel.set_range(wanted.range)?;
    wheel.set_strength(wanted.strength)?;
    Ok((wheel.range()?, wheel.strength()?))
}
