use crate::config::{HotkeyAction, HotkeyBinding};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    RegisterHotKey, UnregisterHotKey, HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT,
    MOD_SHIFT, VK_0, VK_1, VK_2, VK_3, VK_4, VK_5, VK_6, VK_7, VK_8, VK_9, VK_A, VK_B, VK_C,
    VK_D, VK_DOWN, VK_E, VK_F, VK_F1, VK_F10, VK_F11, VK_F12, VK_F2, VK_F3, VK_F4, VK_F5, VK_F6,
    VK_F7, VK_F8, VK_F9, VK_G, VK_H, VK_I, VK_J, VK_K, VK_L, VK_LEFT, VK_M, VK_N, VK_O, VK_P,
    VK_Q, VK_R, VK_RIGHT, VK_S, VK_T, VK_U, VK_UP, VK_V, VK_W, VK_X, VK_Y, VK_Z,
};

pub fn key_name_to_vk(name: &str) -> Option<u32> {
    let vk = match name.trim().to_uppercase().as_str() {
        "UP" | "↑" => VK_UP,
        "DOWN" | "↓" => VK_DOWN,
        "LEFT" | "←" => VK_LEFT,
        "RIGHT" | "→" => VK_RIGHT,
        "0" => VK_0,
        "1" => VK_1,
        "2" => VK_2,
        "3" => VK_3,
        "4" => VK_4,
        "5" => VK_5,
        "6" => VK_6,
        "7" => VK_7,
        "8" => VK_8,
        "9" => VK_9,
        "A" => VK_A,
        "B" => VK_B,
        "C" => VK_C,
        "D" => VK_D,
        "E" => VK_E,
        "F" => VK_F,
        "G" => VK_G,
        "H" => VK_H,
        "I" => VK_I,
        "J" => VK_J,
        "K" => VK_K,
        "L" => VK_L,
        "M" => VK_M,
        "N" => VK_N,
        "O" => VK_O,
        "P" => VK_P,
        "Q" => VK_Q,
        "R" => VK_R,
        "S" => VK_S,
        "T" => VK_T,
        "U" => VK_U,
        "V" => VK_V,
        "W" => VK_W,
        "X" => VK_X,
        "Y" => VK_Y,
        "Z" => VK_Z,
        "F1" => VK_F1,
        "F2" => VK_F2,
        "F3" => VK_F3,
        "F4" => VK_F4,
        "F5" => VK_F5,
        "F6" => VK_F6,
        "F7" => VK_F7,
        "F8" => VK_F8,
        "F9" => VK_F9,
        "F10" => VK_F10,
        "F11" => VK_F11,
        "F12" => VK_F12,
        _ => return None,
    };
    Some(vk.0 as u32)
}

pub const SUPPORTED_KEYS: &[&str] = &[
    "Up", "Down", "Left", "Right", "M", "V", "S", "P", "A", "1", "2", "3", "4", "5", "F7", "F8",
    "F9", "F10", "F11", "F12",
];

pub struct RegisteredHotkeys {
    hwnd: isize,
    entries: Vec<(i32, HotkeyAction)>,
}

impl RegisteredHotkeys {
    pub fn register_all(hwnd: HWND, bindings: &[HotkeyBinding]) -> (Self, Vec<String>) {
        let mut entries = Vec::new();
        let mut warnings = Vec::new();

        for (idx, b) in bindings.iter().enumerate() {
            if !b.enabled {
                continue;
            }
            let Some(vk) = key_name_to_vk(&b.key) else {
                warnings.push(format!("Tecla no soportada: {}", b.key));
                continue;
            };
            let mut mods = MOD_NOREPEAT;
            if b.ctrl {
                mods |= MOD_CONTROL;
            }
            if b.alt {
                mods |= MOD_ALT;
            }
            if b.shift {
                mods |= MOD_SHIFT;
            }
            let id = (idx as i32) + 1;
            let ok = unsafe { RegisterHotKey(hwnd, id, HOT_KEY_MODIFIERS(mods.0), vk) }.is_ok();
            if ok {
                entries.push((id, b.action.clone()));
            } else {
                warnings.push(format!("Atajo ocupado o inválido: {}", b.display_combo()));
            }
        }

        (
            Self {
                hwnd: hwnd.0 as isize,
                entries,
            },
            warnings,
        )
    }

    pub fn action_for(&self, id: i32) -> Option<HotkeyAction> {
        self.entries
            .iter()
            .find(|(eid, _)| *eid == id)
            .map(|(_, a)| a.clone())
    }

    pub fn clear(&mut self) {
        let hwnd = HWND(self.hwnd as *mut _);
        for (id, _) in self.entries.drain(..) {
            unsafe {
                let _ = UnregisterHotKey(hwnd, id);
            }
        }
    }
}

impl Drop for RegisteredHotkeys {
    fn drop(&mut self) {
        self.clear();
    }
}
