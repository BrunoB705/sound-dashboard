use std::sync::mpsc::Sender;
use std::sync::Arc;
use windows::core::{implement, PCWSTR};
use windows::Win32::Media::Audio::Endpoints::{
    IAudioEndpointVolume, IAudioEndpointVolumeCallback, IAudioEndpointVolumeCallback_Impl,
};
use windows::Win32::Media::Audio::{
    EDataFlow, ERole, IAudioSessionControl, IAudioSessionManager2, IAudioSessionNotification,
    IAudioSessionNotification_Impl, IMMDeviceEnumerator, IMMNotificationClient,
    IMMNotificationClient_Impl, AUDIO_VOLUME_NOTIFICATION_DATA,
};
use windows::Win32::UI::Shell::PropertiesSystem::PROPERTYKEY;

pub type WakeCallback = Arc<dyn Fn() + Send + Sync>;

fn notify(tx: &Sender<()>, wake: &WakeCallback) {
    let _ = tx.send(());
    wake();
}

#[implement(IMMNotificationClient)]
pub struct DeviceNotifyClient {
    tx: Sender<()>,
    wake: WakeCallback,
}

impl DeviceNotifyClient {
    pub fn new(tx: Sender<()>, wake: WakeCallback) -> Self {
        Self { tx, wake }
    }
}

impl IMMNotificationClient_Impl for DeviceNotifyClient_Impl {
    fn OnDeviceStateChanged(
        &self,
        _pwstrdeviceid: &PCWSTR,
        _dwnewstate: windows::Win32::Media::Audio::DEVICE_STATE,
    ) -> windows::core::Result<()> {
        notify(&self.tx, &self.wake);
        Ok(())
    }

    fn OnDeviceAdded(&self, _pwstrdeviceid: &PCWSTR) -> windows::core::Result<()> {
        notify(&self.tx, &self.wake);
        Ok(())
    }

    fn OnDeviceRemoved(&self, _pwstrdeviceid: &PCWSTR) -> windows::core::Result<()> {
        notify(&self.tx, &self.wake);
        Ok(())
    }

    fn OnDefaultDeviceChanged(
        &self,
        _flow: EDataFlow,
        _role: ERole,
        _pwstrdefaultdeviceid: &PCWSTR,
    ) -> windows::core::Result<()> {
        notify(&self.tx, &self.wake);
        Ok(())
    }

    fn OnPropertyValueChanged(
        &self,
        _pwstrdeviceid: &PCWSTR,
        _key: &PROPERTYKEY,
    ) -> windows::core::Result<()> {
        Ok(())
    }
}

#[implement(IAudioEndpointVolumeCallback)]
pub struct VolumeNotifyClient {
    tx: Sender<()>,
    wake: WakeCallback,
}

impl VolumeNotifyClient {
    pub fn new(tx: Sender<()>, wake: WakeCallback) -> Self {
        Self { tx, wake }
    }
}

impl IAudioEndpointVolumeCallback_Impl for VolumeNotifyClient_Impl {
    fn OnNotify(
        &self,
        _pnotify: *mut AUDIO_VOLUME_NOTIFICATION_DATA,
    ) -> windows::core::Result<()> {
        notify(&self.tx, &self.wake);
        Ok(())
    }
}

#[implement(IAudioSessionNotification)]
pub struct SessionNotifyClient {
    tx: Sender<()>,
    wake: WakeCallback,
}

impl SessionNotifyClient {
    pub fn new(tx: Sender<()>, wake: WakeCallback) -> Self {
        Self { tx, wake }
    }
}

impl IAudioSessionNotification_Impl for SessionNotifyClient_Impl {
    fn OnSessionCreated(
        &self,
        _newsession: Option<&IAudioSessionControl>,
    ) -> windows::core::Result<()> {
        notify(&self.tx, &self.wake);
        Ok(())
    }
}

/// Mantiene vivas las suscripciones COM para recibir eventos push (0% CPU en reposo).
pub struct AudioEventGuard {
    enumerator: IMMDeviceEnumerator,
    device_client: IMMNotificationClient,
    volume_callbacks: Vec<(IAudioEndpointVolume, IAudioEndpointVolumeCallback)>,
    session_callbacks: Vec<(IAudioSessionManager2, IAudioSessionNotification)>,
}

impl AudioEventGuard {
    pub fn register(
        enumerator: IMMDeviceEnumerator,
        tx: Sender<()>,
        wake: WakeCallback,
        watched_endpoints: Vec<IAudioEndpointVolume>,
        watched_managers: Vec<IAudioSessionManager2>,
    ) -> windows::core::Result<Self> {
        let device_client: IMMNotificationClient =
            DeviceNotifyClient::new(tx.clone(), wake.clone()).into();
        unsafe {
            enumerator.RegisterEndpointNotificationCallback(&device_client)?;
        }

        let mut volume_callbacks = Vec::new();
        for ep in watched_endpoints {
            let cb: IAudioEndpointVolumeCallback =
                VolumeNotifyClient::new(tx.clone(), wake.clone()).into();
            if unsafe { ep.RegisterControlChangeNotify(&cb) }.is_ok() {
                volume_callbacks.push((ep, cb));
            }
        }

        let mut session_callbacks = Vec::new();
        for mgr in watched_managers {
            let cb: IAudioSessionNotification =
                SessionNotifyClient::new(tx.clone(), wake.clone()).into();
            if unsafe { mgr.RegisterSessionNotification(&cb) }.is_ok() {
                session_callbacks.push((mgr, cb));
            }
        }

        Ok(Self {
            enumerator,
            device_client,
            volume_callbacks,
            session_callbacks,
        })
    }
}

impl Drop for AudioEventGuard {
    fn drop(&mut self) {
        for (mgr, cb) in self.session_callbacks.drain(..) {
            unsafe {
                let _ = mgr.UnregisterSessionNotification(&cb);
            }
        }
        for (ep, cb) in self.volume_callbacks.drain(..) {
            unsafe {
                let _ = ep.UnregisterControlChangeNotify(&cb);
            }
        }
        unsafe {
            let _ = self
                .enumerator
                .UnregisterEndpointNotificationCallback(&self.device_client);
        }
    }
}
