use crate::config::RouteTarget;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AudioError {
    #[error("Error de API de audio de Windows: {0}")]
    Com(#[from] windows::core::Error),
    #[error("Dispositivo no encontrado: {0}")]
    DeviceNotFound(String),
    #[error("Sesión de audio no encontrada para {0}")]
    SessionNotFound(String),
    #[error("No se pudo cambiar el enrutamiento de audio: {0}")]
    Routing(String),
}

#[derive(Debug, Clone)]
pub struct AudioDevice {
    pub id: String,
    pub name: String,
    pub volume: u8,
    pub muted: bool,
    pub is_default: bool,
}

#[derive(Debug, Clone)]
pub struct AppSession {
    pub pid: u32,
    pub exe_name: String,
    pub display_name: String,
    pub volume: u8,
    pub muted: bool,
    pub is_playing: bool,
    pub route: RouteTarget,
    #[allow(dead_code)]
    pub persisted_device_id: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct AudioSnapshot {
    pub devices: Vec<AudioDevice>,
    pub default_device_id: Option<String>,
    pub speakers_id: Option<String>,
    pub headphones_id: Option<String>,
    pub bluetooth_id: Option<String>,
    pub sessions: Vec<AppSession>,
    pub routing_supported: bool,
    pub last_warning: Option<String>,
}

impl AudioSnapshot {
    pub fn find_device(&self, id: &Option<String>) -> Option<&AudioDevice> {
        let target = id.as_deref()?;
        self.devices.iter().find(|d| d.id == target)
    }

    pub fn speakers(&self) -> Option<&AudioDevice> {
        self.find_device(&self.speakers_id)
    }

    pub fn headphones(&self) -> Option<&AudioDevice> {
        self.find_device(&self.headphones_id)
    }

    pub fn bluetooth(&self) -> Option<&AudioDevice> {
        self.find_device(&self.bluetooth_id)
    }
}
