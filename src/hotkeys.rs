//! Global soundboard hotkeys. A low-level hook observes keys without consuming them, so
//! bound keys keep working in games and other applications.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{mpsc, Mutex, OnceLock};
use std::thread;

use serde_json::{json, Map, Value};
use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetMessageW, SetWindowsHookExW, KBDLLHOOKSTRUCT, MSG, WH_KEYBOARD_LL, WM_KEYDOWN, WM_SYSKEYDOWN,
};

use crate::config::{read_json, write_json};
use crate::util::{exe_dir, lock};

/// Modifier bits as returned by `VkKeyScanW`.
const SHIFT: u8 = 1;
const CTRL: u8 = 2;
const ALT: u8 = 4;

struct Binding {
    keys: Vec<u16>,
    modifiers: u8,
    sound: String,
}

static ACTIVE: Mutex<Vec<Binding>> = Mutex::new(Vec::new());
static TRIGGER: OnceLock<mpsc::Sender<String>> = OnceLock::new();
/// Key that is currently held, to ignore auto-repeat.
static HELD: AtomicU32 = AtomicU32::new(0);

pub struct Hotkeys {
    path: PathBuf,
    /// Key name -> sound file, in the format of `keybinds.json`.
    bindings: Mutex<Map<String, Value>>,
}

impl Hotkeys {
    pub fn new(on_trigger: impl Fn(&str) + Send + 'static) -> Self {
        let path = exe_dir().join("keybinds.json");
        let bindings = match read_json(&path) {
            Some(Value::Object(map)) => map,
            _ => Map::new(),
        };
        activate(&bindings);

        let (tx, rx) = mpsc::channel::<String>();
        if TRIGGER.set(tx).is_ok() {
            thread::spawn(move || rx.iter().for_each(|sound| on_trigger(&sound)));
            thread::spawn(|| unsafe {
                if let Err(e) = SetWindowsHookExW(WH_KEYBOARD_LL, Some(hook), None, 0) {
                    eprintln!("Global hotkeys unavailable: {e}");
                    return;
                }
                let mut msg = MSG::default();
                while GetMessageW(&mut msg, None, 0, 0).0 > 0 {}
            });
        }
        Self { path, bindings: Mutex::new(bindings) }
    }

    pub fn all(&self) -> Value {
        Value::Object(lock(&self.bindings).clone())
    }

    /// Binds `key`, replacing any other key of the same sound.
    pub fn set(&self, key: &str, sound: &str) {
        self.update(|map| {
            map.retain(|_, v| v != sound);
            map.insert(key.into(), json!(sound));
        });
    }

    pub fn remove(&self, key: &str) {
        self.update(|map| {
            map.shift_remove(key);
        });
    }

    fn update(&self, change: impl FnOnce(&mut Map<String, Value>)) {
        let mut map = lock(&self.bindings);
        change(&mut map);
        activate(&map);
        if let Err(e) = write_json(&self.path, &Value::Object(map.clone())) {
            eprintln!("Error saving keybinds.json: {e}");
        }
    }
}

fn activate(map: &Map<String, Value>) {
    *lock(&ACTIVE) = map
        .iter()
        .filter_map(|(key, sound)| {
            let (keys, modifiers) = parse_key(key)?;
            Some(Binding { keys, modifiers, sound: sound.as_str()?.into() })
        })
        .collect();
}

/// Translates a lower-cased DOM `KeyboardEvent.key` into virtual keys and modifiers.
fn parse_key(key: &str) -> Option<(Vec<u16>, u8)> {
    let mut chars = key.chars();
    if let (Some(c), None) = (chars.next(), chars.next()) {
        if c == ' ' {
            return Some((vec![VK_SPACE.0], 0));
        }
        let mut unit = [0u16; 2];
        let [unit] = c.encode_utf16(&mut unit) else {
            return None;
        };
        let scan = unsafe { VkKeyScanW(*unit) };
        let numpad = match c {
            '0'..='9' => Some(VK_NUMPAD0.0 + (c as u16 - '0' as u16)),
            '+' => Some(VK_ADD.0),
            '-' => Some(VK_SUBTRACT.0),
            '*' => Some(VK_MULTIPLY.0),
            '/' => Some(VK_DIVIDE.0),
            _ => None,
        };
        if scan == -1 {
            return numpad.map(|n| (vec![n], 0));
        }
        let modifiers = (scan >> 8) as u8 & (SHIFT | CTRL | ALT);
        let mut keys = vec![scan as u16 & 0xff];
        keys.extend(numpad);
        return Some((keys, modifiers));
    }
    if let Some(n) = key.strip_prefix('f').and_then(|n| n.parse::<u16>().ok()) {
        return (1..=24).contains(&n).then(|| (vec![VK_F1.0 + n - 1], 0));
    }
    let keys = match key {
        "enter" => vec![VK_RETURN],
        "tab" => vec![VK_TAB],
        "space" => vec![VK_SPACE],
        "backspace" => vec![VK_BACK],
        "delete" => vec![VK_DELETE],
        "insert" => vec![VK_INSERT],
        "home" => vec![VK_HOME],
        "end" => vec![VK_END],
        "pageup" => vec![VK_PRIOR],
        "pagedown" => vec![VK_NEXT],
        "arrowup" => vec![VK_UP],
        "arrowdown" => vec![VK_DOWN],
        "arrowleft" => vec![VK_LEFT],
        "arrowright" => vec![VK_RIGHT],
        "shift" => vec![VK_LSHIFT, VK_RSHIFT],
        "control" => vec![VK_LCONTROL, VK_RCONTROL],
        "alt" | "altgraph" => vec![VK_LMENU, VK_RMENU],
        "capslock" => vec![VK_CAPITAL],
        "numlock" => vec![VK_NUMLOCK],
        "scrolllock" => vec![VK_SCROLL],
        "pause" => vec![VK_PAUSE],
        "printscreen" => vec![VK_SNAPSHOT],
        "contextmenu" => vec![VK_APPS],
        "mediaplaypause" => vec![VK_MEDIA_PLAY_PAUSE],
        "mediatracknext" => vec![VK_MEDIA_NEXT_TRACK],
        "mediatrackprevious" => vec![VK_MEDIA_PREV_TRACK],
        "mediastop" => vec![VK_MEDIA_STOP],
        "audiovolumeup" => vec![VK_VOLUME_UP],
        "audiovolumedown" => vec![VK_VOLUME_DOWN],
        "audiovolumemute" => vec![VK_VOLUME_MUTE],
        _ => return None,
    };
    Some((keys.into_iter().map(|k| k.0).collect(), 0))
}

fn is_modifier(vk: u16) -> bool {
    (VK_LSHIFT.0..=VK_RMENU.0).contains(&vk)
}

fn matches(binding: &Binding, vk: u16, modifiers: u8) -> bool {
    binding.keys.contains(&vk) && (is_modifier(vk) || binding.modifiers == modifiers)
}

unsafe extern "system" fn hook(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 {
        let vk = unsafe { (*(lparam.0 as *const KBDLLHOOKSTRUCT)).vkCode };
        if matches!(wparam.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN) {
            if HELD.swap(vk, Ordering::Relaxed) != vk {
                on_key(vk as u16);
            }
        } else {
            let _ = HELD.compare_exchange(vk, 0, Ordering::Relaxed, Ordering::Relaxed);
        }
    }
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

fn on_key(vk: u16) {
    let down = |k: VIRTUAL_KEY, bit: u8| if unsafe { GetAsyncKeyState(k.0 as i32) } < 0 { bit } else { 0 };
    let modifiers = down(VK_SHIFT, SHIFT) | down(VK_CONTROL, CTRL) | down(VK_MENU, ALT);
    let sound = lock(&ACTIVE).iter().find(|b| matches(b, vk, modifiers)).map(|b| b.sound.clone());
    if let (Some(sound), Some(tx)) = (sound, TRIGGER.get()) {
        let _ = tx.send(sound);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dom_keys_map_to_virtual_keys() {
        assert_eq!(parse_key("f1"), Some((vec![VK_F1.0], 0)));
        assert_eq!(parse_key("f24"), Some((vec![VK_F24.0], 0)));
        assert_eq!(parse_key("f99"), None);
        assert_eq!(parse_key("arrowup"), Some((vec![VK_UP.0], 0)));
        assert!(parse_key("1").unwrap().0.contains(&VK_NUMPAD1.0));
        assert_eq!(parse_key("dead"), None);
        assert!(parse_key("f").is_some());
    }

    #[test]
    fn plain_binding_ignores_shortcuts() {
        let b = Binding { keys: vec![65], modifiers: 0, sound: String::new() };
        assert!(matches(&b, 65, 0));
        assert!(!matches(&b, 65, CTRL));
        assert!(!matches(&b, 66, 0));
    }
}
