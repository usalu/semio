# Pixels VP8L Split (2026-12-14)

Cause: `semio-framework-pixels-vp8l` closure was 317263 bytes in 31 non-test `.rs` files (about 499 KB and 48 files with test modules and JSON fixtures), above the 262144 byte and 32 file caps (`process.source.boundary-exceeded`, 25 files read, 265294 bytes). The admission policy (`native-build/📥️source/🎟️admission/🟦️.ts`) counts every file reachable from the crate root through `mod`/`#[path]`/`include!`. Inline `#[cfg(test)]` modules and their `tests.rs` files count whenever the unit is a test unit (`--all-targets`), because the cfg is evaluated per unit with `--test`. `include_str!` JSON fixtures count separately under the embedded ceiling. A separate test crate or `tests/` target would be its own unit, but the tests are white-box unit tests that use crate-private items, so the split follows domain lines instead.

## New crates (under `🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/`)

Same convention as the codecs split: `<dir>/📦️packages/🦀️rust/Cargo.toml` with `[lib] path` at the unmoved source root. Dependency order is strictly layered.

| Crate | Dir | Contents | Depends on |
|---|---|---|---|
| `semio-framework-pixels-vp8l` | `.` (root `🦀️.rs`) | header and bit cursor, `source_bit`, `container`, `transform_tag`, `subtract_green`, `retire_one` | value |
| `semio-framework-pixels-vp8l-huffman` | `🎼️huffman` | canonical prefix tables, description/dispatch/simple/normal codes, paged tables, `PrefixTable` trait | vp8l, value |
| `semio-framework-pixels-vp8l-entropy` | `🎨entropy` | literal, backref, color cache, prefix, output store and workspace | vp8l, huffman, value |
| `semio-framework-pixels-vp8l-job` | `🎞️job` | RIFF-to-pixels prelude, tables, allocation, owned decoder | vp8l, huffman, entropy, value |

Cycle breaks: `PrefixTable` (trait and impls for `Vp8lHuffman`, `PagedCanonicalBuilder`) moved from entropy to the huffman root; `retire_one` moved from `🎞️job/♻️retire-one` to `🧬️vp8l/♻️retire-one` (shared by huffman, entropy, job); `source_bit`, `HeaderState` and `subtract_green::inverse` became `pub`; cross-crate `pub(crate)`/`pub(super)` items in huffman, entropy and the core modules became `pub`. Paths `crate::job::*`, `crate::huffman::*`, `crate::entropy::*`, `super::super::*` were rewritten to the owning crate. No re-export shims.

Tests that crossed a new boundary moved to the upper crate: the cross-page header/transform/prefix test (from the core `🧪️tests.rs`) and the huffman dispatch test file (`🎼️huffman/🧾️dispatch/🧪️tests.rs`, now `🎨entropy/🧪️dispatch-tests.rs`, its fixtures use `../🧪️tests/`). Fixture JSON stays in place.

## Sizes (my script `source-pressure.py`, bytes / files / raw lines; caps 262144 / 32 / 4000)

| Crate | non-test | with test modules |
|---|---|---|
| vp8l (core) | 22217 / 5 / 323 | 35771 / 9 / 494 |
| huffman | 129447 / 11 / 806 | 159722 / 16 / 1113 |
| entropy | 68923 / 8 / 612 | 129181 / 14 / 1179 |
| job | 97650 / 7 / 554 | 155620 / 9 / 796 |

Worst case is huffman with tests: 61% of the byte cap, 50% of the file cap, 28% of the line cap, so every crate is at least 39% under every cap. JSON fixtures (largest `📦️container/paged-webp.json`, 8.8 KB) count only against the embedded ceiling.

## Callers updated

- `🧰️framework/Cargo.toml`: `exclude` list now has the vp8l, huffman, entropy, job manifests (see conflict note). `Cargo.toml` (repo root) `members`: added huffman, entropy, job next to vp8l.
- `📋️build-owners.json`: owner entries for the three new crates next to `semio-framework-pixels-vp8l`.
- `🖼️image/📥️decode/📦️packages/🦀️rust/Cargo.toml`: dependency `semio-framework-pixels-vp8l` replaced by `semio-framework-pixels-vp8l-job`; `🖼️image/📥️decode/🦀️.rs` imports `semio_framework_pixels_vp8l_job::{owned_decoder,allocation}`.
- No `workspace.dependencies` entry existed for vp8l (path dependency only). `grep` over all Cargo.toml: the image crate was the only dependent.

## Verification

`repo cargo ... check -p <crate> --manifest-path 🧰️framework/Cargo.toml` (lib targets): exit 0 for `semio-framework-pixels-vp8l`, `-huffman`, `-entropy`, `-job` and `semio-framework-pixels-image`; the image run with `--all-targets` also exit 0. Source admission passed for all (no breach).

`--all-targets` for the four vp8l crates: the only errors are `E0433 cannot find module or crate serde_json` in test modules. The framework `Cargo.lock` omits dev-dependencies for every crate (same for `semio-framework-pixels-gif`, which fails with `base64`), so this is environmental and was already so for the old crate. Because it is a resolution error, rustc stops before type checking the test targets, so test bodies are resolved (imports and visibility) but not type-checked. A temporary rewrite of `serde_json::` to `semio_framework_value::serde_json::` to get past it could not be completed (see below) and was reverted exactly.

Layout workspace check (once, `--message-format=short`): exit 101 after source admission passed for the whole closure; the only errors are in `semio-os-store-codec-registry` (`OriginalPairIdentity`, `OriginalVerifiedPair` missing, `verify_identity`, `admit_genesis`), unrelated to pixels. No pixels crate appears in any error. This run happened before the conflict below.

## Concurrent-edit conflict (not mine, blocks further `repo cargo` runs right now)

At about 21:43 `🧰️framework/Cargo.toml` and the root `Cargo.toml` were rewritten by another stream (stale write: it brought back `🎞️codecs` and dropped the earlier gif/image/jpeg/png/raster entries; I re-applied those and my new entries). Since then every `repo cargo` run fails with `Cargo.lock ... cannot be refreshed ... 🎠️kernel/📦️packages/🦀️rust/Cargo.toml is a member of the wrong workspace`. Cause: someone is moving `semio-framework-kernel` (its `workspace` key changed from 4 to 5 levels up) and `🧰️framework/Cargo.toml` lists it twice (`members` line about 179 and `exclude` line about 581) while the root `Cargo.toml` does not list it. That stream has to finish the move (remove from framework `members`, add to root `members`). After that, re-run the `--all-targets` checks for the four vp8l crates and `semio-framework-pixels` (facade), and the Layout check once.

## Crates near a cap in the Layout closure

Admission itself warns only above 90% and only on fresh (non-memoized) runs. Warnings in the last 400 run logs (exact counts): `semio-framework-value-native-decoding` 259019 of 262144 bytes (99%, within 3%), `semio-ui-contract-values` 251294 bytes (96%) and 3699 lines (92%), `semio-framework-job-context-step` 238852 bytes (91%), `semio-framework-io-sqlite-snapshot` 237691 bytes (91%).

`source-pressure.py` in this ticket folder (run from the repo root, argument is the minimum ratio, default 0.8) approximates the closure with a regex walker: bytes match the admission exactly for native-decoding, but it overcounts some crates by a few percent and counts raw lines instead of active lines, and it reports some crates over 100% that the real admission passed, so treat it as an upper-bound hint. Non-test closures it puts at or above 97% of a cap among the 1145 crates in the Layout lock: `semio-os-flow-host-session` (bytes), `semio-plugin-guest-contract` (bytes), `semio-plugin-document-media` (bytes 99.5%), `semio-plugin-publication-mounted` (bytes 99.3%), `semio-framework-replication-history` (bytes 99.2%), `semio-ui-contract-values` (bytes), `semio-plugin-window-config` (bytes 98.9%), `semio-plugin-runtime-ops` (bytes 98.9%), `semio-os-infinite-world-interaction` (lines 98.9%), `semio-framework-value-native-decoding` (bytes 98.8%), `semio-plugin-reactor-turn` (bytes 97.6%), `semio-plugin-decl-views` (bytes 97.3%, files 27 of 32). With test modules it adds `semio-framework-value-native-outcome`, `-control-contract`, `semio-plugin-reactor-jobs`, `semio-os-flow-host-core` (lines 98.4%, files 28/32), `semio-ui-draw-contract`, `semio-framework-value-snapshot-projection`, `semio-framework-canvas-scene`, `semio-os-infinite-world-model`, `semio-framework-value-persistent`. Split first: native-decoding (confirmed 99%), then document-media, publication-mounted, replication-history, window-config, runtime-ops.
