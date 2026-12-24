# 📐️ cad cells

Artifact `s.cad.cad`. One table drives everything: `CAD_FORMATS` (Rust, `🧬️schema/📸️snapshot`), held row for row to `🚪️io/🧾️formats/🔣️.json` (imported by the TypeScript facet).
State: `code` = implemented, **not yet compiled or run**; `done` = the named test passed.

| Cell | State | How | Evidence |
|---|---|---|---|
| step I/E | code | stdio STEP + semio/brep, exact | round trip, `ruststep` |
| gltf I/E, glb I/E | code | stdio semio/mesh + gltf codec; Z-up ↔ Y-up | round trip, `gltf` crate |
| obj I/E | code | kernel import / stdio mesh export | round trip, `tobj` |
| stl I/E | code | kernel import / stdio STL | round trip, `stl_io` |
| ply I/E | code | stdio semio/mesh | round trip, `ply-rs` |
| dxf I/E | code | stdio semio/mesh ↔ 3DFACE (mesh codec owned by the lowpoly/GIS package) | round trip, `dxf` crate |
| dwg I/E | code, **no third-party oracle** | stdio DWG | round trip only; no third-party DWG reader is available in the repo |
| json I/E | code | export `spatial.modelspace` of the current pane; import via the picker's archive route; document record leaf writes real JSON | `serde_json` |
| png E | code | stdio mesh view, 512 px | `png` crate |
| png I | n/a | a picture carries no geometry | |

TypeScript: `repo test_file 🚪️io/🧪️tests/🔬️formats/🟦️.ts` → 8 pass, 0 fail (2026-12-23, current).
Static mesh check: `mesh-matrix.py` → `📐️cad: complete` (all 17 cells declared with a mounted leaf). It proves no behaviour.

## Layout
- One leaf per format and direction under `🚪️io/📥️import|📤️export/…/🗿️artifacts/`; the io root only tessellates, turns axes and dispatches.
- Kinds: `CAD_IMPORT_STDIO_KINDS` / `CAD_EXPORT_STDIO_KINDS`, pinned to `CAD_FORMATS` by the io unit test.

## Open state (2026-12-24)
- No cad Rust has compiled or run; every row stays `code`. Only the TypeScript format test has passed.
- Fleet runs ended before reaching cad code: not a fleet operation (`cargo test`), a compile error in `stdio-dxf-diff` (reported fixed by stdio-geometry, not verified), no free worker, content store full, no scheduler registration. `fleet-turns.py` now answers PAUSED ("the shared stdio code is tested first").
- Next: once unpaused, `fleet-when-fresh.sh … test-file <io>/🧪️tests/🔬️unit/🦀️.rs` (runs the cad-io library tests), then the editor and editor-commands crates; the hub lock was held for the Shooting build.
- Then: add the `acadrust` 0.5 DWG third-party check (dev-dependency of cad-io, then "manifests ready").

## Decisions
- Tessellation tolerance 0.1 model units, named in every triangulated format's English and German label and in a notice after export.
- Curves cannot be held by mesh formats: they are counted and announced, STEP keeps them.
- Units are written unchanged (glTF nominally metres).
- Mesh imports arrive as faceted solids; a mesh the kernel cannot use is the typed `cad.import.unreadable` refusal.
