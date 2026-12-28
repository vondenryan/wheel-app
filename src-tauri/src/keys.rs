//! Envio de teclas por scan code, o formato que os jogos leem.

use std::collections::HashMap;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;

const EXT: u16 = 0xE000;

/// Converte `KeyboardEvent.code` em scan code; `EXT` marca as teclas com prefixo E0.
pub fn scan_code(code: &str) -> Option<u16> {
    Some(match code {
        "Escape" => 0x01, "Digit1" => 0x02, "Digit2" => 0x03, "Digit3" => 0x04, "Digit4" => 0x05,
        "Digit5" => 0x06, "Digit6" => 0x07, "Digit7" => 0x08, "Digit8" => 0x09, "Digit9" => 0x0A,
        "Digit0" => 0x0B, "Minus" => 0x0C, "Equal" => 0x0D, "Backspace" => 0x0E, "Tab" => 0x0F,
        "KeyQ" => 0x10, "KeyW" => 0x11, "KeyE" => 0x12, "KeyR" => 0x13, "KeyT" => 0x14,
        "KeyY" => 0x15, "KeyU" => 0x16, "KeyI" => 0x17, "KeyO" => 0x18, "KeyP" => 0x19,
        "BracketLeft" => 0x1A, "BracketRight" => 0x1B, "Enter" => 0x1C, "ControlLeft" => 0x1D,
        "KeyA" => 0x1E, "KeyS" => 0x1F, "KeyD" => 0x20, "KeyF" => 0x21, "KeyG" => 0x22,
        "KeyH" => 0x23, "KeyJ" => 0x24, "KeyK" => 0x25, "KeyL" => 0x26, "Semicolon" => 0x27,
        "Quote" => 0x28, "Backquote" => 0x29, "ShiftLeft" => 0x2A, "Backslash" => 0x2B,
        "KeyZ" => 0x2C, "KeyX" => 0x2D, "KeyC" => 0x2E, "KeyV" => 0x2F, "KeyB" => 0x30,
        "KeyN" => 0x31, "KeyM" => 0x32, "Comma" => 0x33, "Period" => 0x34, "Slash" => 0x35,
        "ShiftRight" => 0x36, "NumpadMultiply" => 0x37, "AltLeft" => 0x38, "Space" => 0x39,
        "CapsLock" => 0x3A, "F1" => 0x3B, "F2" => 0x3C, "F3" => 0x3D, "F4" => 0x3E, "F5" => 0x3F,
        "F6" => 0x40, "F7" => 0x41, "F8" => 0x42, "F9" => 0x43, "F10" => 0x44, "ScrollLock" => 0x46,
        "Numpad7" => 0x47, "Numpad8" => 0x48, "Numpad9" => 0x49, "NumpadSubtract" => 0x4A,
        "Numpad4" => 0x4B, "Numpad5" => 0x4C, "Numpad6" => 0x4D, "NumpadAdd" => 0x4E,
        "Numpad1" => 0x4F, "Numpad2" => 0x50, "Numpad3" => 0x51, "Numpad0" => 0x52,
        "NumpadDecimal" => 0x53, "IntlBackslash" => 0x56, "F11" => 0x57, "F12" => 0x58,
        "F13" => 0x64, "F14" => 0x65, "F15" => 0x66, "F16" => 0x67, "F17" => 0x68, "F18" => 0x69,
        "F19" => 0x6A, "F20" => 0x6B, "F21" => 0x6C, "F22" => 0x6D, "F23" => 0x6E, "F24" => 0x76,
        "IntlRo" => 0x73, "NumpadComma" => 0x7E,
        "NumpadEnter" => EXT | 0x1C, "ControlRight" => EXT | 0x1D, "NumpadDivide" => EXT | 0x35,
        "AltRight" => EXT | 0x38, "NumLock" => EXT | 0x45, "Home" => EXT | 0x47,
        "ArrowUp" => EXT | 0x48, "PageUp" => EXT | 0x49, "ArrowLeft" => EXT | 0x4B,
        "ArrowRight" => EXT | 0x4D, "End" => EXT | 0x4F, "ArrowDown" => EXT | 0x50,
        "PageDown" => EXT | 0x51, "Insert" => EXT | 0x52, "Delete" => EXT | 0x53,
        "MetaLeft" => EXT | 0x5B, "MetaRight" => EXT | 0x5C, "ContextMenu" => EXT | 0x5D,
        "AudioVolumeMute" => EXT | 0x20, "AudioVolumeDown" => EXT | 0x2E, "AudioVolumeUp" => EXT | 0x30,
        "MediaTrackNext" => EXT | 0x19, "MediaTrackPrevious" => EXT | 0x10, "MediaPlayPause" => EXT | 0x22,
        _ => return None,
    })
}

/// Conta quantas ações seguram cada tecla, para que uma não solte a tecla da outra.
#[derive(Default)]
pub struct Keyboard {
    held: HashMap<u16, u32>,
}

impl Keyboard {
    pub fn press(&mut self, keys: &[String]) {
        send(&self.pressed(keys));
    }

    pub fn release(&mut self, keys: &[String]) {
        send(&self.released(keys));
    }

    fn pressed(&mut self, keys: &[String]) -> Vec<(u16, bool)> {
        let mut out = Vec::new();
        for scan in keys.iter().filter_map(|k| scan_code(k)) {
            let count = self.held.entry(scan).or_default();
            *count += 1;
            if *count == 1 {
                out.push((scan, true));
            }
        }
        out
    }

    fn released(&mut self, keys: &[String]) -> Vec<(u16, bool)> {
        let mut out = Vec::new();
        for scan in keys.iter().rev().filter_map(|k| scan_code(k)) {
            if let Some(count) = self.held.get_mut(&scan) {
                *count -= 1;
                if *count == 0 {
                    self.held.remove(&scan);
                    out.push((scan, false));
                }
            }
        }
        out
    }
}

impl Drop for Keyboard {
    fn drop(&mut self) {
        send(&self.held.keys().map(|&scan| (scan, false)).collect::<Vec<_>>());
    }
}

fn send(events: &[(u16, bool)]) {
    if events.is_empty() {
        return;
    }
    let inputs: Vec<INPUT> = events
        .iter()
        .map(|&(scan, down)| {
            let mut flags = KEYEVENTF_SCANCODE;
            if scan & EXT != 0 {
                flags |= KEYEVENTF_EXTENDEDKEY;
            }
            if !down {
                flags |= KEYEVENTF_KEYUP;
            }
            let ki = KEYBDINPUT { wVk: 0, wScan: scan & 0xFF, dwFlags: flags, time: 0, dwExtraInfo: 0 };
            INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki } }
        })
        .collect();
    // SAFETY: ponteiro e tamanho vêm do mesmo vetor.
    let sent = unsafe { SendInput(inputs.len() as u32, inputs.as_ptr(), size_of::<INPUT>() as i32) };
    if sent as usize != inputs.len() {
        eprintln!("SendInput: {}", std::io::Error::last_os_error());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(k: &[&str]) -> Vec<String> {
        k.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn shared_key_is_released_only_by_the_last_action() {
        let mut kb = Keyboard::default();
        assert_eq!(kb.pressed(&keys(&["ControlLeft", "KeyP"])), [(0x1D, true), (0x19, true)]);
        assert_eq!(kb.pressed(&keys(&["ControlLeft"])), []);
        assert_eq!(kb.released(&keys(&["ControlLeft", "KeyP"])), [(0x19, false)]);
        assert_eq!(kb.released(&keys(&["ControlLeft"])), [(0x1D, false)]);
        assert_eq!(kb.released(&keys(&["ControlLeft"])), []);
    }

    /// Envia F24 de verdade e confirma no estado do teclado do Windows.
    #[test]
    fn windows_receives_the_key() {
        let is_down = || {
            std::thread::sleep(std::time::Duration::from_millis(50));
            unsafe { GetAsyncKeyState(i32::from(VK_F24)) < 0 }
        };
        let mut kb = Keyboard::default();
        kb.press(&keys(&["F24"]));
        let down = is_down();
        kb.release(&keys(&["F24"]));
        assert!(down, "a tecla não chegou ao Windows");
        assert!(!is_down(), "a tecla ficou presa");
    }
}
