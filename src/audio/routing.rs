use crate::audio::types::AudioError;
use std::ffi::c_void;
use windows::core::{IUnknown, Interface, GUID, HRESULT, HSTRING, PCWSTR};
use windows::Win32::Media::Audio::{eCommunications, eConsole, eMultimedia, eRender, ERole};
use windows::Win32::System::Com::{CoCreateInstance, CoTaskMemFree, CLSCTX_ALL};

// CLSID_CPolicyConfigClient {870af99c-171d-4f9e-af0d-e63df40c2bc9}
const CLSID_POLICY_CONFIG_CLIENT: GUID = GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);
// IID_IPolicyConfig {f8679f50-850a-41cf-9c72-430f290290c8}
const IID_POLICY_CONFIG: GUID = GUID::from_u128(0xf8679f50_850a_41cf_9c72_430f290290c8);

// IID_IAudioPolicyConfigFactory (Win10 21H2 / Win11 21H2-24H2)
const IID_AUDIO_POLICY_CONFIG_FACTORY: GUID =
    GUID::from_u128(0xab3d4648_e242_459f_b02f_541c70306324);

// Enrutamiento por aplicación mediante Windows.Media.Internal.AudioPolicyConfig (WinRT no documentado)
type RoGetActivationFactoryFn =
    unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> HRESULT;

fn load_ro_get_activation_factory() -> Result<RoGetActivationFactoryFn, AudioError> {
    use windows::core::PCSTR;
    use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};

    unsafe {
        let dll: Vec<u16> = "combase.dll\0".encode_utf16().collect();
        let module = LoadLibraryW(PCWSTR(dll.as_ptr()))
            .map_err(|e| AudioError::Routing(format!("No se pudo cargar combase.dll: {e}")))?;
        let proc = GetProcAddress(module, PCSTR(c"RoGetActivationFactory".as_ptr().cast()))
            .ok_or_else(|| AudioError::Routing("RoGetActivationFactory no encontrado".to_string()))?;
        Ok(std::mem::transmute::<_, RoGetActivationFactoryFn>(proc))
    }
}

/// Cambia el dispositivo de salida predeterminado en Windows (Console, Multimedia y Communications).
pub fn set_default_audio_endpoint(device_id: &str) -> Result<(), AudioError> {
    let wide: Vec<u16> = device_id.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        let client: IUnknown = CoCreateInstance(&CLSID_POLICY_CONFIG_CLIENT, None, CLSCTX_ALL)
            .map_err(|e| AudioError::Routing(format!("IPolicyConfig no disponible: {e}")))?;

        let mut raw_cfg: *mut c_void = std::ptr::null_mut();
        let hr = client.query(&IID_POLICY_CONFIG, &mut raw_cfg);
        if hr.is_err() || raw_cfg.is_null() {
            return Err(AudioError::Routing(format!(
                "No se pudo consultar IPolicyConfig: {hr:?}"
            )));
        }

        // En la vtable de IPolicyConfig:
        // 0: QueryInterface, 1: AddRef, 2: Release,
        // 3..12: GetMixFormat, GetDeviceFormat, ResetDeviceFormat, SetDeviceFormat,
        //        GetProcessingPeriod, SetProcessingPeriod, GetShareMode, SetShareMode,
        //        GetPropertyValue, SetPropertyValue,
        // 13: SetDefaultEndpoint(PCWSTR wszDeviceId, ERole eRole)
        let vtbl = *(raw_cfg as *const *const usize);
        let set_default_fn: extern "system" fn(*mut c_void, PCWSTR, ERole) -> HRESULT =
            std::mem::transmute(*(vtbl.add(13)));
        let release_fn: extern "system" fn(*mut c_void) -> u32 =
            std::mem::transmute(*(vtbl.add(2)));

        let mut last_err: Option<HRESULT> = None;
        for role in [eConsole, eMultimedia, eCommunications] {
            let r = set_default_fn(raw_cfg, PCWSTR(wide.as_ptr()), role);
            if r.is_err() {
                last_err = Some(r);
            }
        }
        release_fn(raw_cfg);

        if let Some(err) = last_err {
            return Err(AudioError::Routing(format!(
                "SetDefaultEndpoint devolvió {err:?}"
            )));
        }
    }
    Ok(())
}

fn get_audio_policy_factory() -> Result<*mut c_void, AudioError> {
    let ro_get = load_ro_get_activation_factory()?;
    let class_name = HSTRING::from("Windows.Media.Internal.AudioPolicyConfig");
    unsafe {
        let mut factory: *mut c_void = std::ptr::null_mut();
        let hr = ro_get(
            std::mem::transmute_copy(&class_name),
            &IID_AUDIO_POLICY_CONFIG_FACTORY,
            &mut factory,
        );
        if hr.is_err() || factory.is_null() {
            return Err(AudioError::Routing(format!(
                "AudioPolicyConfig no disponible en esta versión de Windows ({hr:?})"
            )));
        }
        Ok(factory)
    }
}

pub fn is_per_app_routing_available() -> bool {
    if let Ok(factory) = get_audio_policy_factory() {
        unsafe {
            let vtbl = *(factory as *const *const usize);
            let release_fn: extern "system" fn(*mut c_void) -> u32 =
                std::mem::transmute(*(vtbl.add(2)));
            release_fn(factory);
        }
        true
    } else {
        false
    }
}

/// Cambia la salida persistida de un proceso (PID) en Windows 11.
/// Si `device_id` es `None`, lo vuelve a "Predeterminado" del sistema.
pub fn set_persisted_app_endpoint(pid: u32, device_id: Option<&str>) -> Result<(), AudioError> {
    let factory = get_audio_policy_factory()?;
    // Windows espera el formato MMDevice SWD: \\?\SWD#MMDEVAPI#<id>#{e6327cad-dcec-4949-ae8a-991e976a79d2}
    let formatted = match device_id {
        Some(id) if !id.is_empty() => {
            if id.starts_with(r"\\?\SWD#MMDEVAPI#") {
                HSTRING::from(id)
            } else {
                HSTRING::from(format!(
                    r"\\?\SWD#MMDEVAPI#{id}#{{e6327cad-dcec-4949-ae8a-991e976a79d2}}"
                ))
            }
        }
        _ => HSTRING::new(),
    };

    unsafe {
        let vtbl = *(factory as *const *const usize);
        let release_fn: extern "system" fn(*mut c_void) -> u32 =
            std::mem::transmute(*(vtbl.add(2)));

        // En IAudioPolicyConfigFactory (Win 10 21H2 / Win 11):
        // 0..2: IUnknown, 3..5: IInspectable
        // 25: SetPersistedDefaultAudioEndpoint(u32 processId, EDataFlow flow, ERole role, HSTRING deviceId)
        let set_fn: extern "system" fn(*mut c_void, u32, i32, i32, *mut c_void) -> HRESULT =
            std::mem::transmute(*(vtbl.add(25)));

        let raw_hstr: *mut c_void = std::mem::transmute_copy(&formatted);
        let mut last_err = None;
        for role in [eConsole.0, eMultimedia.0] {
            let hr = set_fn(factory, pid, eRender.0, role, raw_hstr);
            if hr.is_err() {
                last_err = Some(hr);
            }
        }
        release_fn(factory);

        if let Some(err) = last_err {
            return Err(AudioError::Routing(format!(
                "SetPersistedDefaultAudioEndpoint falló ({err:?})"
            )));
        }
    }
    Ok(())
}

/// Consulta el endpoint persistido actual de un PID (si existe).
pub fn get_persisted_app_endpoint(pid: u32) -> Result<Option<String>, AudioError> {
    let factory = get_audio_policy_factory()?;
    unsafe {
        let vtbl = *(factory as *const *const usize);
        let release_fn: extern "system" fn(*mut c_void) -> u32 =
            std::mem::transmute(*(vtbl.add(2)));

        // 26: GetPersistedDefaultAudioEndpoint(u32 processId, EDataFlow flow, ERole role, HSTRING* deviceId)
        let get_fn: extern "system" fn(*mut c_void, u32, i32, i32, *mut HSTRING) -> HRESULT =
            std::mem::transmute(*(vtbl.add(26)));

        let mut out = HSTRING::new();
        let hr = get_fn(factory, pid, eRender.0, eConsole.0, &mut out);
        release_fn(factory);

        if hr.is_err() {
            return Ok(None);
        }
        let s = out.to_string();
        if s.is_empty() {
            Ok(None)
        } else {
            Ok(Some(s))
        }
    }
}

#[allow(dead_code)]
fn _keep_cotaskmemfree() {
    unsafe { CoTaskMemFree(None) };
}
