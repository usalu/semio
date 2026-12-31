# Acoustic artifact exchange

The native room declaration exposes four schema documents and registers these conversions.

| Source | Destination | What the destination contains |
| --- | --- | --- |
| Acoustic room | Stdio JSON | Portable scene geometry, boundary absorption, atmosphere, sources and listeners |
| Stdio JSON | Acoustic room | Validated scene or Studio project recreated as a revision-zero editable room |
| Acoustic room | Stdio CSV | Six octave rows with Sabine and Eyring RT60 estimates and air attenuation |
| Acoustic room | Stdio WAV | Two-second stereo impulse response at 24 kHz for the first source and listener |

The WAV export uses the native preview cursor. CSV and WAV are derived projections and report omitted room information through the conversion diagnostics. Undefined decay estimates are empty CSV cells. The native room editor has localized add and remove controls with stable IDs and an eight-per-kind limit. Removing the last point of either kind is disabled.

## Verification

- Hub lockfile resolution passed for 397 workspace packages with both new first-party codec edges (`20261231T161058076Z-74587-zrozt7`).
- Six native source modules passed Rust syntax parsing (`20261231T161326963Z-82366-joabyr`). Authored linked tests cover one-way route resolution, exact WAV agreement with the renderer, CSV pack round-trip, and undefined decay fields.
- Python's independent WAV reader verified the standalone Rust cursor output has 48,000 stereo PCM16 frames, binaural arrivals and a modeled tail (`20261231T161305649Z-81118-qwzika`). The standalone cursor bytes also match the Rust engine's full renderer.
- Ajv validates the four named documents. The CSV schema check uses d3-dsv on a fixture projection from the independent JavaScript engine (`20261231T161419559Z-85554-2i1apk`). The native CSV Pack bytes still require the linked Rust test. The complete browser and artifact schema suite passed all 81 tests (`20261231T161524450Z-88404-g6a9kz`).
- All 18 assets of the staged GitHub Pages build match the release fingerprint (`20261231T161419559Z-85555-y47au6`).

The Trinity viewer manifest is present. The local Hub run `20261231T160903014Z-66329-kt9cu6` reached the 300-second managed memory wait limit before compiler admission. The macOS and Linux fleet operation attempts reported no ready checkout (`20261231T161240360Z-80070-fe6o3b`, `20261231T161326966Z-82368-f9ankk`). The linked plugin, native host interaction, and live exchange remain unverified. The native STL geometry route is now authored. Mounted file-picker and download actions remain open. [STL geometry exchange](ARTIFACT-STL-GEOMETRY.md)

## Current export

See [the full Acoustic analysis CSV report](NATIVE-ANALYSIS-CSV.md) for the current route and its verification.
