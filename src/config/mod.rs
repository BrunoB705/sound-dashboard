pub mod schema;

pub use schema::{AppConfig, DeviceAliases, HotkeyAction, HotkeyBinding, Profile, RouteTarget};

use std::fs;
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("No se pudo crear la carpeta de configuración: {0}")]
    Io(#[from] std::io::Error),
    #[error("Error leyendo/guardando config.json: {0}")]
    Json(#[from] serde_json::Error),
}

pub fn config_path() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("SoundDashboard").join("config.json")
}

pub fn load_config() -> (AppConfig, Option<String>) {
    let path = config_path();
    if !path.exists() {
        let cfg = AppConfig::default();
        let warn = save_config(&cfg).err().map(|e| e.to_string());
        return (cfg, warn);
    }

    match fs::read_to_string(&path).and_then(|s| {
        serde_json::from_str::<AppConfig>(&s)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
    }) {
        Ok(mut cfg) => {
            // Migración suave: si el usuario ya tenía config.json sin perfiles Bluetooth, los agregamos
            let mut migrated = false;
            let has_bt = cfg.profiles.iter().any(|p| {
                p.default_device == Some(RouteTarget::Bluetooth)
                    && p.route_all_to == Some(RouteTarget::Bluetooth)
            });
            if !has_bt {
                cfg.profiles.push(Profile {
                    name: "Solo Bluetooth".to_string(),
                    default_device: Some(RouteTarget::Bluetooth),
                    app_routes: std::collections::BTreeMap::new(),
                    route_all_to: Some(RouteTarget::Bluetooth),
                });
                migrated = true;
            }
            let has_spk_bt = cfg.profiles.iter().any(|p| {
                let low = p.name.to_lowercase();
                (low.contains("parlante") && low.contains("bluetooth")) || low == "p+b"
            });
            if !has_spk_bt {
                let mut spk_bt_routes = std::collections::BTreeMap::new();
                spk_bt_routes.insert("chrome.exe".to_string(), RouteTarget::Speakers);
                spk_bt_routes.insert("discord.exe".to_string(), RouteTarget::Bluetooth);
                cfg.profiles.push(Profile {
                    name: "Parlantes + Bluetooth".to_string(),
                    default_device: Some(RouteTarget::Bluetooth),
                    app_routes: spk_bt_routes,
                    route_all_to: None,
                });
                migrated = true;
            }
            // Migración: Windows entrega AltGr como Ctrl+Alt, así que Ctrl+Alt+dígito
            // secuestra caracteres como @ (AltGr+2), | (AltGr+1), # (AltGr+3), ~ (AltGr+4).
            // Agregamos Shift para liberar esos caracteres sin perder el atajo.
            for hk in cfg.hotkeys.iter_mut() {
                let is_digit = hk.key.len() == 1 && hk.key.chars().all(|c| c.is_ascii_digit());
                if hk.ctrl && hk.alt && !hk.shift && is_digit {
                    hk.shift = true;
                    migrated = true;
                }
            }
            if migrated {
                let _ = save_config(&cfg);
            }
            (cfg, None)
        }
        Err(err) => (
            AppConfig::default(),
            Some(format!("No se pudo leer config.json ({err}). Se usan valores por defecto.")),
        ),
    }
}

pub fn save_config(cfg: &AppConfig) -> Result<(), ConfigError> {
    let path = config_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp_path = path.with_extension("json.tmp");
    let data = serde_json::to_string_pretty(cfg)?;
    fs::write(&tmp_path, data)?;
    if path.exists() {
        let _ = fs::remove_file(&path);
    }
    fs::rename(&tmp_path, &path)?;
    Ok(())
}
