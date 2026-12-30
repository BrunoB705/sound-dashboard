use crate::audio::types::{AudioDevice, AudioError};
use crate::config::DeviceAliases;
use windows::core::{PCWSTR, PWSTR};
use windows::Win32::UI::Shell::PropertiesSystem::PROPERTYKEY;
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{
    eConsole, eRender, IMMDevice, IMMDeviceEnumerator, MMDeviceEnumerator, DEVICE_STATE_ACTIVE,
};
use windows::Win32::System::Com::StructuredStorage::PropVariantToStringAlloc;
use windows::Win32::System::Com::{
    CoCreateInstance, CoTaskMemFree, CLSCTX_ALL, STGM_READ,
};

// PKEY_Device_FriendlyName {a45c254e-df1c-4efd-8020-67d146a850e0}, 14
const PKEY_DEVICE_FRIENDLY_NAME: PROPERTYKEY = PROPERTYKEY {
    fmtid: windows::core::GUID::from_u128(0xa45c254e_df1c_4efd_8020_67d146a850e0),
    pid: 14,
};

pub fn create_enumerator() -> Result<IMMDeviceEnumerator, AudioError> {
    unsafe { Ok(CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?) }
}

pub fn get_device_id(device: &IMMDevice) -> Result<String, AudioError> {
    unsafe {
        let raw: PWSTR = device.GetId()?;
        let s = raw.to_string().unwrap_or_default();
        CoTaskMemFree(Some(raw.0 as *const _));
        Ok(s)
    }
}

pub fn get_device_friendly_name(device: &IMMDevice) -> String {
    unsafe {
        let Ok(store) = device.OpenPropertyStore(STGM_READ) else {
            return "Dispositivo de audio".to_string();
        };
        let Ok(val) = store.GetValue(&PKEY_DEVICE_FRIENDLY_NAME) else {
            return "Dispositivo de audio".to_string();
        };
        let name = PropVariantToStringAlloc(&val)
            .ok()
            .map(|pw| {
                let s = pw.to_string().unwrap_or_default();
                CoTaskMemFree(Some(pw.0 as *const _));
                s
            })
            .unwrap_or_else(|| "Dispositivo de audio".to_string());
        name
    }
}

pub fn get_endpoint_volume(device: &IMMDevice) -> Result<IAudioEndpointVolume, AudioError> {
    unsafe { Ok(device.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None)?) }
}

pub fn get_device_by_id(enumerator: &IMMDeviceEnumerator, id: &str) -> Result<IMMDevice, AudioError> {
    let wide: Vec<u16> = id.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        enumerator
            .GetDevice(PCWSTR(wide.as_ptr()))
            .map_err(|_| AudioError::DeviceNotFound(id.to_string()))
    }
}

pub fn list_output_devices(
    enumerator: &IMMDeviceEnumerator,
) -> Result<(Vec<AudioDevice>, Option<String>), AudioError> {
    let default_id = unsafe {
        enumerator
            .GetDefaultAudioEndpoint(eRender, eConsole)
            .ok()
            .and_then(|d| get_device_id(&d).ok())
    };

    let collection = unsafe { enumerator.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)? };
    let count = unsafe { collection.GetCount()? };

    let mut devices = Vec::with_capacity(count as usize);
    for i in 0..count {
        let Ok(device) = (unsafe { collection.Item(i) }) else {
            continue;
        };
        let Ok(id) = get_device_id(&device) else {
            continue;
        };
        let name = get_device_friendly_name(&device);
        let (volume, muted) = get_endpoint_volume(&device)
            .and_then(|ep| unsafe {
                let scalar = ep.GetMasterVolumeLevelScalar()?;
                let mute = ep.GetMute()?.as_bool();
                Ok(((scalar.clamp(0.0, 1.0) * 100.0).round() as u8, mute))
            })
            .unwrap_or((100, false));

        let is_default = default_id.as_deref() == Some(id.as_str());
        devices.push(AudioDevice {
            id,
            name,
            volume,
            muted,
            is_default,
        });
    }

    Ok((devices, default_id))
}

pub fn resolve_alias_devices(
    devices: &[AudioDevice],
    aliases: &DeviceAliases,
) -> (Option<String>, Option<String>, Option<String>) {
    let spk = resolve_one(devices, &aliases.speakers.device_id, &aliases.speakers.name_hint);
    let hp = resolve_one(devices, &aliases.headphones.device_id, &aliases.headphones.name_hint);
    let bt = resolve_one(devices, &aliases.bluetooth.device_id, &aliases.bluetooth.name_hint);
    (spk, hp, bt)
}

fn resolve_one(
    devices: &[AudioDevice],
    explicit_id: &Option<String>,
    hint: &str,
) -> Option<String> {
    if let Some(id) = explicit_id {
        if devices.iter().any(|d| &d.id == id) {
            return Some(id.clone());
        }
    }
    let hint_low = hint.trim().to_lowercase();
    if !hint_low.is_empty() {
        if let Some(d) = devices.iter().find(|d| d.name.to_lowercase().contains(&hint_low)) {
            return Some(d.id.clone());
        }
    }
    None
}

pub fn set_device_volume(
    enumerator: &IMMDeviceEnumerator,
    device_id: &str,
    volume: u8,
) -> Result<(), AudioError> {
    let device = get_device_by_id(enumerator, device_id)?;
    let ep = get_endpoint_volume(&device)?;
    let scalar = (volume.min(100) as f32) / 100.0;
    unsafe {
        ep.SetMasterVolumeLevelScalar(scalar, std::ptr::null())?;
    }
    Ok(())
}

pub fn set_device_mute(
    enumerator: &IMMDeviceEnumerator,
    device_id: &str,
    muted: bool,
) -> Result<(), AudioError> {
    let device = get_device_by_id(enumerator, device_id)?;
    let ep = get_endpoint_volume(&device)?;
    unsafe {
        ep.SetMute(muted, std::ptr::null())?;
    }
    Ok(())
}
