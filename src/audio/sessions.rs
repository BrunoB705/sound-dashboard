use crate::audio::routing::get_persisted_app_endpoint;
use crate::audio::types::{AppSession, AudioError};
use crate::config::RouteTarget;
use std::collections::BTreeMap;
use std::path::Path;
use windows::core::{Interface, PWSTR};
use windows::Win32::Foundation::{CloseHandle, HANDLE, S_OK};
use windows::Win32::Media::Audio::Endpoints::IAudioMeterInformation;
use windows::Win32::Media::Audio::{
    eRender, AudioSessionStateActive, IAudioSessionControl2, IAudioSessionManager2,
    IMMDeviceEnumerator, ISimpleAudioVolume, DEVICE_STATE_ACTIVE,
};
use windows::Win32::System::Com::CLSCTX_ALL;
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};

fn process_exe_name(pid: u32) -> Option<String> {
    if pid == 0 {
        return None;
    }
    unsafe {
        let handle: HANDLE = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; 512];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_WIN32,
            PWSTR(buf.as_mut_ptr()),
            &mut len,
        )
        .is_ok();
        let _ = CloseHandle(handle);
        if !ok || len == 0 {
            return None;
        }
        let full = String::from_utf16_lossy(&buf[..len as usize]);
        let name = Path::new(&full)
            .file_name()
            .and_then(|n| n.to_str())
            .map(|s| s.to_string())?;
        Some(name)
    }
}

pub fn friendly_app_name(exe_name: &str) -> String {
    let low = exe_name.to_lowercase();
    match low.as_str() {
        "chrome.exe" => "Chrome".to_string(),
        "discord.exe" => "Discord".to_string(),
        "unity.exe" => "Unity".to_string(),
        "spotify.exe" => "Spotify".to_string(),
        "steam.exe" | "steamwebhelper.exe" => "Steam".to_string(),
        "obs64.exe" => "OBS".to_string(),
        "code.exe" => "VS Code".to_string(),
        "firefox.exe" => "Firefox".to_string(),
        "msedge.exe" => "Edge".to_string(),
        "brave.exe" => "Brave".to_string(),
        "vlc.exe" => "VLC".to_string(),
        "telegram.exe" => "Telegram".to_string(),
        _ => exe_name
            .strip_suffix(".exe")
            .or_else(|| exe_name.strip_suffix(".EXE"))
            .unwrap_or(exe_name)
            .to_string(),
    }
}

pub fn list_app_sessions(
    enumerator: &IMMDeviceEnumerator,
    speakers_id: &Option<String>,
    headphones_id: &Option<String>,
    bluetooth_id: &Option<String>,
) -> Result<Vec<AppSession>, AudioError> {
    let collection = unsafe { enumerator.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)? };
    let dev_count = unsafe { collection.GetCount()? };

    // Agrupamos por exe_name en minúsculas para evitar duplicados de la misma app en varios procesos/salidas.
    let mut by_exe: BTreeMap<String, AppSession> = BTreeMap::new();

    for i in 0..dev_count {
        let Ok(device) = (unsafe { collection.Item(i) }) else {
            continue;
        };
        let Ok(manager) = (unsafe { device.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None) }) else {
            continue;
        };
        let Ok(session_enum) = (unsafe { manager.GetSessionEnumerator() }) else {
            continue;
        };
        let Ok(count) = (unsafe { session_enum.GetCount() }) else {
            continue;
        };

        for j in 0..count {
            let Ok(ctrl) = (unsafe { session_enum.GetSession(j) }) else {
                continue;
            };
            let Ok(ctrl2) = ctrl.cast::<IAudioSessionControl2>() else {
                continue;
            };

            let is_system = unsafe { ctrl2.IsSystemSoundsSession() } == S_OK;
            if is_system {
                continue;
            }
            let is_system = unsafe { ctrl2.IsSystemSoundsSession() } == S_OK;
            if is_system {
                continue;
            }
            let Ok(pid) = (unsafe { ctrl2.GetProcessId() }) else {
                continue;
            };
            if pid == 0 {
                continue;
            }
            let Some(exe_name) = process_exe_name(pid) else {
                continue;
            };
            let key = exe_name.to_lowercase();

            let (volume, muted) = ctrl
                .cast::<ISimpleAudioVolume>()
                .and_then(|v| unsafe {
                    let s = v.GetMasterVolume()?;
                    let m = v.GetMute()?.as_bool();
                    Ok(((s.clamp(0.0, 1.0) * 100.0).round() as u8, m))
                })
                .unwrap_or((100, false));

            let state_active = unsafe { ctrl.GetState() }
                .map(|s| s == AudioSessionStateActive)
                .unwrap_or(false);
            let peak = ctrl
                .cast::<IAudioMeterInformation>()
                .and_then(|m| unsafe { m.GetPeakValue() })
                .unwrap_or(0.0);
            let is_playing = state_active && peak > 0.0005;

            if let Some(existing) = by_exe.get_mut(&key) {
                existing.is_playing |= is_playing;
                // Preferimos conservar el PID activo si la otra sesión está reproduciendo
                if is_playing {
                    existing.pid = pid;
                    existing.volume = volume;
                    existing.muted = muted;
                }
                continue;
            }

            let persisted_device_id = get_persisted_app_endpoint(pid).ok().flatten();
            let route = classify_route(&persisted_device_id, speakers_id, headphones_id, bluetooth_id);

            by_exe.insert(
                key,
                AppSession {
                    pid,
                    display_name: friendly_app_name(&exe_name),
                    exe_name,
                    volume,
                    muted,
                    is_playing,
                    route,
                    persisted_device_id,
                },
            );
        }
    }

    Ok(by_exe.into_values().collect())
}

fn classify_route(
    persisted: &Option<String>,
    speakers_id: &Option<String>,
    headphones_id: &Option<String>,
    bluetooth_id: &Option<String>,
) -> RouteTarget {
    let Some(id) = persisted.as_deref() else {
        return RouteTarget::Default;
    };
    if id.is_empty() {
        return RouteTarget::Default;
    }
    if speakers_id.as_deref().map(|s| id.contains(s) || s.contains(id)).unwrap_or(false) {
        return RouteTarget::Speakers;
    }
    if headphones_id.as_deref().map(|h| id.contains(h) || h.contains(id)).unwrap_or(false) {
        return RouteTarget::Headphones;
    }
    if bluetooth_id.as_deref().map(|b| id.contains(b) || b.contains(id)).unwrap_or(false) {
        return RouteTarget::Bluetooth;
    }
    RouteTarget::Default
}

pub fn set_app_volume(
    enumerator: &IMMDeviceEnumerator,
    exe_name: &str,
    volume: u8,
) -> Result<(), AudioError> {
    let target = exe_name.to_lowercase();
    let scalar = (volume.min(100) as f32) / 100.0;
    let mut updated = false;

    for_each_matching_session(enumerator, &target, |vol| unsafe {
        if vol.SetMasterVolume(scalar, std::ptr::null()).is_ok() {
            updated = true;
        }
    })?;

    if updated {
        Ok(())
    } else {
        Err(AudioError::SessionNotFound(exe_name.to_string()))
    }
}

pub fn set_app_mute(
    enumerator: &IMMDeviceEnumerator,
    exe_name: &str,
    muted: bool,
) -> Result<(), AudioError> {
    let target = exe_name.to_lowercase();
    let mut updated = false;

    for_each_matching_session(enumerator, &target, |vol| unsafe {
        if vol.SetMute(muted, std::ptr::null()).is_ok() {
            updated = true;
        }
    })?;

    if updated {
        Ok(())
    } else {
        Err(AudioError::SessionNotFound(exe_name.to_string()))
    }
}

fn for_each_matching_session<F: FnMut(&ISimpleAudioVolume)>(
    enumerator: &IMMDeviceEnumerator,
    target_exe_low: &str,
    mut f: F,
) -> Result<(), AudioError> {
    let collection = unsafe { enumerator.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)? };
    let dev_count = unsafe { collection.GetCount()? };

    for i in 0..dev_count {
        let Ok(device) = (unsafe { collection.Item(i) }) else {
            continue;
        };
        let Ok(manager) = (unsafe { device.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None) }) else {
            continue;
        };
        let Ok(session_enum) = (unsafe { manager.GetSessionEnumerator() }) else {
            continue;
        };
        let Ok(count) = (unsafe { session_enum.GetCount() }) else {
            continue;
        };

        for j in 0..count {
            let Ok(ctrl) = (unsafe { session_enum.GetSession(j) }) else {
                continue;
            };
            let Ok(ctrl2) = ctrl.cast::<IAudioSessionControl2>() else {
                continue;
            };
            let is_system = unsafe { ctrl2.IsSystemSoundsSession() } == S_OK;
            if is_system {
                continue;
            }
            let Ok(pid) = (unsafe { ctrl2.GetProcessId() }) else {
                continue;
            };
            let Some(name) = process_exe_name(pid) else {
                continue;
            };
            if name.to_lowercase() == target_exe_low {
                if let Ok(vol) = ctrl.cast::<ISimpleAudioVolume>() {
                    f(&vol);
                }
            }
        }
    }
    Ok(())
}
