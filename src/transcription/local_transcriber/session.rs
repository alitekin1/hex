use super::{LocalTranscriber, OfflineGgufSession, Result};

#[cfg(feature = "tinyasr")]
use super::{AtomicBool, RunOptions, TimestampKind, TranscriptionSelection, device};

pub(super) enum LocalSession {
    Gguf(OfflineGgufSession),
    #[cfg(feature = "tinyasr")]
    TinyAsr(Box<super::super::tinyasr_backend::TinyAsr>),
}

impl LocalSession {
    pub(super) fn gguf_mut(&mut self) -> Option<&mut OfflineGgufSession> {
        match self {
            Self::Gguf(session) => Some(session),
            #[cfg(feature = "tinyasr")]
            Self::TinyAsr(_) => None,
        }
    }

    pub(super) fn gguf(&mut self) -> &mut OfflineGgufSession {
        self.gguf_mut()
            .expect("only the GGUF runtime calls GGUF inference")
    }
}

#[cfg(feature = "tinyasr")]
impl LocalTranscriber {
    pub(super) fn load_tinyasr(
        selection: &TranscriptionSelection,
        definition: &crate::transcription::models::ModelDefinition,
        canceled: &AtomicBool,
    ) -> Result<Self> {
        let model = super::super::tinyasr_backend::TinyAsr::load(selection, definition, canceled)?;
        let device_label = "TinyASR (CPU)".to_owned();
        Ok(Self {
            session: LocalSession::TinyAsr(Box::new(model)),
            selection: selection.clone(),
            options: RunOptions::default(),
            backend: crate::transcription::SpeechBackend {
                kind: "cpu".into(),
                device: device_label.clone(),
                crash_fallback: false,
            },
            device_label,
            max_audio_samples: None,
            finest_timestamps: TimestampKind::Word,
            gpu: None,
            preference: device(),
            warm_ms: 0,
            gpu_full: false,
            out_of_memory: None,
        })
    }
}

impl LocalTranscriber {
    pub(crate) fn with_stream<R>(
        &mut self,
        cancel: &transcribe_cpp::CancelToken,
        drive: impl FnOnce(&mut dyn crate::transcription::engine::StreamFeed) -> R,
    ) -> Result<R> {
        match &mut self.session {
            LocalSession::Gguf(session) => {
                let options = session.stream_options().cloned().ok_or_else(|| {
                    color_eyre::eyre::eyre!("the active GGUF transcriber cannot stream")
                })?;
                Ok(session.with_stream(&self.options, &options, cancel, |stream| drive(stream))?)
            }
            #[cfg(feature = "tinyasr")]
            LocalSession::TinyAsr(model) => Ok(drive(&mut model.stream(cancel)?)),
        }
    }
}
