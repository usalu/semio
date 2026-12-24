# generation3d cells

State 2026-12-23 22:10. Scope: `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d` (its `Cargo.toml` is the workspace).

`mesh-matrix.py`: **complete** (every target declared and mounted). **Nothing has been compiled or tested yet**, so no cell is "done".
Kinds constants: `GENERATION3D_IMPORT_STDIO_KINDS` / `GENERATION3D_EXPORT_STDIO_KINDS` in `…/✳️any/🧬️schema/🦀️.rs`.

## Resume here

1. Wait for the central lock refresh (manifests changed: dxf, step, brep solid-exchange, png, oracle dev-deps).
2. Run, one at a time (prefix: `repo capacity run --memory=1500 -- repo cargo --store=shared --configuration=prototype -- test`, in the workspace):
   - `-p semio-s-artifact-procedural-generation3d --test io-round-trip` (round trips, surface roster, oracles)
   - `-p semio-s-artifact-procedural-3d-import-document --lib` (localized DXF import notice)
   - `-p semio-s-artifact-procedural-3d-editor --lib`, `-p semio-s-artifact-procedural-3d-add-widget --lib` (changed fixtures/enums; confirm crate names)
3. TS twin `✏️s/🧪️tests/🏘️plugin-composition/🌀️procedural-formats/🟦️.ts` via `repo test-file` (diagnostics fixture, `🎨️surface`).
4. Fix, then turn each row below into done/gap with the result.

## Cells

Leaf paths are relative to `…/✳️any/🚪️io/`. `E` = `📤️export/🧵️serializers/🗿️artifacts`, `I` = `📥️import/🧩️deserializers/🗿️artifacts`.
Tests live in `E/<format>/<version>/✳️any/🧪️tests/🔁️round-trip/🦀️.rs` (import and export together), all in target `io-round-trip`.

| Cell | State | Leaf | Oracle |
|---|---|---|---|
| import/export stl | implemented, untested | `I`,`E` `🔺️stl/🔖️ascii` | parry3d volume and bounds |
| import/export obj | implemented, untested | `🗿️obj/🔖️3.0` | parry3d |
| import/export ply | implemented, untested | `🧱️ply/🔖️1.0` | parry3d |
| import/export gltf (+glb) | implemented, untested | `🧊️gltf/🔖️2.0` | `gltf` crate (glb), parry3d |
| import/export dwg | implemented, untested | `🖊️dwg/🔖️ac1024` (was ac1018) | parry3d; no independent DWG reader |
| import/export dxf | implemented, untested | `🖋️dxf/🔖️r12` | `dxf` crate, parry3d |
| import/export step | implemented, untested | `📐️step/🔖️ap214` | `ruststep`, parry3d |
| import/export json | implemented, untested | `🔣️json/🔖️rfc8259` | `serde_json` |
| import/export txt | implemented (existed) | `🔤️txt/🔖️utf-8` | own format, none |
| export las | implemented (existed) | `E/☁️las/🔖️1.0` | `las` crate |
| export png | implemented, untested | `E/📷️png/🔖️1.2` | `png` crate |

## Behaviour and decisions

- Import formats: stl, obj, ply, gltf, glb, dwg, dxf, step, json, txt. Export adds las and png.
- STEP export: every connected closed surface is one faceted solid in metres; an open surface is refused by name and shown as diagnostic `open-surface`. Lost: attributes, part names, curved surfaces (`facets`).
- STEP import: solids are tessellated (1 mm) and scaled by the declared metric unit; a file without one is refused. Notice `tessellated`.
- DXF: one layer per part. Import skips non-surface entities and says which (editor `Effect::Notify`, en/de); a drawing with no surface is refused.
- Mesh formats have no composer entries (they need the flow evaluator); document routes only (json, txt).
- DWG leaf and dialect renamed to AC1024, the version the writer really emits.

## Not run

No build, no Rust test, no TS test. The io-mesh check is the coordinator's.
