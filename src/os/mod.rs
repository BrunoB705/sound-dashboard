pub mod hotkeys;
pub mod tray;

use crate::audio::events::WakeCallback;
use crate::config::{HotkeyAction, HotkeyBinding};
use hotkeys::RegisteredHotkeys;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::thread;
use tray::{show_context_menu, TrayIcon, CMD_EXIT, CMD_PROFILE_BASE, CMD_SHOW, WM_TRAYICON};
use windows::core::PCWSTR;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, PostMessageW,
    PostQuitMessage, RegisterClassW, TranslateMessage, CREATESTRUCTW, GWLP_USERDATA,
    GetWindowLongPtrW, MSG, SetWindowLongPtrW, WINDOW_EX_STYLE, WM_APP, WM_DESTROY, WM_HOTKEY,
    WM_LBUTTONDBLCLK, WM_LBUTTONUP, WM_NCCREATE, WM_RBUTTONUP, WNDCLASSW, WS_OVERLAPPED,
};

pub const WM_RELOAD_HOTKEYS: u32 = WM_APP + 20;

#[derive(Debug, Clone)]
pub enum OsEvent {
    ShowWindow,
    ExitApp,
    Hotkey(HotkeyAction),
    ApplyProfile(usize),
    HotkeyWarnings(Vec<String>),
}

struct SharedOsState {
    tx: Sender<OsEvent>,
    wake: WakeCallback,
    bindings: Mutex<Vec<HotkeyBinding>>,
    profile_names: Mutex<Vec<String>>,
    hotkeys: Mutex<Option<RegisteredHotkeys>>,
}

pub struct OsLoopHandle {
    hwnd: isize,
    shared: Arc<SharedOsState>,
}

impl OsLoopHandle {
    pub fn update_bindings(&self, bindings: Vec<HotkeyBinding>, profile_names: Vec<String>) {
        if let Ok(mut b) = self.shared.bindings.lock() {
            *b = bindings;
        }
        if let Ok(mut p) = self.shared.profile_names.lock() {
            *p = profile_names;
        }
        unsafe {
            let _ = PostMessageW(HWND(self.hwnd as *mut _), WM_RELOAD_HOTKEYS, WPARAM(0), LPARAM(0));
        }
    }
}

pub fn spawn_os_loop(
    tx: Sender<OsEvent>,
    wake: WakeCallback,
    initial_bindings: Vec<HotkeyBinding>,
    initial_profiles: Vec<String>,
) -> Option<OsLoopHandle> {
    let (hwnd_tx, hwnd_rx) = std::sync::mpsc::channel();
    let shared = Arc::new(SharedOsState {
        tx,
        wake,
        bindings: Mutex::new(initial_bindings),
        profile_names: Mutex::new(initial_profiles),
        hotkeys: Mutex::new(None),
    });
    let shared_thread = shared.clone();

    thread::spawn(move || unsafe {
        let class_name: Vec<u16> = "SoundDashboardHiddenWnd\0".encode_utf16().collect();
        let hinstance = GetModuleHandleW(None).unwrap_or_default();

        let wc = WNDCLASSW {
            lpfnWndProc: Some(wnd_proc),
            hInstance: hinstance.into(),
            lpszClassName: PCWSTR(class_name.as_ptr()),
            ..Default::default()
        };
        RegisterClassW(&wc);

        let raw_state = Arc::into_raw(shared_thread.clone()) as *const _;
        let Ok(hwnd) = CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            PCWSTR(class_name.as_ptr()),
            PCWSTR::null(),
            WS_OVERLAPPED,
            0,
            0,
            0,
            0,
            None,
            None,
            hinstance,
            Some(raw_state),
        ) else {
            let _ = Arc::from_raw(raw_state as *const SharedOsState);
            let _ = hwnd_tx.send(0);
            return;
        };

        let _tray = TrayIcon::add(hwnd, "Sound Dashboard");

        // Registrar hotkeys iniciales
        reload_hotkeys(hwnd, &shared_thread);

        let _ = hwnd_tx.send(hwnd.0 as isize);

        // Loop bloqueante (0% CPU en reposo)
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        // Liberar Arc guardado en GWLP_USERDATA
        let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const SharedOsState;
        if !ptr.is_null() {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            let _ = Arc::from_raw(ptr);
        }
    });

    let hwnd = hwnd_rx.recv().ok()?;
    if hwnd == 0 {
        return None;
    }
    Some(OsLoopHandle { hwnd, shared })
}

fn reload_hotkeys(hwnd: HWND, state: &SharedOsState) {
    if let Ok(mut guard) = state.hotkeys.lock() {
        if let Some(mut old) = guard.take() {
            old.clear();
        }
        let bindings = state.bindings.lock().map(|b| b.clone()).unwrap_or_default();
        let (reg, warnings) = RegisteredHotkeys::register_all(hwnd, &bindings);
        *guard = Some(reg);
        if !warnings.is_empty() {
            let _ = state.tx.send(OsEvent::HotkeyWarnings(warnings));
            (state.wake)();
        }
    }
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_NCCREATE {
        let cs = &*(lparam.0 as *const CREATESTRUCTW);
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, cs.lpCreateParams as isize);
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }

    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const SharedOsState;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let state = &*ptr;

    match msg {
        WM_HOTKEY => {
            let id = wparam.0 as i32;
            let action = state
                .hotkeys
                .lock()
                .ok()
                .and_then(|g| g.as_ref().and_then(|h| h.action_for(id)));
            if let Some(act) = action {
                let _ = state.tx.send(OsEvent::Hotkey(act));
                (state.wake)();
            }
            LRESULT(0)
        }
        WM_RELOAD_HOTKEYS => {
            reload_hotkeys(hwnd, state);
            LRESULT(0)
        }
        WM_TRAYICON => {
            let event = (lparam.0 & 0xFFFF) as u32;
            match event {
                WM_LBUTTONUP | WM_LBUTTONDBLCLK => {
                    let _ = state.tx.send(OsEvent::ShowWindow);
                    (state.wake)();
                }
                WM_RBUTTONUP => {
                    let names = state
                        .profile_names
                        .lock()
                        .map(|n| n.clone())
                        .unwrap_or_default();
                    if let Some(cmd) = show_context_menu(hwnd, &names) {
                        if cmd == CMD_SHOW {
                            let _ = state.tx.send(OsEvent::ShowWindow);
                        } else if cmd == CMD_EXIT {
                            let _ = state.tx.send(OsEvent::ExitApp);
                        } else if cmd >= CMD_PROFILE_BASE {
                            let idx = cmd - CMD_PROFILE_BASE;
                            let _ = state.tx.send(OsEvent::ApplyProfile(idx));
                        }
                        (state.wake)();
                    }
                }
                _ => {}
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
