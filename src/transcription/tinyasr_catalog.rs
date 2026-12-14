//! Public model files at the same revision as the vendored TinyASR engine.

use std::borrow::Cow;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64};

use color_eyre::eyre::Result;

use super::models::{self, ModelArtifact, ModelDefinition, ModelRuntime, TranscriptionModelId};

pub(super) const REPOSITORY: &str = "dkaraush/tinyasr";
const REVISION: &str = "525b2b7746dc7d08d89227741956cae111c31232";
pub(super) const PERSIAN_ENGLISH: PackId = PackId("tinyasr-en-fa");

/// A wire name looked up in the pinned catalog.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct PackId(&'static str);

impl PackId {
    pub fn as_str(&self) -> &'static str {
        self.0
    }
}

pub(super) fn parse(value: &str) -> Option<PackId> {
    PACKS.iter().find_map(|model| match model.id {
        TranscriptionModelId::TinyAsr(id) if id.as_str() == value => Some(id),
        _ => None,
    })
}

pub(super) fn definition(id: PackId) -> &'static ModelDefinition {
    PACKS
        .iter()
        .find(|model| model.id == TranscriptionModelId::TinyAsr(id))
        .expect("TinyASR pack ID comes from the catalog")
}

pub(super) fn visible() -> &'static [ModelDefinition] {
    if enabled() { PACKS } else { &[] }
}

pub(crate) fn enabled() -> bool {
    cfg!(feature = "tinyasr") && crate::labs::tinyasr()
}

const fn artifact(
    filename: &'static str,
    bytes: u64,
    sha256: &'static str,
    variant: &'static str,
) -> ModelArtifact {
    ModelArtifact {
        filename: Cow::Borrowed(filename),
        stored_as: None,
        revision: REVISION,
        repository: REPOSITORY,
        bytes,
        sha256: Cow::Borrowed(sha256),
        architecture: "tinyasr",
        variant: Cow::Borrowed(variant),
    }
}

macro_rules! pack {
    ($name:literal, $bytes:literal, $sha:literal, [$($language:literal),+], $auto:literal) => {
        ModelDefinition {
            id: TranscriptionModelId::TinyAsr(PackId(concat!("tinyasr-", $name))),
            name: Cow::Borrowed(concat!("TinyASR · ", $name)),
            realtime: "Unknown",
            word_error_rate: None,
            streams: true,
            runtime: ModelRuntime::TinyAsr(Cow::Owned(artifact(
                concat!($name, ".tzf.gz"), $bytes, $sha, $name,
            ))),
            languages: Cow::Borrowed(&[$($language),+]),
            accepts_language_hint: true,
            supports_language_detection: $auto,
        }
    };
}

#[rustfmt::skip]
const PACKS: &[ModelDefinition] = &[
    pack!("ar", 31_288_207, "5fe1ead077de58c3ad899b9ca8f25bf64797872ca8f8a380d41a8ed927e8cbb4", ["ar", "ar-EG", "ar-Levantine", "ar-Gulf", "ar-IQ", "ar-MA", "ar-DZ", "ar-TN", "ar-LY", "ar-SD", "ar-YE", "ar-MR"], true),
    pack!("bg-sr-hr-bs-sl-mk", 36_792_926, "633afa5ce0d5f8395bf340c40d74135e8c688e9039d7a29b2f3793ceb1fe55a9", ["bg", "sr", "sr_latn", "hr", "bs", "sl", "mk"], true),
    pack!("el", 35_845_004, "d3f8672c1908d2bcc34c92ee33b32ea89deea0c0e94559b923d5b4a7f3cc2361", ["el"], false),
    pack!("en-es-it-pt", 32_201_841, "7f2dcfcf16abd076769291aff538afa48ae08697c1ec69b90c7b9896f28b2e20", ["en", "es", "it", "pt"], true),
    pack!("en-fa", 30_111_631, "026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411", ["en", "fa", "fa-en"], true),
    pack!("en-km", 30_127_841, "3c967ecf85208ef859f8610084df306b844f01a82f072aeda1413f960774d590", ["en", "km"], true),
    pack!("en-ru-uk", 33_400_935, "5215d4e6c90b9c119f1267862d83833ba5b6ea9c28c5df4ebefe4265e26f2f53", ["en", "ru", "uk"], true),
    pack!("fr-de", 32_274_593, "bad824503ae2250abab9004e36e863746e540209e01200a2294314e185a6b226", ["fr", "de"], true),
    pack!("gu-bn-pa-si-or-as", 38_290_793, "5199fb8981ed019731d7baa1b078043607814b9c10ee76f0ef741a4583d9c83d", ["gu", "bn", "pa", "si", "or", "as"], true),
    pack!("he", 37_799_563, "dcda824d137c690816796803af6dfccaab82beb3a1d9387e446803b12aa2d365", ["he"], false),
    pack!("hi-mr-ur", 31_845_599, "5f537351717b1770462a9d5b5c073e02a8f861b7610afcf517f7b7127cff3840", ["hi", "hi-Deva", "mr", "mr-Deva", "ur"], true),
    pack!("hu-fi-et", 37_774_766, "1a9748a89206e1dd0d34111d36e9c26e6ce81118da9258287601adcaaebca353", ["hu", "fi", "et"], true),
    pack!("id-ms", 31_307_751, "6182c427226c7ac59e92690fb86cde8414eba8ecb41af1d048bfb19d0e552756", ["id", "ms"], true),
    pack!("ja", 38_764_152, "a45ae9ceefd835f445129186d305162ee40a2c7603b2c8bd762e4a51cbb303d7", ["ja", "ja-Hira", "ja-Kana"], true),
    pack!("ka-hy", 36_813_389, "28977ea8f4dae34968e1bc8f717dc8c34773fdbad97e5991c4fa369e22e5d73b", ["ka", "hy"], true),
    pack!("kk-ky", 37_766_871, "8cebf29c2f128fbbeed46a93681f47303dc80d0418a723671ba56fe2c2da1f06", ["kk", "ky"], true),
    pack!("ko", 37_771_646, "90628502ceb88b0d06f7d47a0d01f2a2c5be7ff5df940050c8a58837396a24f0", ["ko"], false),
    pack!("ku", 36_824_880, "01b0e37117b6f226abdae3251ce822bee8b8712c7da948efef850e506589ad92", ["kmr", "ckb"], true),
    pack!("lt-lv", 36_807_639, "908d833e27a77289c20ff114b9567e45836d33eb7b79af037df649906b7d6991", ["lt", "lv"], true),
    pack!("mn", 36_715_471, "4ad0c074a4996f2e7de27a96504b5967fb53dc218b1c701c7c7b34d87f50f295", ["mn"], false),
    pack!("my", 35_838_550, "d0deec7b8c745e5f66424c3b98e745d300b0c5f881372a040216dfcbdffda7ce", ["my"], false),
    pack!("nl-sv-no-da-is-af", 38_278_216, "f3953e13b986071c11fc333ae6d9ca973fc0a67e9364fb5203e4ac7082e8d234", ["nl", "sv", "no-Bokmål", "no-Nynorsk", "da", "is", "af"], true),
    pack!("pl-cs-sk", 31_813_790, "571550b959e5214de3d8426db75cf108eda63bb532795200c32f0838fbb91849", ["pl", "cs", "sk"], true),
    pack!("ro-sq", 36_809_390, "3ded1e7a2330cf38ebabbf1521d90f91ab6f3c32fbf01be009910fc190546d91", ["ro", "sq"], true),
    pack!("ta-te-kn-ml", 38_749_394, "650a602c38c3472f0edc7aed79419fa059dc1b8887dc2e49e2333503add04853", ["ta", "te", "kn", "ml"], true),
    pack!("tg", 36_748_510, "70b151607b2b147cbc57ef090e41d405efb3c267391cea839e61987c9772ded9", ["tg"], false),
    pack!("th-lo", 36_804_890, "eb8454822468b5d6b84846cd51ad92b1714278d435cefb818f8b43de68916e5c", ["th", "lo"], true),
    pack!("tr-az", 31_313_514, "84120b4649fa4d0d44888ef149d03cac9e4cdfd895d3dd17739f07cc63c85f67", ["tr", "az"], true),
    pack!("tt-ba", 37_754_690, "ef115fb5378a2dfed47504c39383fb64a57561fdc417044e1732a2959b7feb7c", ["tt", "ba"], true),
    pack!("uz", 34_192_850, "525696fb30a35ca5adb5615faec55553f451b9c2aa5401b33fa15bec2ae833b6", ["en", "uz-Latn", "uz-Latin-Russian", "uz-Cyrl"], true),
    pack!("vi", 36_794_081, "3181dd5e2382c447fb09e204b90dd43f5cf93d44dab32ee20bb2b162cee139bb", ["vi"], false),
    pack!("yue", 39_728_127, "8e7cce5aed5c546930259bb7f0eb5073b72194c2a403775b5b30e00c32fec29e", ["yue"], false),
    pack!("zh", 37_248_441, "5c381dab6ed388ac485c957835e3fe0d67edaebf00c98163b0666dabab478eea", ["zh-Hans", "zh-Hant"], true),
];

pub(super) const VAD: ModelArtifact = artifact(
    "silero_vad.onnx.gz",
    1_936_861,
    "4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13",
    "silero-vad",
);
pub(super) const PARAGRAPHS: ModelArtifact = artifact(
    "tinypar.tpar.gz",
    714_848,
    "e8b35212b43fd673de7fd86ced813fe44a2b126132a52b1c394d227e04917f4c",
    "tinypar",
);

pub(super) fn asset_path(artifact: &ModelArtifact) -> Result<PathBuf> {
    Ok(models::models_dir()?.join(artifact.local_name()))
}

pub(super) fn assets_ready() -> bool {
    [&VAD, &PARAGRAPHS].iter().all(|artifact| {
        asset_path(artifact).is_ok_and(|path| models::artifact_receipt_matches(&path, artifact))
    })
}

/// Shared assets download once. Their individual byte counts do not reset the
/// selected pack's progress.
pub(super) fn install_assets(canceled: &AtomicBool, stage: &AtomicU8) -> Result<()> {
    for (artifact, name) in [
        (&VAD, "TinyASR voice activity detection"),
        (&PARAGRAPHS, "TinyASR paragraph formatting"),
    ] {
        models::download_artifact(artifact, name, canceled, &AtomicU64::new(0), stage)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn published_packs_have_unique_ids_files_and_known_languages() {
        let mut ids = HashSet::new();
        let mut files = HashSet::new();
        assert_eq!(PACKS.len(), 33);
        for pack in PACKS {
            assert_eq!(
                pack.id.as_str().parse::<TranscriptionModelId>().unwrap(),
                pack.id
            );
            assert!(ids.insert(pack.id));
            let artifact = pack.runtime.artifact().unwrap();
            assert!(files.insert(artifact.local_name()));
            assert!(artifact.bytes > 0);
            assert_eq!(artifact.sha256.len(), 64);
            for &language in pack.languages.iter() {
                assert!(
                    models::is_known_language(language),
                    "unknown TinyASR language {language}"
                );
            }
        }
        let persian = definition(PERSIAN_ENGLISH);
        for mode in ["fa", "en", "fa-en", "auto"] {
            assert!(persian.supports_language(mode));
        }
    }
}
