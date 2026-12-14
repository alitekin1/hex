# TinyASR source in Hex

Upstream: https://github.com/dkaraush/tinyasr/tree/525b2b7746dc7d08d89227741956cae111c31232

This snapshot contains the Rust sources, C headers, Cargo manifest, README,
and license. Hex changes the file iterator to report the language of the
piece it actually returned when TinyPar prefetches future pieces. It also
suppresses an unused-field warning when the C API feature is disabled.
`rustfmt.toml` keeps the vendored formatting intact.
