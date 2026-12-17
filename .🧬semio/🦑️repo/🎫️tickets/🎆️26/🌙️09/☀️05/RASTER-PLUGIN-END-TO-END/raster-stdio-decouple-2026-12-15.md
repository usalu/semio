# Raster: decouple the stdio format bridges from the editor link closure (2026-12-15)

Status: PARTIAL. The structural split is done and `check -p semio-s-artifact-raster-raster-io -p semio-s-artifact-raster-raster-io-formats --tests` passed (exit 0, log `🗑️generated/stdio-decouple-check2.log`). The peak measurement, `test -p semio-s-artifact-raster-raster` and the hub `check` could NOT be run: the shared `repo` tool was broken by another agent for the last 2.5 hours (see Measurement).

## Before (from `raster-top-crate-compile-memory-2026-12-15.md`)
| Unit | Peak |
|---|---|
| top crate `semio-s-artifact-raster-raster` lib test harness | 7105 MB |
| every unit linking the editor (law crate, editor tests) | about 6.6 GB |
| link inputs | about 900 rlibs, 8.5 GB, 3.9 GB of it `semio-s-artifact-stdio-*` |

Closure of `semio-s-artifact-raster-raster` (`cargo tree -e normal,dev`, unique crates): 952 crates, 305 of them `semio-s-artifact-stdio-*`.

## Dependency path (why the bridges were linked)
1. `semio-s-artifact-raster-raster-io` (crate at `.../✳️any/🚪️io/📦️packages/🦀️rust`) was one crate holding two unrelated things: the lean image/png core (composite, asset minting, binary/text/sqlite snapshot io, scene projection) and the whole format transfer (8 serializers, 9 deserializers, composer registry, builder/analyzer/composer facets).
2. Because of that it depended on every format codec: `stdio-bmp`, `-gif`, `-jpg`, `-json`, `-png`, `-svg`, `-tiff`, `-semio-drawing` (+ `-import`, `-export`), `-semio-base`, `-semio-base-registry`, `-semio-image` (+ `-import`, `-export`), and via `semio-os-host-media-raster` the resvg stack.
3. `raster-io` is a dependency of the whole editor: `editor`, `editor-commands`, `editor-commands-2`, `editor-panels`, `editor-session`, the viewer, `raster-mutations-*` test companions, every `editor/🧪️tests/*` crate, and the top crate itself. So each of those units, and every test binary of them, linked all stdio bridges.
4. The top crate's `declaration()` called `raster_io::io_registry::entries()`, which is what forced the registry (and all serializers) into the top crate's lib and its test harness.

## Fix
New crate `semio-s-artifact-raster-raster-io-formats` at `.../🚪️io/🏭️format-bridges/📦️packages/🦀️rust` (root `🚪️io/🏭️format-bridges/🦀️.rs`). It owns, by `#[path]` mounts (no file had to move, same pattern as `🖼️media-bridge`):
- `📥️import`, `📤️export` serializers and `🧭️taxonomy-mounts` (bmp, gif, jpg, json, png, svg, tiff, dwg import),
- `🎹️derived-composition-and-registry` (`RasterComposerComposition`, `io_registry::entries()`),
- `🏗️derived-construction-and-analysis` (builder, analyzer, composer facets),
- new `🏛️vector-and-gif-bridge` (moved out of media-bridge: drawing dialects, page fitting, `dispatch_drawing_to_svg`, gif 87a remap, `raster_document_json_to_svg`, `raster_document_from_dwg_drawing`, `ensure_stdio_drawing_registered`),
- the format tests (bmp/png round trips, TypeScript parity fixtures, svg composite, dwg import) in `🏭️format-bridges/🧪️tests/🦀️.rs` and the existing `🧪️tests/🔬️dwg-import`.

`raster-io` (core) keeps: png/semio-image bridge, composite, asset minting, `raster_asset`, `artifact_kind`, snapshot io, scene projection, `testing`. New small file `🪪️asset-and-kind/🦀️.rs` holds `raster_asset` and `artifact_kind` (split off the construction file). Its dependencies dropped: bmp, gif, jpg, json, svg, tiff, semio-drawing (+import/export), semio-base, semio-base-registry, `semio-os-host-media-raster`. `media-bridge` dropped the same set.

Composition: `semio_s_artifact_raster_raster::declaration` now takes the composer table: `declaration(composers: &'static [ComposerEntry])`. The top crate no longer depends on any format code. The hub (`semio-hub-raster`, `🌎️hub/🧩️compositions/🖨️raster/🦀️.rs`) passes `semio_s_artifact_raster_raster_io_formats::io_registry::entries()` (exposed as `artifacts::raster_formats`), and `semio-hub-raster` depends on the new crate; so `semio-hub-raster-component` (the wasm cdylib) still registers all 7 export and 8 import composers, with the same runtime behaviour. The `import_stdio_kinds`/`export_stdio_kinds` lists stay in core (plain strings), so `artifact_kind()` is unchanged.

Registration: raster workspace `members` and `[workspace.dependencies.semio-s-artifact-raster-raster-io-formats]`, `📋️build-owners.json` entry, and the package list in `📦️packages/🦀️rust/📜️script.ts`. Source boundary: the new crate mounts 22 files, 22 files, far below 32 files / 256 KiB; `raster-io` shrank.

## Remaining stdio in the editor closure (honest finding)
After the split the editor closure still contains stdio crates that are NOT raster-io format bridges:
- `stdio-semio-image-import` / `-export` and with them `bmp/gif/jpg/png/tiff` codecs: the png-to-image bridge needs the image hub, which links all five pixel codecs (stdio-owned crate, 96 stdio crates).
- `RasterPlayApp::Members = stdio-semio-members` (`✏️editor/🖥️app/🦀️.rs:148`): registers all 18 semio subsets (145 stdio crates). A previous attempt to narrow this to the image member was reverted as a behaviour change; I did not repeat it.

## Measurement
Closure of `semio-s-artifact-raster-raster` with `repo cargo -- tree -e normal,dev` (unique crates), measured after the raster-io cut and BEFORE dropping `stdio-semio-base-registry` from core:
| | crates | stdio crates |
|---|---|---|
| before | 952 | 305 |
| after raster-io/formats split | 834 | 244 |
`resvg`, `png`, `gif`, `image-webp`, `semio-os-host-media-raster`, all `stdio-dwg-*`, `stdio-dxf-*`, `stdio-json-*`, `stdio-svg`, `stdio-semio-drawing*` left the closure. `cargo tree -p stdio-semio-base-registry` shows it alone pulls 150 stdio crates (every semio subset), so afterwards I removed it from core and media-bridge (the png/image path only needs `semio-image` io registration plus the two image conversions); the formats crate registers it itself inside `ensure_stdio_drawing_registered`. This last edit is NOT compiled or tested yet.

NOT measured (blocked): after `check` I ran `test -p semio-s-artifact-raster-raster` eight times. Runs 1-5 died on, in order: a Cargo manifest typo of mine (fixed), "No space left on device" and the 8 GiB volume floor (other agents' lanes), a SIGTERM from a concurrent run, and a capacity refusal (only 1181 MB grantable above the floor, 11.9 GB held by other apps). From then on `repo` itself refused every call ("installed repo does not match the checkout's contract", `[stale-binary-contract]`, later "path dependency has no manifest ... commit-witness"): another agent is mid-refactor of `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity` (imports of the missing `🧗️ladder/` and `🎫️gate/⏱️schedule/` modules) and its reinstall was still running. The retry wrapper `stdio-decouple-run.sh` (up to 90 attempts) is still polling and will write the result into `🗑️generated/stdio-decouple-top-test-7.log`; the peak is then readable from `.cache/b/r/m/build-telemetry/units-darwin-arm64.jsonl` (key `semio-s-artifact-raster-raster@semio_s_artifact_raster_raster|host|dev|lib`, last value 7104 MB at 14 05:49).

Expected effect (not measured): the editor still links `stdio-semio-image-import/-export` (bmp/gif/jpg/png/tiff codecs, 96 stdio crates) and `stdio-semio-members` (18 subsets, 145 stdio crates), so I expect a clear drop from 7.1 GB but cannot claim "under 4 GB". If the measured peak stays above the grant, the next structural step is `RasterPlayApp::Members` (move `SemioMembers` into the composition, keep only the image member in the editor) and splitting the image hub codecs in stdio.

## Verification still to run (in this order)
1. `repo cargo ... -- check -p semio-s-artifact-raster-raster-io -p semio-s-artifact-raster-raster-io-formats --tests` (re-verifies the base-registry edit).
2. `... -- test -p semio-s-artifact-raster-raster-io -p semio-s-artifact-raster-raster-io-formats` (png round trip without base-registry in core; bmp/png/dwg/parity tests).
3. `... -- test -p semio-s-artifact-raster-raster`, then read the telemetry peaks of the top crate and the editor test units.
4. `check -p semio-hub-raster-component` on the native target (hub workspace `🌎️hub/Cargo.toml`, expects the new path dependency of `semio-hub-raster`).

## Files changed
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🦀️.rs` (declaration takes composers), `Cargo.toml` (member + workspace dependency), `📦️packages/🦀️rust/📜️script.ts`
- `.../🚪️io/🦀️.rs`, `📦️packages/🦀️rust/Cargo.toml`, `🌉️semio-bridge/🦀️.rs`, `🧩️composite-and-media/🦀️.rs`, `🖼️media-bridge/🦀️.rs` + `📦️packages/🦀️rust/Cargo.toml`, `🏗️derived-construction-and-analysis/🦀️.rs`, `🧪️tests/🔬️unit/🦀️.rs`
- new: `.../🚪️io/🏭️format-bridges/` (`🦀️.rs`, `📦️packages/🦀️rust/Cargo.toml`, `🏛️vector-and-gif-bridge/🦀️.rs`, `🧪️tests/🦀️.rs`), `.../🚪️io/🪪️asset-and-kind/🦀️.rs`
- hub: `🌎️hub/🧩️compositions/🖨️raster/🦀️.rs`, `📦️packages/🦀️rust/🦀️.rs`, `📦️packages/🦀️rust/Cargo.toml`
- `📋️build-owners.json`
- ticket: `stdio-decouple-run.sh` (retry wrapper for capacity refusals)

## Final status 2026-12-15

The retry wrapper exhausted 90 attempts (`🗑️generated/stdio-decouple-top-test-7.log`, last refusal `stale-binary-contract`, reinstall still running). The base-registry removal, the peak measurement, `test -p semio-s-artifact-raster-raster` and the hub `check` remain unverified. Re-run them once `repo` reinstall finishes.

## Compile fix 2026-12-16

State found: the raster-io side of the split was not in the tree (raster-io lib still mounted the registry, construction and taxonomy mounts, media-bridge still held the drawing/gif/svg/dwg bridges and all stdio deps, the top crate `declaration()` and the hub were unchanged). Redone:
- `🚪️io/🦀️.rs` (raster-io core): now only mounts binary, text, sqlite, scene-projection, `🪪️asset-and-kind` and the media-bridge re-export; registry, construction/analysis, taxonomy mounts and dwg tests are no longer mounted. Core imports reduced to what asset-and-kind needs. Cargo deps pruned (os, os-command, bmp, gif, jpg, json, png, semio, semio-base, drawing*, image-import/export, svg, tiff).
- `🖼️media-bridge`: removed drawing dialects, bounds/page fitting, `dispatch_drawing_to_svg`, gif87a, `raster_document_json_to_svg`, `raster_document_from_dwg_drawing` (they live in `🏭️format-bridges/🏛️vector-and-gif-bridge`); `ensure_stdio_semio_and_png_registered` became `pub ensure_stdio_image_and_png_registered` (registers only semio-image io, the two image conversions and png, no longer `stdio-semio` with all subsets); `semio_io_key` is now `pub`. Cargo deps pruned (semio-os, gif, semio, semio-base, drawing*, svg).
- `🏗️derived-construction-and-analysis`: dropped `raster_asset`/`artifact_kind` (owned by `🪪️asset-and-kind`), now only mounted by the formats crate. This removes the E0659 ambiguities and the missing-symbol errors in the formats crate.
- svg import leaf: `semio_os::rasterize_svg_to_png_base64` -> `semio_os_host_media_raster::...` (formats has that dep, not `semio_os`).
- formats vector bridge calls `ensure_stdio_image_and_png_registered`.
- raster-io unit tests: bmp/png/parity/svg tests removed (they live in `🏭️format-bridges/🧪️tests`), test imports added.
- Top crate `🦀️.rs`: `declaration(composers: &'static [semio_plugin::io::ComposerEntry])`; hub `🧩️compositions/🖨️raster/🦀️.rs` passes `artifacts::raster_formats::io_registry::entries()`; hub package `🦀️.rs` exports `raster_formats`; hub `Cargo.toml` gets the formats path dependency; sqlite snapshot test calls `declaration(&[])`.

Verification: the first `check` of io + io-formats compiled the formats lib and lib test clean; only raster-io lib test had missing test imports (fixed). A second check got as far as the top crate (fixed by the declaration change). The final check/test runs could not be executed: `repo cargo` refuses with `stale-binary-contract` and the automatic reinstall fails (exit 75, another agent's edit under `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/🟢️green/🟦️.ts` blocks promotion of the live tree), retried for about 60 minutes.
