use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RouteTarget {
    Default,
    Speakers,
    Headphones,
    Bluetooth,
}

impl RouteTarget {
    pub fn short_label(self) -> &'static str {
        match self {
            Self::Default => "D",
            Self::Speakers => "P",
            Self::Headphones => "A",
            Self::Bluetooth => "B",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Default => "Predeterminado",
            Self::Speakers => "Parlantes",
            Self::Headphones => "Auriculares",
            Self::Bluetooth => "Bluetooth",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceAlias {
    pub label: String,
    #[serde(default)]
    pub device_id: Option<String>,
    #[serde(default)]
    pub name_hint: String,
}

fn default_bt_alias() -> DeviceAlias {
    DeviceAlias {
        label: "Bluetooth".to_string(),
        device_id: None,
        name_hint: "Bluetooth".to_string(),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceAliases {
    pub speakers: DeviceAlias,
    pub headphones: DeviceAlias,
    #[serde(default = "default_bt_alias")]
    pub bluetooth: DeviceAlias,
}

impl Default for DeviceAliases {
    fn default() -> Self {
        Self {
            speakers: DeviceAlias {
                label: "Parlantes".to_string(),
                device_id: None,
                name_hint: "Sistema".to_string(),
            },
            headphones: DeviceAlias {
                label: "Auriculares".to_string(),
                device_id: None,
                name_hint: "Auriculares USB".to_string(),
            },
            bluetooth: default_bt_alias(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Profile {
    pub name: String,
    #[serde(default)]
    pub default_device: Option<RouteTarget>,
    #[serde(default)]
    pub app_routes: BTreeMap<String, RouteTarget>,
    #[serde(default)]
    pub route_all_to: Option<RouteTarget>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum HotkeyAction {
    SpeakersVolUp,
    SpeakersVolDown,
    SpeakersMute,
    HeadphonesVolUp,
    HeadphonesVolDown,
    HeadphonesMute,
    ApplyProfile { index: usize },
}

impl HotkeyAction {
    pub fn label(&self, profiles: &[Profile]) -> String {
        match self {
            Self::SpeakersVolUp => "Subir Parlantes (+5%)".to_string(),
            Self::SpeakersVolDown => "Bajar Parlantes (−5%)".to_string(),
            Self::SpeakersMute => "Mutear Parlantes".to_string(),
            Self::HeadphonesVolUp => "Subir Auriculares (+5%)".to_string(),
            Self::HeadphonesVolDown => "Bajar Auriculares (−5%)".to_string(),
            Self::HeadphonesMute => "Mutear Auriculares".to_string(),
            Self::ApplyProfile { index } => profiles
                .get(*index)
                .map(|p| format!("Perfil: {}", p.name))
                .unwrap_or_else(|| format!("Perfil #{}", index + 1)),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HotkeyBinding {
    pub enabled: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub key: String,
    pub action: HotkeyAction,
}

impl HotkeyBinding {
    pub fn display_combo(&self) -> String {
        let mut parts = Vec::new();
        if self.ctrl {
            parts.push("Ctrl");
        }
        if self.alt {
            parts.push("Alt");
        }
        if self.shift {
            parts.push("Shift");
        }
        parts.push(self.key.as_str());
        parts.join(" + ")
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub aliases: DeviceAliases,
    pub profiles: Vec<Profile>,
    pub hotkeys: Vec<HotkeyBinding>,
    pub active_profile: Option<usize>,
    pub app_order: Vec<String>,
    pub pinned_apps: Vec<String>,
    pub masters_collapsed: bool,
    pub compact_mode: bool,
    pub active_only: bool,
    pub start_minimized: bool,
    pub mini_mode: bool,
    pub mini_always_on_top: bool,
    pub volume_step: u8,
}

impl Default for AppConfig {
    fn default() -> Self {
        let mut music_routes = BTreeMap::new();
        music_routes.insert("chrome.exe".to_string(), RouteTarget::Speakers);
        music_routes.insert("discord.exe".to_string(), RouteTarget::Headphones);

        Self {
            aliases: DeviceAliases::default(),
            profiles: vec![
                Profile {
                    name: "Música + Discord".to_string(),
                    default_device: Some(RouteTarget::Headphones),
                    app_routes: music_routes,
                    route_all_to: None,
                },
                Profile {
                    name: "Todo Auriculares".to_string(),
                    default_device: Some(RouteTarget::Headphones),
                    app_routes: BTreeMap::new(),
                    route_all_to: Some(RouteTarget::Headphones),
                },
                Profile {
                    name: "Solo Parlantes".to_string(),
                    default_device: Some(RouteTarget::Speakers),
                    app_routes: BTreeMap::new(),
                    route_all_to: Some(RouteTarget::Speakers),
                },
                Profile {
                    name: "Solo Bluetooth".to_string(),
                    default_device: Some(RouteTarget::Bluetooth),
                    app_routes: BTreeMap::new(),
                    route_all_to: Some(RouteTarget::Bluetooth),
                },
                {
                    let mut spk_bt_routes = BTreeMap::new();
                    spk_bt_routes.insert("chrome.exe".to_string(), RouteTarget::Speakers);
                    spk_bt_routes.insert("discord.exe".to_string(), RouteTarget::Bluetooth);
                    Profile {
                        name: "Parlantes + Bluetooth".to_string(),
                        default_device: Some(RouteTarget::Bluetooth),
                        app_routes: spk_bt_routes,
                        route_all_to: None,
                    }
                },
            ],
            hotkeys: vec![
                HotkeyBinding {
                    enabled: true,
                    ctrl: true,
                    alt: true,
                    shift: false,
                    key: "Up".to_string(),
                    action: HotkeyAction::SpeakersVolUp,
                },
                HotkeyBinding {
                    enabled: true,
                    ctrl: true,
                    alt: true,
                    shift: false,
                    key: "Down".to_string(),
                    action: HotkeyAction::SpeakersVolDown,
                },
                HotkeyBinding {
                    enabled: true,
                    ctrl: true,
                    alt: true,
                    shift: false,
                    key: "M".to_string(),
                    action: HotkeyAction::SpeakersMute,
                },
                HotkeyBinding {
                    enabled: false,
                    ctrl: true,
                    alt: true,
                    shift: true,
                    key: "Up".to_string(),
                    action: HotkeyAction::HeadphonesVolUp,
                },
                HotkeyBinding {
                    enabled: false,
                    ctrl: true,
                    alt: true,
                    shift: true,
                    key: "Down".to_string(),
                    action: HotkeyAction::HeadphonesVolDown,
                },
                HotkeyBinding {
                    enabled: false,
                    ctrl: true,
                    alt: true,
                    shift: true,
                    key: "M".to_string(),
                    action: HotkeyAction::HeadphonesMute,
                },
                HotkeyBinding {
                    enabled: true,
                    ctrl: true,
                    alt: true,
                    shift: false,
                    key: "1".to_string(),
                    action: HotkeyAction::ApplyProfile { index: 0 },
                },
                HotkeyBinding {
                    enabled: true,
                    ctrl: true,
                    alt: true,
                    shift: false,
                    key: "2".to_string(),
                    action: HotkeyAction::ApplyProfile { index: 1 },
                },
                HotkeyBinding {
                    enabled: true,
                    ctrl: true,
                    alt: true,
                    shift: false,
                    key: "3".to_string(),
                    action: HotkeyAction::ApplyProfile { index: 2 },
                },
            ],
            active_profile: None,
            app_order: vec!["discord.exe".to_string(), "unity.exe".to_string()],
            pinned_apps: Vec::new(),
            masters_collapsed: false,
            compact_mode: false,
            active_only: false,
            start_minimized: false,
            mini_mode: false,
            mini_always_on_top: true,
            volume_step: 5,
        }
    }
}
