# process3d cells (paused by the coordinator, 2026-12-23)

**Nothing is done yet: no build or test has run.** The code is written and mounted, never compiled. The `io-mesh` check was started once and stopped before it printed a result.

`A` = `✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d`, `IO` = `A/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io`, `I` = `IO/📥️import/🧩️deserializers/🗿️artifacts`, `E` = `IO/📤️export/🧵️serializers/🗿️artifacts`.

Tests: `IO/🧪️tests/🔬️exchange/🦀️.rs`, fixture `IO/🧫️fixtures/🔣️.json`.

Test command (not run): `repo capacity run --memory=1500 -- repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-process-process3d-io --lib`

| Cell | State | Leaf | Oracle |
|---|---|---|---|
| step I | written, untested | `I/📐️step/🔖️ap214/✳️any` | none for import (round trip of own export) |
| step E | written, untested | `E/📐️step/🔖️ap214/✳️any` | `ruststep` |
| gltf, glb I | written, untested | `I/🎬️gltf/🔖️2.0/✳️any` | none for import (round trip) |
| gltf, glb E | written, untested | `E/🎬️gltf/🔖️2.0/✳️any` | `gltf` |
| obj I | written, untested | `I/🧊️obj/🔖️3.0/✳️any` | none for import (`tobj` has no writer) |
| obj E | written, untested | `E/🧊️obj/🔖️3.0/✳️any` | `tobj` |
| stl I / E | written, untested | `…/🔺️stl/🔖️ascii/✳️any` | `stl_io` writes / reads |
| ply I / E | written, untested | `…/🧱️ply/🔖️1.0/✳️any` | `ply-rs` reads export |
| dxf I / E | written, untested | `…/🖋️dxf/🔖️r12/✳️any` | `dxf` writes / reads |
| dwg I / E | written, untested; will stay gap | `…/🖊️dwg/🔖️ac1024/✳️any` | gap: the repo has no third-party DWG reader, only our own round trip |
| png E | written, untested | `E/📷️png/🔖️1.2/✳️any` | `png` |
| json I / E | written, untested | `…/🔣️json/🔖️rfc8259/✳️any` (existing leaves) | `json` reads export |
| txt I / E | not a target cell; existing leaves, now in the matrix row | `…/🔤️txt/🔖️utf-8/✳️any` | n/a (native DSL) |

## Done (edits)
- Exchange module `IO/🔀️exchange/🦀️.rs`: format tables, losses, mesh bridge (weld, solid or display-only stock), dispatch to the leaves. The old codec enums and `MediaImportExport` region are gone from the io root.
- `export_process3d_model` now takes the snapshot; `import_process3d_model` returns `{ snapshot, losses }`. Production and test callers updated.
- `PROCESS3D_IMPORT_STDIO_KINDS` / `PROCESS3D_EXPORT_STDIO_KINDS` in the schema snapshot crate; both `ArtifactKindSpec`s, io and editor choices read them.
- Composer read dialects and export entries, identity claims in `A/🦀️.rs`, editor export choices (en/de), loss notices (en/de) in the editor kit, `Effect::Notify` per loss in the media commands.
- Workspace dependencies in `A/Cargo.toml`; runtime and oracle dev-dependencies in the io package manifest.
- `txt` added to the process3d row of `✏️s/🔌️plugins/🧪️tests/🔀️io-mesh/🧫️fixtures/🔣️.json`.

Scripts (one-shot, already applied, do not rerun): `packages/procedural/process3d-wire.py`, `process3d-leaves.py`, `process3d-callers.py`. `process3d-leaves.py` predates two small fixes in the exchange module (warning diagnostics, material key).

## Remaining
1. Compile and run the io tests; fix errors. Unverified assumptions: third-party crate APIs in the tests, `ruststep` parsing our STEP, the framework `GlbImporter` reading the stdio `encode_glb` output, mesh tessellation welding into a closed solid on reimport, `stepFaces: 8` in the fixture.
2. Run the model, artifact root, editor and commands crates' tests (existing expectations may need updates, e.g. notice effects).
3. `repo test-file -- ✏️s/🔌️plugins/🧪️tests/🔀️io-mesh/🟦️.ts` (process3d row) and the process typescript package-command test.
4. Set the cell states from the results; delete `packages/procedural/🗑️generated/` if anything was put there.
