use windows::core::PCWSTR;
use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, DestroyMenu, GetCursorPos, LoadIconW, SetForegroundWindow,
    TrackPopupMenu, IDI_APPLICATION, MF_SEPARATOR, MF_STRING, TPM_BOTTOMALIGN, TPM_LEFTALIGN,
    TPM_RETURNCMD, WM_APP,
};

pub const WM_TRAYICON: u32 = WM_APP + 10;
pub const CMD_SHOW: usize = 1001;
pub const CMD_EXIT: usize = 1002;
pub const CMD_PROFILE_BASE: usize = 2000;

pub struct TrayIcon {
    data: NOTIFYICONDATAW,
}

impl TrayIcon {
    pub fn add(hwnd: HWND, tooltip: &str) -> Result<Self, windows::core::Error> {
        let hinstance = unsafe { windows::Win32::System::LibraryLoader::GetModuleHandleW(None).unwrap_or_default() };
        let hicon = unsafe {
            LoadIconW(hinstance, PCWSTR(1 as *const u16))
                .or_else(|_| LoadIconW(None, IDI_APPLICATION))?
        };
        let mut data = NOTIFYICONDATAW {
            cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: hwnd,
            uID: 1,
            uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
            uCallbackMessage: WM_TRAYICON,
            hIcon: hicon,
            ..Default::default()
        };

        let tip_utf16: Vec<u16> = tooltip.encode_utf16().collect();
        let copy_len = tip_utf16.len().min(data.szTip.len() - 1);
        data.szTip[..copy_len].copy_from_slice(&tip_utf16[..copy_len]);

        unsafe {
            let _ = Shell_NotifyIconW(NIM_ADD, &data);
        }
        Ok(Self { data })
    }
}

impl Drop for TrayIcon {
    fn drop(&mut self) {
        unsafe {
            let _ = Shell_NotifyIconW(NIM_DELETE, &self.data);
        }
    }
}

pub fn show_context_menu(hwnd: HWND, profile_names: &[String]) -> Option<usize> {
    unsafe {
        let menu = CreatePopupMenu().ok()?;

        let show_txt: Vec<u16> = "Abrir Sound Dashboard\0".encode_utf16().collect();
        let _ = AppendMenuW(menu, MF_STRING, CMD_SHOW, PCWSTR(show_txt.as_ptr()));

        if !profile_names.is_empty() {
            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
            for (idx, name) in profile_names.iter().enumerate() {
                let mut wide: Vec<u16> = name.encode_utf16().collect();
                wide.push(0);
                let _ = AppendMenuW(
                    menu,
                    MF_STRING,
                    CMD_PROFILE_BASE + idx,
                    PCWSTR(wide.as_ptr()),
                );
            }
        }

        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
        let exit_txt: Vec<u16> = "Salir\0".encode_utf16().collect();
        let _ = AppendMenuW(menu, MF_STRING, CMD_EXIT, PCWSTR(exit_txt.as_ptr()));

        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let _ = SetForegroundWindow(hwnd);
        let cmd = TrackPopupMenu(
            menu,
            TPM_LEFTALIGN | TPM_BOTTOMALIGN | TPM_RETURNCMD,
            pt.x,
            pt.y,
            0,
            hwnd,
            None,
        );
        let _ = DestroyMenu(menu);

        if cmd.0 > 0 {
            Some(cmd.0 as usize)
        } else {
            None
        }
    }
}
