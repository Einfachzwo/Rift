//! WASAPI process loopback uses a virtual endpoint independent of the current
//! speakers. Only the selected process tree is captured, including child apps.
use super::{winerr, Format};
use std::{
    mem::{size_of, ManuallyDrop},
    sync::{mpsc, Arc},
    time::Duration,
};
use windows::{
    core::{implement, Interface, Ref, HRESULT},
    Win32::{
        Media::Audio::*,
        System::{
            Com::{StructuredStorage::*, BLOB},
            Variant::VT_BLOB,
        },
    },
};

// Windows invokes this on its MTA worker. Wake our MTA thread so all audio
// interface access and cleanup, including GetActivateResult, happens there.
#[implement(IActivateAudioInterfaceCompletionHandler)]
struct Completed {
    signal: mpsc::Sender<()>,
    _params: Arc<AUDIOCLIENT_ACTIVATION_PARAMS>,
}

impl IActivateAudioInterfaceCompletionHandler_Impl for Completed_Impl {
    fn ActivateCompleted(
        &self,
        _operation: Ref<'_, IActivateAudioInterfaceAsyncOperation>,
    ) -> windows::core::Result<()> {
        let _ = self.signal.send(());
        Ok(())
    }
}

pub(super) fn activate(pid: u32) -> Result<(IAudioClient, Format), String> {
    let params = Arc::new(AUDIOCLIENT_ACTIVATION_PARAMS {
        ActivationType: AUDIOCLIENT_ACTIVATION_TYPE_PROCESS_LOOPBACK,
        Anonymous: AUDIOCLIENT_ACTIVATION_PARAMS_0 {
            ProcessLoopbackParams: AUDIOCLIENT_PROCESS_LOOPBACK_PARAMS {
                TargetProcessId: pid,
                ProcessLoopbackMode: PROCESS_LOOPBACK_MODE_INCLUDE_TARGET_PROCESS_TREE,
            },
        },
    });
    // VT_BLOB here borrows the parameters, which stay alive with the handler.
    // They were not allocated by COM, so PropVariantClear would be incorrect.
    let variant = ManuallyDrop::new(PROPVARIANT {
        Anonymous: PROPVARIANT_0 {
            Anonymous: ManuallyDrop::new(PROPVARIANT_0_0 {
                vt: VT_BLOB,
                Anonymous: PROPVARIANT_0_0_0 {
                    blob: BLOB {
                        cbSize: size_of::<AUDIOCLIENT_ACTIVATION_PARAMS>() as u32,
                        pBlobData: Arc::as_ptr(&params).cast_mut().cast(),
                    },
                },
                ..Default::default()
            }),
        },
    });
    let (signal, done) = mpsc::channel();
    let handler: IActivateAudioInterfaceCompletionHandler = Completed {
        signal,
        _params: params,
    }
    .into();
    unsafe {
        let operation = ActivateAudioInterfaceAsync(
            VIRTUAL_AUDIO_DEVICE_PROCESS_LOOPBACK,
            &IAudioClient::IID,
            Some(&*variant),
            &handler,
        )
        .map_err(winerr)?;
        done.recv_timeout(Duration::from_secs(4))
            .map_err(|_| "WASAPI: Zeitüberschreitung beim Start der App-Aufnahme.".to_string())?;
        let mut status = HRESULT::default();
        let mut interface = None;
        operation
            .GetActivateResult(&mut status, &mut interface)
            .map_err(winerr)?;
        status.ok().map_err(winerr)?;
        let client: IAudioClient = interface
            .ok_or("WASAPI: App-Audio ist nicht verfügbar.")?
            .cast()
            .map_err(winerr)?;
        // The virtual device does not reliably implement GetMixFormat.
        // Ask the audio engine to convert the process mix to stereo PCM.
        let pcm = WAVEFORMATEX {
            wFormatTag: WAVE_FORMAT_PCM as u16,
            nChannels: 2,
            nSamplesPerSec: 48_000,
            nAvgBytesPerSec: 192_000,
            nBlockAlign: 4,
            wBitsPerSample: 16,
            cbSize: 0,
        };
        client
            .Initialize(
                AUDCLNT_SHAREMODE_SHARED,
                AUDCLNT_STREAMFLAGS_LOOPBACK
                    | AUDCLNT_STREAMFLAGS_EVENTCALLBACK
                    | AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM,
                0,
                0,
                &pcm,
                None,
            )
            .map_err(winerr)?;
        Ok((client, Format::parse(&pcm)?))
    }
}
