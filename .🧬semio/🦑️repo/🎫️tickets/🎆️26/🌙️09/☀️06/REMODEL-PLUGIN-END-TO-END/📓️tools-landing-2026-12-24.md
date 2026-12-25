# 🧰️ Track tools: landing of 2026-12-24

## Landed (work/base, live, ~/.rb/rm for framework)
- 17:08 `io::inspection`, previews, views.
- 17:10 batch one: quality presets, setting explanations, capture guidance, mesh editing with panel, Export panel (GLB, OBJ, STL, PLY, 3MF, LAS), display modes, camera frusta, surface bound, empty states.
- 17:43 batch two: alignment, region, face selection and delete, sparse colouring, depth/confidence/match previews, export progress with Cancel, measures follow the selected camera.
- Framework: export percentage, window measures with transient, live camera in the engagement pointer (Rust here, TS by the shell session), `FixtureDownload` re-export.

## Tests that ran
- Lib tests of editor-kit 52, io 20, viewer 11, editor 17, modes 11, cmd-workflow 1: all passed.
- Framework: camera law 1/1, operation-progress 6/6.
- Editor integration: two failures. `shared_picker_switches_…`: `~/.rb/rm` lacks live's document-reopen behaviour. `only_verbs_that_discard_…`: the law was outdated (import replaces the document and its history); law fixed afterwards, not rerun.
- Final result of that run: 142 passed, 3 failed, 4 ignored. The third failure is `reconstructs_the_synthetic_orbit_against_ground_truth`, at the reload step (`plugin.document-load.history-invalid`); it failed the same way in the run before batch two. Likely the same reopen defect as `~/.rb/rm` lacking live's behaviour (unverified).

## Live versus base
`retained-commands`, `artifact-editor`, `io-and-commands`, the editor unit test and `retained-command-limits` in live hold this work plus g1-m21's `importModel`, `importModelFile`, `exportModel` (64 routes). Not compiled: live's framework and importer work is half synchronised. Base has 61 routes and compiles.

## Staged for the second build (`~/.rb/work/tools/new`, uncompiled)
Textured display copy up to 60,000 triangles with 1024 px texture, point and camera layers off once a mesh exists, destructive law. New law in `🚪️io/🧪️tests/🗿️textured-mesh`; layer defaults oracle passed 6 cases under node.

## Open
- The run's preview stays over the finished mesh until Dismiss (framework tool run clears the trace only on Dismiss).
- Dismiss took over 29 s in the delivered build; not profiled.
- wgpu World3d host never uploads `paintTextureBase64`.

## After 21:00
- Model import (GLB, glTF, OBJ, PLY, STL; 40 MiB; `tools5`) in work/base and the 00:19 component; live keeps g1-m21's importer (no "Import model" button in live's empty Model window). Lib tests 36/36, editor integration 146/148 (shared_picker; one outdated window test, expectation fixed in base).
- glTF node transforms: `~/.rb/rm` and live. Live call sites now using `SemioMeshFromGltf::local`, uncompiled: cad `📥️import-objects` (~201), gis `🔀️exchange` (~278), puzzle `🧩️assembly` (~208), generation3d glTF import (~32, rm too: generation3d does not build there, missing dag/label design constants).
- New io law `🚪️io/🧪️tests/🌳️scene-graph` (import path against the OBJ expectation), base and live, not yet compiled.
- Empty Model window strip: renderer (`containerIsRow` lacks the surface line in pg/rm; live has it), passed to the shell session.
- Browser step `tools-run`: the step re-clicked a busy Dismiss button (fixed); Dismiss staying busy over 30 s is a real product delay.

## Live audit, 25 Dec 02:35 (by reading)
Still in live: tools batches, crate split (build owners list the three crates), glTF transforms (11/11), scene-graph law, framework progress. Two hunks were missing and are restored (backups `~/.rb/work/tools/landing-backup/live-audit`): the photo-import `use` lines in the editor crate root (artifact editor calls `prepare_photo` and friends), and `total_units: None` in lowpoly's progress test (file rewritten by someone at 01:16). The model-window unit test in live expects two buttons on purpose.

### What the site (work/base) has that live lacks
| Where | Decision |
|---|---|
| Model window "Import model" button and its test | land (staged in `~/.rb/work/land-base`) |
| `importModelFile` in `import_maximum_bytes` and the wire limit | land (staged) |
| Import hardening (bounds, declared counts, refusals, size notice) | land into live's exchange (staged) |
| Base's import-only `🔀️exchange`, `📂️import-model`, `📥️import-model-file`, routes 63 | replaced by g1-m21's version (superset) |
| Base lists of stdio kinds, export/import package descriptions, png workflow, primitive-merge JPEG decode, `🔬️io` counts | live's version is newer (dwg, dxf, hubs); keep live |
| `⚙️engine/🏭️reconstruction` Cargo.toml: `algebra`, `lie` dependencies | engine track's; check there, not staged |
| Capture/Analyze mode labels, synthetic-orbit reopen tests | live is newer (other workers); keep live |
| `Cargo.lock` files | regenerate with the next build |

## land-base applied to live, 25 Dec (uncompiled; backups `~/.rb/work/land-base/live-backup`)
All under `✳️any`: `🚪️io/🔀️exchange/🦀️.rs`, `🚪️io/🧪️tests/🔀️exchange/🦀️.rs`, `✏️editor/🗣️terminology/🦀️.rs`, `✏️editor/🎛️artifact-editor/🦀️.rs`, Model window `🦀️.rs` and its `🧪️tests/🔬️unit/🦀️.rs`, `✏️editor/🎮️commands/📥️import-model-file/🦀️.rs`. g1-m21's importer stays the only reader. Also `⚙️engine/🏭️reconstruction` Cargo.toml: `algebra`, `lie` (live's sources use them) and `serde_json` for its tests. Compile proof pending: `🐍️live-check.sh` (not started).
