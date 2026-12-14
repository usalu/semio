# Lossless WebP RIFF Framing

The VP8L crate owns a funded cursor for simple single-image RIFF WebP. It borrows the source, reads one fixed-header byte per paid turn, and exposes the VP8L payload after validating signatures, RIFF and chunk extents, and padding. Denied and cancelled turns preserve the frontier. Extended, animated, lossy, and ancillary-chunk containers are refused. This does not connect WebP to ImageDecodeJob or complete raw VP8L decoding.

The neutral fixture in `🧪️tests/🔣️container.json` wraps an existing lossless payload. Sharp independently decoded its full RIFF bytes to 4 × 1 RGBA pixels, each [23, 0, 67, 255]. Tests cover the fixture, malformed signatures and lengths, truncation, trailing bytes, padding, refusal, and cancellation.

Coordinated `repo cargo --store=shared --configuration=prototype --parallelism=1 -- test -p semio-framework-pixels-vp8l --lib` passed 29 tests on 2026-12-12. Sharp ran through `repo tools exec --light node` using the installed development dependency; there is no new runtime dependency.

Files: `🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🦀️.rs`, `🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/📦️container/🦀️.rs`, `🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🧪️tests/🔣️container.json`.
