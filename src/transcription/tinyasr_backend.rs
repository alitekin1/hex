//! Native TinyASR v9 integration. Only the worker holds the loaded weights.

use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use color_eyre::eyre::{Result, WrapErr, bail, eyre};
use flate2::bufread::MultiGzDecoder;
use tinyasr::{Event, Files, Models, Options, Session, Transcription, Word};

use super::engine::{Partial, StreamFeed};
use super::models::{self, ModelDefinition, TranscriptionSelection};
use super::tinyasr_catalog as catalog;
use super::transcript::{Heard, Transcript, TranscriptSegment, agreed_language};

const MAX_MODEL_BYTES: u64 = 160 * 1024 * 1024;
const MAX_ASSET_BYTES: u64 = 16 * 1024 * 1024;

pub(crate) struct TinyAsr {
    model: Models,
    pub(crate) selection: TranscriptionSelection,
}

impl TinyAsr {
    pub(crate) fn load(
        selection: &TranscriptionSelection,
        definition: &ModelDefinition,
        canceled: &AtomicBool,
    ) -> Result<Self> {
        let path = models::verify_installed(definition, canceled)?;
        if !catalog::assets_ready() {
            bail!("TinyASR shared assets need to be downloaded from the speech model picker");
        }
        let mut model = load_model(&path, canceled)?;
        let para = read_file(
            &catalog::asset_path(&catalog::PARAGRAPHS)?,
            MAX_ASSET_BYTES,
            canceled,
        )?;
        model
            .set_para(Some(&para))
            .map_err(|why| eyre!("TinyASR paragraph model: {why}"))?;
        let threads = std::thread::available_parallelism().map_or(1, |count| count.get().min(4));
        model.set_threads(threads);
        let engine = Self {
            model,
            selection: selection.clone(),
        };
        engine.languages(&selection.language)?;
        Ok(engine)
    }

    fn languages(&self, language: &str) -> Result<Vec<&str>> {
        let available = self.model.langs();
        if language == "auto" {
            if let Some(preferred) = crate::labs::auto_languages() {
                let allowed: Vec<_> = available
                    .iter()
                    .copied()
                    .filter(|code| {
                        preferred
                            .iter()
                            .any(|wanted| wanted.eq_ignore_ascii_case(code))
                    })
                    .collect();
                if !allowed.is_empty() {
                    return Ok(allowed);
                }
            }
            return Ok(available);
        }
        fixed_languages(&available, language)
    }

    pub(crate) fn stream(&self, cancel: &transcribe_cpp::CancelToken) -> Result<Live<'_>> {
        let languages = self.languages(&self.selection.language)?;
        let options = Options {
            start_lang: languages.first().copied().unwrap_or_default().into(),
            ..Options::default()
        };
        let session = Session::new(&self.model, &languages, options);
        let current_language = session.lang().to_owned();
        Ok(Live {
            session,
            cancel: cancel.clone(),
            committed: String::new(),
            text_start: None,
            text_end: None,
            current_language,
            tentative: String::new(),
            language: None,
            changed_language: false,
        })
    }

    pub(crate) fn transcribe(&self, samples: &[f32]) -> Result<Heard> {
        let (transcript, language) = self.timed(samples, &self.selection.language)?;
        Ok(Heard::new(transcript.text, language))
    }

    pub(crate) fn timed(
        &self,
        samples: &[f32],
        language: &str,
    ) -> Result<(Transcript, Option<String>)> {
        let languages = self.languages(language)?;
        let cancel = super::gguf_session::job_cancel();
        let mut transcription =
            Transcription::new(&self.model, samples, &languages, tinyasr::DEFAULT_BEAM);
        let mut transcript = Transcript::default();
        let mut heard = Vec::new();
        loop {
            if cancel.as_ref().is_some_and(|token| token.is_cancelled()) {
                bail!("transcription was abandoned");
            }
            let Some(words) = transcription.next() else {
                break;
            };
            if let (Some(first), Some(last)) = (words.first(), words.last()) {
                heard.push(transcription.lang().to_owned());
                append_words(&mut transcript.text, &words);
                let mut text = String::new();
                append_words(&mut text, &words);
                transcript.segments.push(TranscriptSegment {
                    start_ms: millis(first.start),
                    end_ms: millis(last.end),
                    text,
                });
                transcript
                    .words
                    .extend(words.into_iter().map(|word| TranscriptSegment {
                        start_ms: millis(word.start),
                        end_ms: millis(word.end),
                        text: word.text,
                    }));
            }
        }
        Ok((
            transcript,
            agreed_language(heard.iter().map(|code| Some(code.as_str()))),
        ))
    }
}

fn fixed_languages<'model>(available: &[&'model str], language: &str) -> Result<Vec<&'model str>> {
    // Keep Persian as the initial live hypothesis while both decoders can
    // compete in the full-context pass. A Persian-only pass can discard
    // an entire stretch of English speech.
    let requested = if language == "fa-en" {
        &["fa", "en"][..]
    } else {
        std::slice::from_ref(&language)
    };
    requested
        .iter()
        .map(|requested| {
            available
                .iter()
                .copied()
                .find(|candidate| candidate.eq_ignore_ascii_case(requested))
                .ok_or_else(|| eyre!("TinyASR model has no {requested} decoder"))
        })
        .collect()
}

fn millis(seconds: f32) -> i64 {
    (seconds * 1000.0).round() as i64
}

fn read_file(path: &Path, limit: u64, canceled: &AtomicBool) -> Result<Vec<u8>> {
    let file = File::open(path).wrap_err_with(|| format!("could not open {}", path.display()))?;
    if file.metadata()?.len() > limit {
        bail!("TinyASR file exceeds the supported size");
    }
    let mut input = BufReader::new(file);
    use std::io::BufRead;
    let gzip = input.fill_buf()?.starts_with(&[0x1f, 0x8b]);
    let input: Box<dyn Read> = if gzip {
        Box::new(MultiGzDecoder::new(input))
    } else {
        Box::new(input)
    };
    let mut input = input.take(limit + 1);
    let mut bytes = Vec::new();
    let mut buffer = vec![0; 128 * 1024];
    loop {
        if canceled.load(Ordering::Relaxed) {
            bail!("TinyASR model loading canceled");
        }
        let size = input
            .read(&mut buffer)
            .wrap_err("could not read TinyASR model")?;
        if size == 0 {
            break;
        }
        bytes.extend_from_slice(&buffer[..size]);
    }
    if bytes.len() as u64 > limit {
        bail!("TinyASR file exceeds the supported uncompressed size");
    }
    Ok(bytes)
}

fn load_model(path: &Path, canceled: &AtomicBool) -> Result<Models> {
    let asr = read_file(path, MAX_MODEL_BYTES, canceled)?;
    let vad = read_file(
        &catalog::asset_path(&catalog::VAD)?,
        MAX_ASSET_BYTES,
        canceled,
    )?;
    std::panic::catch_unwind(|| {
        Models::load(Files {
            asr: &asr,
            vad: &vad,
        })
    })
    .map_err(|_| eyre!("invalid TinyASR model data"))?
    .map_err(|why| eyre!("could not load TinyASR model: {why}"))
}

/// Validates a model at import with the native loader, before recording it.
pub(super) fn model_languages(path: &Path, canceled: &AtomicBool) -> Result<Vec<String>> {
    Ok(load_model(path, canceled)?
        .langs()
        .into_iter()
        .map(str::to_owned)
        .collect())
}

/// Respect the engine's no-space joins, for instance CJK character timing
/// and paragraph breaks. Word events already carry native punctuation.
fn append_words(text: &mut String, words: &[Word]) {
    for word in words {
        if !text.is_empty() && !word.join {
            text.push(' ');
        }
        text.push_str(&word.text);
    }
}

pub(crate) struct Live<'a> {
    session: Session<'a>,
    cancel: transcribe_cpp::CancelToken,
    committed: String,
    text_start: Option<u64>,
    text_end: Option<u64>,
    current_language: String,
    tentative: String,
    language: Option<String>,
    changed_language: bool,
}

impl Live<'_> {
    fn events(&mut self, events: Vec<Event>) {
        for event in events {
            match event {
                Event::Commit(words) => {
                    if self
                        .language
                        .as_ref()
                        .is_some_and(|previous| previous != &self.current_language)
                    {
                        self.changed_language = true;
                    }
                    self.language = Some(self.current_language.clone());
                    self.commit(&words);
                    self.tentative.clear();
                }
                Event::Replace(words) => {
                    self.committed.clear();
                    self.text_start = None;
                    self.text_end = None;
                    self.commit(&words);
                }
                Event::Partial { mut open, tail } => {
                    open.extend(tail);
                    self.tentative.clear();
                    append_words(&mut self.tentative, &open);
                    if !self.committed.is_empty() && open.first().is_some_and(|word| !word.join) {
                        self.tentative.insert(0, ' ');
                    }
                }
                Event::Language(language) => self.current_language = language,
                Event::Eou { .. } => {}
            }
        }
    }

    fn commit(&mut self, words: &[Word]) {
        append_words(&mut self.committed, words);
        for word in words
            .iter()
            .filter(|word| word.text.chars().any(char::is_alphanumeric))
        {
            self.text_start
                .get_or_insert(millis(word.start).max(0) as u64);
            self.text_end = Some(millis(word.end).max(0) as u64);
        }
    }
}

impl StreamFeed for Live<'_> {
    fn feed(&mut self, samples: &[f32]) -> Result<(), String> {
        if self.cancel.is_cancelled() {
            return Err("transcription was abandoned".into());
        }
        let events = self.session.push(samples);
        self.events(events);
        Ok(())
    }

    fn finalize(&mut self) -> Result<String, String> {
        if self.cancel.is_cancelled() {
            return Err("transcription was abandoned".into());
        }
        let events = self.session.finish();
        self.events(events);
        Ok(std::mem::take(&mut self.committed))
    }

    fn partial(&self) -> Partial {
        Partial {
            stable: self.committed.clone(),
            tentative: self.tentative.clone(),
        }
    }

    fn text_start_ms(&self) -> Option<u64> {
        self.text_start
    }

    fn text_end_ms(&self) -> Option<u64> {
        self.text_end
    }

    fn recognized_language(&self) -> Option<String> {
        if self.changed_language {
            None
        } else {
            self.language.clone()
        }
    }
}

pub(super) fn check_model_container(path: &Path, canceled: &AtomicBool) -> Result<()> {
    if canceled.load(Ordering::Relaxed) {
        bail!("TinyASR model loading canceled");
    }
    use std::io::BufRead;
    let mut file = BufReader::new(File::open(path)?);
    let mut header = [0; 4];
    if file.fill_buf()?.starts_with(&[0x1f, 0x8b]) {
        MultiGzDecoder::new(file).read_exact(&mut header)?;
    } else {
        file.read_exact(&mut header)?;
    }
    if !matches!(
        &header,
        b"TZF1" | b"TZF2" | b"TZF3" | b"TZF4" | b"TZF5" | b"TZF6" | b"TZF7"
    ) {
        bail!("unrecognized TinyASR model container");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn persian_english_allows_both_decoders_and_starts_in_persian() {
        let available = ["en", "fa", "es"];
        assert_eq!(fixed_languages(&available, "fa-en").unwrap(), ["fa", "en"]);
        assert_eq!(fixed_languages(&available, "en").unwrap(), ["en"]);
        assert_eq!(fixed_languages(&available, "fa").unwrap(), ["fa"]);
        assert!(fixed_languages(&["fa"], "fa-en").is_err());
    }

    #[test]
    fn gzip_imports_keep_native_bytes_and_reject_corruption_and_expansion() {
        let file = std::env::temp_dir().join(format!("hex-tinyasr-{}.tzf.gz", std::process::id()));
        let canceled = AtomicBool::new(false);
        std::fs::write(&file, b"damaged").unwrap();
        assert!(check_model_container(&file, &canceled).is_err());
        let mut gzip = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        gzip.write_all(b"TZF7model").unwrap();
        let compressed = gzip.finish().unwrap();
        std::fs::write(&file, &compressed).unwrap();
        check_model_container(&file, &canceled).unwrap();
        assert_eq!(read_file(&file, 128, &canceled).unwrap(), b"TZF7model");
        let mut gzip = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        gzip.write_all(&[0; 1024]).unwrap();
        std::fs::write(&file, gzip.finish().unwrap()).unwrap();
        assert!(read_file(&file, 128, &canceled).is_err());
        std::fs::write(&file, &compressed[..compressed.len() - 3]).unwrap();
        assert!(read_file(&file, 128, &canceled).is_err());
        std::fs::remove_file(file).unwrap();
    }

    #[test]
    fn raw_mixed_script_keeps_the_engine_spelling_and_word_joins() {
        let word = |text: &str, join| Word {
            text: text.into(),
            start: 0.0,
            end: 0.0,
            join,
        };
        let mut text = String::new();
        append_words(
            &mut text,
            &[word("با", false), word("GitHub", false), word("؟", true)],
        );
        assert_eq!(text, "با GitHub؟");
    }
}
