# Raster top crate compile memory (2026-12-15)

Status: PARTIAL. The cause is measured, the test is split out, fixed and passing. The 4 GB goal is NOT reached (see Open).

## Measured peaks
Source: `.cache/b/r/m/build-telemetry/units-darwin-arm64.jsonl` (per-unit peak of the largest process) and `-Z time-passes`.

| Unit | Peak |
|---|---|
| `semio-s-artifact-raster-raster` `authoring_law` test target | 7411 MB |
| `semio-s-artifact-raster-raster` lib test harness (`--lib` test, 42.9k lines) | 7105 MB |
| `semio-s-artifact-raster-raster` lib (rlib/check) | 1252 MB |
| new `...-authoring-law-tests` lib test (31 lines), opt-0 | 6522 MB |
| same, cgu-64 + opt-1 | 6080 MB (-7%) |
| same, closure without wasmtime | 6632 to 6681 MB |

Hint file `~/Library/Caches/semio/host-capacity/cargo-peak-hints/semio-s-artifact-raster-raster.json` holds 7834.

## Cause
It is not rustc. `-Z time-passes` on a 5-line probe test shows rustc at 1.25 GB peak; `run_linker` takes 17 of 22 s. The 6.5 to 7.4 GB is the macOS linker linking the test binary: 899 to 1121 rlibs, 8.5 GB of inputs (stdio format bridges 3.9 to 5.8 GB, framework 0.9, plugin 0.8, raster 0.6). Any raster test binary that links the editor therefore costs about 6.5 GB. Source size and generics are irrelevant: a trivial test peaks identically. Hence opt-level/codegen-units give only 7%, `-Wl,-ld_classic` gives nothing, and rust-lld fails on this SDK (malformed `.tbd`).

## Changes made
1. New crate `semio-s-artifact-raster-raster-authoring-law-tests` at `.../✏️editor/🧪️tests/⚖️authoring-law/📦️packages/🦀️rust` (existing test file is its lib, `#![cfg(test)]`), registered in the raster workspace members and `📋️build-owners.json`. The `[[test]] authoring_law` target and its now-unused dev-deps (plugin testing feature, mutations-layers, serde_json) are removed from the top crate. This removes the 7.4 GB target from the top crate.
2. Removed `semio-os` (whole host: wasmtime, ring, zstd-sys, 1121 rlibs) from `raster-io` and `raster-io-media-bridge`. They only used `rasterize_svg_to_png_base64`, so they now depend on `semio-os-host-media-raster` (workspace dependency added; `semio-os` workspace entry removed). Four call sites and three doc references updated. Verified with `cargo tree -i wasmtime`: gone from the closure.
3. Stale test assertion fixed: raster rows are the binary `Pack` frame, not `"op"`+JSON. The law now asserts `row == mutation.encode_op()`, decodes it with `decode_op`, compares with an independent serde_json document, and checks the inverse decodes to `DeleteLayer`.
4. No `.cargo/config.toml` profile entry kept: opt-level 1 / cgu 64 measured only -7%, so it is not justified (rule: only if it measurably cuts).
5. Tried and reverted: narrowing `RasterPlayApp::Members` to the image member (cut 1.9 GB of link input, peak unchanged at 6632 MB; behaviour change, so reverted).

## Test results
- `test -p semio-s-artifact-raster-raster-authoring-law-tests`: `1 passed` (authoring law, apply/undo/redo through the real store) after fix 3. The `author_through_document_store` helper (funded from the quoted demand) works; no change needed.
- The coordinator's `UiPanelLabels::artifact_section` change: raster `editor` and `editor-panels` compile with it (both built in the runs above).
- `test -p semio-s-artifact-raster-raster` was NOT completed: the last attempt died with "No space left on device" (the host disk was full from concurrent builds), and its lib test harness (7105 MB) is still above the broker grant.

## Open (needs a decision)
Every unit that links the raster editor stays at about 6.6 GB (new law crate) and 7.1 GB (top lib test harness). Options, in order:
1. Link-input diet: the link closure is dominated by stdio format bridges pulled in by `raster-io`. Make import/export bridges a separate crate (or feature) that only the host and the top crate need, so the editor and law tests link without them.
2. Run the law as a wasm/component test instead of a native test binary.
3. A host linker with lower memory (ld-prime flags or a working lld) via repo launcher.
Re-measure with: `--config 'unstable.profile-rustflags=true' --config 'profile.dev.package.<crate>.rustflags=["-Ztime-passes"]'` (no dependency rebuild) and read the unit peak in the telemetry jsonl.

## Files changed
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.toml`, `📦️packages/🦀️rust/Cargo.toml`
- `.../🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/⚖️authoring-law/🦀️.rs` and new `📦️packages/🦀️rust/Cargo.toml`
- `.../🚪️io/📦️packages/🦀️rust/Cargo.toml`, `🚪️io/🖼️media-bridge/📦️packages/🦀️rust/Cargo.toml`
- `.../🚪️io/🦀️.rs`, `📥️import/.../🎨️svg/🔖️1.1/✳️any/🦀️.rs`, `🧩️composite-and-media/🦀️.rs`, `🧪️tests/🔬️unit/🦀️.rs`, `🌉️semio-bridge/🦀️.rs`
- `📋️build-owners.json`
