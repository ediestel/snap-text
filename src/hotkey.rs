use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use global_hotkey::GlobalHotKeyManager;

use crate::SnapTextError;

/// Manages global hotkey registration and events.
pub struct HotkeyManager {
    manager: GlobalHotKeyManager,
    hotkey_id: u32,
}

impl HotkeyManager {
    pub fn new(hotkey_str: &str) -> crate::Result<Self> {
        let manager =
            GlobalHotKeyManager::new().map_err(|e| SnapTextError::Hotkey(e.to_string()))?;

        let hotkey = parse_hotkey(hotkey_str)?;
        let hotkey_id = hotkey.id();

        manager
            .register(hotkey)
            .map_err(|e| SnapTextError::Hotkey(e.to_string()))?;

        tracing::info!("Registered global hotkey: {}", hotkey_str);

        Ok(Self {
            manager,
            hotkey_id,
        })
    }

    pub fn hotkey_id(&self) -> u32 {
        self.hotkey_id
    }
}

impl Drop for HotkeyManager {
    fn drop(&mut self) {
        // GlobalHotKeyManager handles cleanup on drop
        let _ = &self.manager;
    }
}

/// Parse a hotkey string like "CmdOrCtrl+Shift+2" into a HotKey.
fn parse_hotkey(s: &str) -> crate::Result<HotKey> {
    let parts: Vec<&str> = s.split('+').map(str::trim).collect();

    let mut modifiers = Modifiers::empty();
    let mut code = None;

    for part in &parts {
        match part.to_lowercase().as_str() {
            "cmd" | "cmdorctrl" | "super" | "meta" => modifiers |= Modifiers::META,
            "ctrl" | "control" => modifiers |= Modifiers::CONTROL,
            "shift" => modifiers |= Modifiers::SHIFT,
            "alt" | "option" => modifiers |= Modifiers::ALT,
            "1" => code = Some(Code::Digit1),
            "2" => code = Some(Code::Digit2),
            "3" => code = Some(Code::Digit3),
            "4" => code = Some(Code::Digit4),
            "5" => code = Some(Code::Digit5),
            k if k.len() == 1 && k.chars().next().unwrap().is_ascii_alphabetic() => {
                let c = k.chars().next().unwrap().to_ascii_uppercase();
                code = Some(match c {
                    'A' => Code::KeyA,
                    'B' => Code::KeyB,
                    'C' => Code::KeyC,
                    'D' => Code::KeyD,
                    'E' => Code::KeyE,
                    'F' => Code::KeyF,
                    'G' => Code::KeyG,
                    'H' => Code::KeyH,
                    'I' => Code::KeyI,
                    'J' => Code::KeyJ,
                    'K' => Code::KeyK,
                    'L' => Code::KeyL,
                    'M' => Code::KeyM,
                    'N' => Code::KeyN,
                    'O' => Code::KeyO,
                    'P' => Code::KeyP,
                    'Q' => Code::KeyQ,
                    'R' => Code::KeyR,
                    'S' => Code::KeyS,
                    'T' => Code::KeyT,
                    'U' => Code::KeyU,
                    'V' => Code::KeyV,
                    'W' => Code::KeyW,
                    'X' => Code::KeyX,
                    'Y' => Code::KeyY,
                    'Z' => Code::KeyZ,
                    _ => return Err(SnapTextError::Hotkey(format!("Unknown key: {}", k))),
                });
            }
            other => return Err(SnapTextError::Hotkey(format!("Unknown modifier: {}", other))),
        }
    }

    let code = code.ok_or_else(|| SnapTextError::Hotkey("No key code found in hotkey string".into()))?;

    Ok(HotKey::new(Some(modifiers), code))
}
