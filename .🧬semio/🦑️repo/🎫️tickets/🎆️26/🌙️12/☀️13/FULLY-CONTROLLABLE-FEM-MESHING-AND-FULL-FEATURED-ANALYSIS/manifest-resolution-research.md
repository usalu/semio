# Manifest Resolution Research

- `cargo metadata --no-deps --format-version 1 --manifest-path 🌎️hub/Cargo.toml` succeeds on the current checkout. The EN 1998 workspace manifest contains evaluator, pipe and tank workspace dependencies.
- Framework metadata fails because `semio-ui-wgpu-raster-index` points to a missing manifest under `surfaces/🚚️resource/📄️raster-sources/📦️packages/🦀️rust`.
- The raster sources implementation exists at `📄️raster-sources/🦀️.rs`, but its test-only code still depends on `super::paged_checkpoint`; `paged-checkpoint/🏦️bank/🦀️.rs` also reaches back into `raster_sources`. The existing source is therefore not yet an independently testable crate. A manifest alone would disguise an incomplete ownership extraction.
- The repo cargo launcher fell back to the stored generation because the live launcher cannot import `checkout-snapshot/💽️volume/🟦️.ts` and did not return promptly. Native metadata was used for the read-only verification.

- Rechecked for extraction recovery: raster-sources unconditionally references missing 🧱️roster/🦀️.rs and exports MountedRasterRoster. No implementation exists in the checkout. The tests also reference absent 🧪️tests/🔣️mounted-roster.json. The roster is used by renderer pending-raster and has paid allocation, cancellation and retirement semantics tested by the existing suite. Reconstructing it requires implementing that actual behavior, not merely wiring manifests or relocating tests.
