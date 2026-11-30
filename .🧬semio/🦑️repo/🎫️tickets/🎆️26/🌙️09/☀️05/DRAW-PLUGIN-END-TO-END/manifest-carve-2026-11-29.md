# Manifest carve: a lower crate for `create_drawing_app` (2026-11-29, paper only)

Paths: `[D]` = `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/`, `[E]` = `[D]🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/`. Counts are from reading and grep today; nothing was built or measured.

## 1. What the manifest really references (`[E]🛂️manifest/🦀️.rs`, 55 KB, one file)
- Imports (lines 3-70): `editor-interaction`, `editor-commands`, `editor-tool`, `mutations`, `scene` (`SceneIdentity`), `model`, `job-registry`, `semio_plugin`, `ui-locale`, `2d-compute`, and `semio_s_artifact_draw_drawing_editor::{drawing_io}` (line 70, the editor lib).
- Export, import and viewer are named only as ids, labels, formats and argument options (`exportDocument`, `importSvg`, `importImage`, the `PNG PDF SVG DXF DWG TXT JSON` option list, `export_document::DEFAULT_EXPORT_FORMAT` at line 398 which is a `&str` const from the commands crate). No type from `-io`, `-read`, `-write`, `-viewer` or `-examples` appears. So the manifest itself does not need the export closure.
- The closure comes from its one editor dependency: `drawing_io` lives in the editor lib, and the editor lib (`[E]📦️packages/🦀️rust/Cargo.toml`) depends on `-write` (used at `[E]🦀️.rs:282` by `svg_from_plan`, the `vector:out` port, `SvgWriteJob`), `-io` (identity, image, color), `-examples` (through `editor-commands` `set-active-example`), `-read`/`io-commands`.

## 2. The aggregate today (`[D]🦀️.rs`, `[D]📦️packages/🦀️rust/Cargo.toml`)
Depends on the editor stack plus `-io`, `-read`, `-write`, `-viewer`, `-examples`, `-descriptor`. It mounts the manifest by `#[path]` (`🦀️.rs:142-143` `pub mod editor_manifest;`) and re-exports `RAW_OUTPUT_LIMIT as DRAW_EXPORT_MAXIMUM_BYTES` from `-write` (line 22). `io()` (the 9-entry registry) and `io_descriptors_match_neutral_fixture` live there. External users of `semio_s_artifact_draw_drawing::editor_manifest`: the editor tests (`🧬️prelude`, window-config tests), the viewer unit tests, `🎪️demonstrator/🎪️playground` and `🀄️wfc/◻️2d` editor tests, one pdf viewer test (all by `create_drawing_app`).

## 3. Design
New crate `semio-s-artifact-draw-drawing-editor-manifest` at `[E]🛂️manifest/📦️packages/🦀️rust/` (`[lib] path = "../../🦀️.rs"`, the existing file stays in place). Dependencies: the editor stack only (`editor-interaction`, `editor-commands`, `editor-tool`, `mutations`, `scene`, `model`, `editor` lib for `drawing_io`, framework crates). The aggregate then does `pub use semio_s_artifact_draw_drawing_editor_manifest as editor_manifest;` in place of the `#[path]` mount, so every external `…::editor_manifest::create_drawing_app` path keeps working (no consumer edits, no compat layer: it is the same module, relocated).

Direction: `editor-manifest -> editor -> editor-commands/io-commands`; `aggregate -> editor-manifest`. No cycle: the editor never names the manifest (it is only `drawing_io` flowing the other way). `drawing_editor_jobs`: there is no such crate or symbol in the tree today (grep); the job factories are registered inside the editor lib (`🖥️play-app` `register_tool_job_factories`), so nothing to move.

## 4. The step that actually removes the export closure
Carving the manifest alone does NOT drop `-write`: the editor lib itself depends on it. Three further edits are needed, all inside the editor stack:
1. Move `svg_from_plan` and the `vector:out` port handler (`[E]🦀️.rs` ~250-300) into `io-commands` (or its own `io-ports` crate) so the editor lib stops naming `-write`.
2. Trim the `io-commands` Cargo.toml: I copied the whole editor dependency list; the export job uses only the kernel registry (`io_begin_owned_serialization`), model, plugin and framework crates, not `-write`. Drop `-write`, `-scene*`, `-host*` and similar from it. The SVG import job needs `-read` (light: `-io`, geometry, model, stdio-json/svg).
3. Make the editor lib depend on `io-commands` only through the adapter modules (already the case) and drop its direct `-write` entry.
After 1-3 the fixture closure is: editor stack + manifest + `-examples` + `-read` + `-io` + `-model`; gone: `-write` (pdf, png, svg, dxf/dwg writers, `semio-drawing-export`), `-viewer`, `semio-s-artifact-stdio-pdf` (dev), `png`, `base64_codec` for export laws.

## 5. Test-kit seams that change
- `[E]🧪️tests/🔬️unit/🧬️prelude/🦀️.rs` and `🎚️config/🧪️tests/🔬️window`: `create_drawing_app` path becomes the new crate (or stays through the re-export; no edit needed with the re-export).
- Laws that need the export closure: `canvas-laws` export laws (`export_document_downloads_*`, pdf read-back with stdio-pdf), `node-laws` png law, `io()` registration (`io_register(semio_s_artifact_draw_drawing::io().entries)`). They would go to a heavy companion that keeps the aggregate dependency (about 4 laws plus the export unit laws). The rest of the fixture laws link the lean closure.
- `export_job::testkit` adapter (`[E]🦀️.rs`) and `EXECUTION_CONTRACT` stay in the editor; `command-laws` `export_proof_joins_the_retained_factory_contract` stays with the heavy companion.
- Companion mount files (`🥣️companion`, `🍰️companion-2`) shrink; `verify-draw-native-current26.py` expectations by name must be re-read.

## 6. Registrations (single entries each, re-read first, peers edit these)
drawing workspace `[D]Cargo.toml` members plus `[workspace.dependencies.…-editor-manifest]`; `[D]📦️packages/🦀️rust/📋️native/🔣️.json`; `📋️native/🧪️tests/🔣️.json` `expectedPackages` (re-read current value); `/📋️build-owners.json` (one entry; I once duplicated one); `Cargo.lock` regenerated by cargo; the aggregate's `Cargo.toml` gains the manifest crate and keeps `-io/-write/-viewer` for `io()` and the descriptor. `describe`/`🤖️generated/📇️registry` consume the aggregate (`describe-linked-draw.ts`): unchanged as long as the re-export keeps the module path. TS twins: the manifest has none (declarations are Rust only; `📦️packages/🟦️typescript/📜️script.ts` references test paths of `import-image` and the publication-authority fixture checks `source`/`manifestSource` paths: `[E]🛂️manifest/🦀️.rs` stays where it is, so the fixture is untouched).

## 7. Ordered steps
1. Wait for the freeze to lift and for the peer's manifest edits (command migration) to settle; re-read `[E]🛂️manifest/🦀️.rs`.
2. Slim `io-commands` dependencies (4.2) and move `svg_from_plan` and the `vector:out` port out of the editor lib (4.1); build `editor` and `io-commands` alone.
3. Create the manifest crate (Cargo.toml only; the source file stays) and register it (section 6).
4. Replace the aggregate's `#[path]` mount by the re-export; build the aggregate.
5. Split the heavy laws into a heavy companion; leave the fixture laws on the lean closure; measure the link of both.
6. Re-run `describe` and the publication-authority TS law.

## 8. Risks
- The peer edits the manifest file while it moves to a new crate: only the Cargo manifest is new, the file path is unchanged, so their edits stay valid.
- `drawing_io` is the only manifest-to-editor symbol; if the peer adds another editor-lib symbol, no problem; if they add a `-viewer`/`-write` type to the manifest, the carve breaks (check at step 1).
- Moving `svg_from_plan` changes which crate owns the `vector:out` port; the `drawing_vector_out_port` laws live in the editor tests and must be re-pointed.
- Estimate (unmeasured): removing the writers and `semio-drawing-export` closure is the largest part of the aggregate's weight, so the fixture link should fall noticeably, but I cannot give a megabyte figure without a measurement. What remains heavy: `ui-locale`, `scene-paint`/`scene-mounted`, `host-arena`, the framework value/job stack and the app macros (monomorphisation of 230 KB of laws).
