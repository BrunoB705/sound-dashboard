pub mod devices;
pub mod events;
pub mod routing;
pub mod sessions;
pub mod types;

pub use types::{AppSession, AudioDevice, AudioError, AudioSnapshot};

use crate::config::{AppConfig, Profile, RouteTarget};
use devices::{
    create_enumerator, get_device_by_id, get_endpoint_volume, list_output_devices,
    resolve_alias_devices,
};
use events::{AudioEventGuard, WakeCallback};
use routing::{is_per_app_routing_available, set_default_audio_endpoint, set_persisted_app_endpoint};
use sessions::list_app_sessions;
use std::sync::mpsc::Sender;
use windows::Win32::Media::Audio::IMMDeviceEnumerator;

pub struct AudioEngine {
    enumerator: IMMDeviceEnumerator,
    routing_supported: bool,
    _event_guard: Option<AudioEventGuard>,
}

impl AudioEngine {
    pub fn new() -> Result<Self, AudioError> {
        let enumerator = create_enumerator()?;
        let routing_supported = is_per_app_routing_available();
        Ok(Self {
            enumerator,
            routing_supported,
            _event_guard: None,
        })
    }

    pub fn install_events(&mut self, tx: Sender<()>, wake: WakeCallback, device_ids: &[String]) {
        use windows::Win32::Media::Audio::IAudioSessionManager2;
        use windows::Win32::System::Com::CLSCTX_ALL;

        // Liberamos guard previo antes de registrar el nuevo
        self._event_guard = None;
        let mut endpoints = Vec::new();
        let mut managers = Vec::new();
        for id in device_ids {
            if let Ok(dev) = get_device_by_id(&self.enumerator, id) {
                if let Ok(ep) = get_endpoint_volume(&dev) {
                    endpoints.push(ep);
                }
                if let Ok(mgr) = unsafe { dev.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None) } {
                    managers.push(mgr);
                }
            }
        }
        if let Ok(guard) =
            AudioEventGuard::register(self.enumerator.clone(), tx, wake, endpoints, managers)
        {
            self._event_guard = Some(guard);
        }
    }

    pub fn snapshot(&self, cfg: &AppConfig) -> AudioSnapshot {
        let mut snap = AudioSnapshot {
            routing_supported: self.routing_supported,
            ..Default::default()
        };

        match list_output_devices(&self.enumerator) {
            Ok((devs, def_id)) => {
                let (spk, hp, bt) = resolve_alias_devices(&devs, &cfg.aliases);
                snap.devices = devs;
                snap.default_device_id = def_id;
                snap.speakers_id = spk;
                snap.headphones_id = hp;
                snap.bluetooth_id = bt;
            }
            Err(e) => {
                snap.last_warning = Some(e.to_string());
                return snap;
            }
        }

        match list_app_sessions(
            &self.enumerator,
            &snap.speakers_id,
            &snap.headphones_id,
            &snap.bluetooth_id,
        ) {
            Ok(mut sessions) => {
                // Ordenar por pines y luego por app_order guardado en config.json
                sessions.sort_by(|a, b| {
                    let a_key = a.exe_name.to_lowercase();
                    let b_key = b.exe_name.to_lowercase();
                    let a_pin = cfg.pinned_apps.contains(&a_key);
                    let b_pin = cfg.pinned_apps.contains(&b_key);
                    b_pin.cmp(&a_pin).then_with(|| {
                        let a_idx = cfg.app_order.iter().position(|x| x == &a_key).unwrap_or(usize::MAX);
                        let b_idx = cfg.app_order.iter().position(|x| x == &b_key).unwrap_or(usize::MAX);
                        a_idx.cmp(&b_idx).then_with(|| a.display_name.cmp(&b.display_name))
                    })
                });
                snap.sessions = sessions;
            }
            Err(e) => {
                snap.last_warning = Some(e.to_string());
            }
        }

        snap
    }

    pub fn set_device_volume(&self, device_id: &str, volume: u8) -> Result<(), AudioError> {
        devices::set_device_volume(&self.enumerator, device_id, volume)
    }

    pub fn set_device_mute(&self, device_id: &str, muted: bool) -> Result<(), AudioError> {
        devices::set_device_mute(&self.enumerator, device_id, muted)
    }

    pub fn set_default_device(&self, device_id: &str) -> Result<(), AudioError> {
        set_default_audio_endpoint(device_id)
    }

    pub fn set_app_volume(&self, exe_name: &str, volume: u8) -> Result<(), AudioError> {
        sessions::set_app_volume(&self.enumerator, exe_name, volume)
    }

    pub fn set_app_mute(&self, exe_name: &str, muted: bool) -> Result<(), AudioError> {
        sessions::set_app_mute(&self.enumerator, exe_name, muted)
    }

    pub fn set_app_route(
        &self,
        snap: &AudioSnapshot,
        exe_name: &str,
        route: RouteTarget,
    ) -> Result<(), AudioError> {
        let target_id = match route {
            RouteTarget::Default => None,
            RouteTarget::Speakers => Some(
                snap.speakers_id
                    .as_deref()
                    .ok_or_else(|| AudioError::DeviceNotFound("Parlantes".to_string()))?,
            ),
            RouteTarget::Headphones => Some(
                snap.headphones_id
                    .as_deref()
                    .ok_or_else(|| AudioError::DeviceNotFound("Auriculares".to_string()))?,
            ),
            RouteTarget::Bluetooth => Some(
                snap.bluetooth_id
                    .as_deref()
                    .ok_or_else(|| AudioError::DeviceNotFound("Bluetooth".to_string()))?,
            ),
        };

        let target_low = exe_name.to_lowercase();
        let pids: Vec<u32> = snap
            .sessions
            .iter()
            .filter(|s| s.exe_name.to_lowercase() == target_low)
            .map(|s| s.pid)
            .collect();

        if pids.is_empty() {
            return Err(AudioError::SessionNotFound(exe_name.to_string()));
        }

        for pid in pids {
            set_persisted_app_endpoint(pid, target_id)?;
        }
        Ok(())
    }

    pub fn apply_profile(
        &self,
        snap: &AudioSnapshot,
        profile: &Profile,
    ) -> Result<Vec<String>, AudioError> {
        let mut warnings = Vec::new();

        if let Some(def) = profile.default_device {
            let def_id = match def {
                RouteTarget::Speakers => snap.speakers_id.as_deref(),
                RouteTarget::Headphones => snap.headphones_id.as_deref(),
                RouteTarget::Bluetooth => snap.bluetooth_id.as_deref(),
                RouteTarget::Default => None,
            };
            if let Some(id) = def_id {
                if let Err(e) = self.set_default_device(id) {
                    warnings.push(e.to_string());
                }
            }
        }

        if let Some(all_to) = profile.route_all_to {
            for s in &snap.sessions {
                if let Err(e) = self.set_app_route(snap, &s.exe_name, all_to) {
                    warnings.push(format!("{}: {e}", s.display_name));
                }
            }
        }

        for (exe, route) in &profile.app_routes {
            if snap.sessions.iter().any(|s| s.exe_name.eq_ignore_ascii_case(exe)) {
                if let Err(e) = self.set_app_route(snap, exe, *route) {
                    warnings.push(format!("{exe}: {e}"));
                }
            }
        }

        Ok(warnings)
    }
}
