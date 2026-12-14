# TinyASR in Hex

TinyASR is an optional Rust backend. The feature links the pinned upstream
v9 engine and loads its original quantized TZF weights. The model picker uses
Hex's normal download, checksum, progress, and removal flow. The 33 packs and
their language codes come from the files at upstream revision
`525b2b7746dc7d08d89227741956cae111c31232`. The catalog pins the compressed size
and SHA-256 for each pack. One shared Silero VAD asset and one shared TinyPar
asset download on first use. Later transcriptions read local files.

## Build and launch on macOS

From the repository root, with Rust and Xcode installed:

```sh
export PATH="$HOME/.cargo/bin:$PATH"
export DEVELOPER_DIR=/Applications/Xcode.app/Contents/Developer
./scripts/build-tinyasr-app.sh
open -a "$PWD/target/app/Hex Test.app"
```

The script uses Hex's bundle builder, produces an ad-hoc-signed **Hex Test.app**
and defaults to two Cargo build jobs. The bundle ID is `anomaly.hex.test` and
the default data directory is `~/Library/Application Support/hex-test`.
A released Hex installation keeps its separate bundle and data. For an optional
copy to Applications without replacing an existing test bundle:

```sh
mkdir -p "$HOME/Applications"
test ! -e "$HOME/Applications/Hex Test.app" &&
  ditto "$PWD/target/app/Hex Test.app" "$HOME/Applications/Hex Test.app"
open -a "$HOME/Applications/Hex Test.app"
```

To build a local **Hex.app** with the regular `anomaly.hex` bundle identity
and data directory, run `./scripts/build-tinyasr-app.sh --local`. The output is
`target/app/Hex.app`, ad-hoc signed with automatic updates disabled. This mode
builds the app without installing it. The regular bundle identity uses
`~/Library/Application Support/hex`; the test profile stays in `hex-test`.

Enable **TinyASR** in Labs. In **General → Local transcription**, choose
**TinyASR · en-fa**. Enable **Live text** in Labs to display partial text;
the dictation worker can still stream while recording with that display off.
**Add model file…** accepts `.tzf` and `.tzf.gz`. The import checks the original
container with TinyASR and retains the native quantization.

The same operations are exposed through this bundle's executable:

```sh
hex_test="$PWD/target/app/Hex Test.app/Contents/MacOS/hex"
"$hex_test" labs on tinyasr
"$hex_test" labs on live-text
"$hex_test" model install tinyasr-en-fa --language fa-en
"$hex_test" status --json
"$hex_test" transcribe speech.wav --model tinyasr-en-fa --language fa
"$hex_test" model import /path/to/another.tzf.gz
```

## Language boundaries

English uses the `en` decoder. Persian uses the `fa` decoder, whose
vocabulary includes English tokens in this model. **Persian + English**
starts its live hypothesis in Persian and compares both decoders per
decoded piece during refinement. **Auto** compares the allowed languages
of the active pack per decoded piece. **Only my languages** can restrict
Auto's language set. The native stream uses greedy
partials, Silero VAD, the model's end-of-turn head, and full-context refinement.
Offline file transcription also exposes native word and segment timing.

TinyASR has no public hotword, prompt, or token-level language ID interface.
Tinylid is a separate audio classifier. It can suggest a language and pack
for a speech window, but window classification cannot recover a missed brand
name and can mis-route short or mixed utterances. This build keeps automatic
selection within the active pack. Switch installed packs in the picker.

Hex applies its configured Output steps after dictation. Existing local
word replacements can correct a spelling the decoder actually produced.
The native engine path adds no transliteration, translation, or glossary
substitution. Raw output is available via **Dictate without processing**
or the `hex transcribe` command.

## Verification

- Enable TinyASR and Live text in the test bundle. Download `en-fa`, switch
  between Persian, English, Persian + English and Auto, then switch to an
  installed GGUF model and back. A freshly chosen pack downloads on demand.
- Import the same pack from a TZF and from a gzip copy. Try a truncated gzip,
  then delete an unselected import and confirm the source file still exists.
- Record a short phrase, a long dictation with pauses, and a mixed utterance
  with English technical terms. Observe tentative text, final punctuation,
  and the result in History. Try a shortcut, automatic insertion, and clipboard
  restore in a scratch document. Compare raw and processed outputs if you use
  local vocabulary replacements.
- Disconnect networking after the initial setup and repeat dictation. For
  an automated desktop run, launch the test bundle with `HEX_AUDIO_FIXTURE`
  pointing to a WAV file and use `hex dictation stop --print` to avoid pasting.
- The Rust tests cover catalog IDs and language codes, malformed/oversized
  gzip data, and mixed-script word assembly. Full platform verification still
  needs supported Windows and Linux test hosts.

## Redistribution

Hex's original source is MIT. TinyASR, its public packs, and TinyPar are
GPL-3.0-or-later. Silero VAD is MIT. TinyASR itself has no Rust dependencies.
The feature is off in ordinary Cargo builds and the optional test app is
ad-hoc signed for local use. Distribution of the statically linked app needs
GPL-compatible terms for the combined work, complete corresponding source
and build instructions, and the applicable dependency and asset notices.
Review the platform distribution and signing terms, along with existing
models' separate licenses, before shipping. This work does not publish a
binary or any model weights.

## Measurements on Apple Silicon

Measured on an Apple M4 Pro with four TinyASR inference threads. The native
harness ran with networking denied by the macOS sandbox. It loaded the
uncompressed `en-fa`, VAD and TinyPar files in 75 ms and peaked at 158 MiB
resident memory. The process averaged 29% of one CPU over 20.5 seconds of
paced input, including idle waits between input blocks. Hex's GUI and
compressed model loading are outside these runtime measurements.

| Speech clip | Duration | Full-context decode | Real-time factor | First partial from clip start | Finalize after last feed |
| --- | ---: | ---: | ---: | ---: | ---: |
| English, `1936362254666654691.wav` | 3.30 s | 47 ms | 0.014 | 1.30 s | 57 ms |
| Persian, `2812083557174104087.wav` | 11.70 s | 120 ms | 0.010 | 2.58 s | 26 ms |

The Persian clip starts with 2.19 seconds of silence. In Hex file
transcription, five English FLEURS dev clips had 4 edits over 74 reference
words (5.4% WER). Four Persian dev clips had 7 edits over 93 words (7.5% WER).
Scoring ignored case and punctuation and normalized Arabic yeh/kaf and
zero-width spacing. These small convenience samples do not establish
population accuracy. Source: [Google FLEURS, CC BY 4.0](https://huggingface.co/datasets/google/fleurs).

A synthetic English sentence preserved four of five target identifiers in
English mode (GitHub, Rust, API and Claude). Vercel came out as “Versal”.
Two splices of synthesized “GitHub” into real Persian speech both dropped
the English word in the initial Persian + English implementation. No
natural bilingual corpus was tested. The Persian and English monolingual
results do not establish intra-sentence code-switching accuracy.

After enabling both decoders in Persian + English, the same synthetic
English clip produced English in both the packaged file command and a
native streaming session. A real FLEURS Persian clip still produced
Persian. A concatenation separated by 3.3 seconds of silence produced both
languages. A 1.8-second separation and an in-sentence “GitHub” splice
still dropped the English in the packaged file command.

## Local test results

- 199 focused Rust tests passed with TinyASR enabled and a fresh application
  support directory. The regular repository check stops at the existing
  1,501-line iOS autocorrect source file, so these tests were run through the
  same nextest profile directly.
- All 33 pinned TZF packs loaded in the native v9 runtime. The app downloaded
  and selected `en-fa`, imported raw TZF and gzip TZF, switched to an imported
  `en-km`, transcribed with it, switched back, and removed the test imports.
  The source files stayed in place. A truncated TZF was refused.
- Hex transcribed a 2-second clip and a 33-second repeated-speech fixture.
  The desktop bundle opened and answered its control CLI. macOS Accessibility
  permission blocked an end-to-end shortcut and paste test on the final
  ad-hoc-signed bundle. The paced offline harness produced partial and final
  transcripts from the native engine independently of that permission.
