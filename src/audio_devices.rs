//! Metadata only. Endpoint enumeration never opens a recording stream.
use super::{winerr, ComGuard};
use windows::Win32::{
    Devices::FunctionDiscovery::PKEY_Device_FriendlyName, Foundation::RPC_E_CHANGED_MODE,
    Media::Audio::*, System::Com::*,
};

fn flow(mic: bool) -> EDataFlow {
    if mic {
        eCapture
    } else {
        eRender
    }
}

fn active(
    enumerator: &IMMDeviceEnumerator,
    mic: bool,
) -> windows::core::Result<Vec<(String, IMMDevice)>> {
    let mut list = Vec::new();
    unsafe {
        let endpoints = enumerator.EnumAudioEndpoints(flow(mic), DEVICE_STATE_ACTIVE)?;
        for i in 0..endpoints.GetCount()? {
            // A device can disappear between enumeration and property access.
            let Ok(device) = endpoints.Item(i) else {
                continue;
            };
            let Ok(raw) = device.GetId() else { continue };
            let id = raw.to_string();
            CoTaskMemFree(Some(raw.0.cast()));
            if let Ok(id) = id {
                if !id.is_empty() {
                    list.push((id, device));
                }
            }
        }
    }
    Ok(list)
}

/// Active input or output endpoints, keyed by their stable Windows IDs.
/// The UI supplies its own entry for the current system default.
pub fn devices(mic: bool) -> Vec<(String, String)> {
    unsafe {
        let hr = CoInitializeEx(None, COINIT_MULTITHREADED);
        // A GUI thread may already use an STA. Never uninitialize its apartment.
        let _com = if hr.is_ok() {
            Some(ComGuard)
        } else if hr == RPC_E_CHANGED_MODE {
            None
        } else {
            return Vec::new();
        };
        let endpoints = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
            .and_then(|e| active(&e, mic))
            .unwrap_or_default();
        endpoints
            .into_iter()
            .enumerate()
            .map(|(index, (id, device))| {
                let name = device
                    .OpenPropertyStore(STGM_READ)
                    .and_then(|store| store.GetValue(&PKEY_Device_FriendlyName))
                    .map(|v| v.to_string())
                    .ok()
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or_else(|| {
                        let kind = if mic { "Eingang" } else { "Ausgang" };
                        format!("{kind} {}", index + 1)
                    });
                (id, name)
            })
            .collect()
    }
}

/// Called in the capture thread's COM apartment. Compare against enumerated IDs
/// of exactly the desired data flow, without trusting user-supplied ID text.
pub(super) fn select(mic: bool, id: &str) -> Result<IMMDevice, String> {
    unsafe {
        let endpoints: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).map_err(winerr)?;
        if id.is_empty() {
            return endpoints
                .GetDefaultAudioEndpoint(flow(mic), eConsole)
                .map_err(winerr);
        }
        active(&endpoints, mic)
            .map_err(winerr)?
            .into_iter()
            .find_map(|(actual, device)| (actual == id).then_some(device))
            .ok_or_else(|| {
                let kind = if mic { "Mikrofon" } else { "Ausgabegerät" };
                format!("Das gewählte {kind} ist nicht verfügbar. Bitte neu auswählen.")
            })
    }
}
