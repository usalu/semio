# 🏔️ Site, project units, IFC and the view/pin gaps, second pass (2026-12-23)

Private copy `~/.frz/features1223`. **Nothing was compiled; no Rust test ran.** Checked: the `.rs` files changed in the copy since this pass began parse with `rustfmt`; the new oracles pass with `python3 -I`; the touched crates measured stay within limits (`plan-linework` 3978/4000 lines, 30 files).

`A` = BIM `🪆️subsets/✳️any`, `E` = `A/✏️editor`, `I` = `A/🧬️schema/💡️inferences`.

## Built

| item | what |
| --- | --- |
| Scope boxes, revision clouds | `detailing`: scope boxes (outline, name) in every storey drafting of their building; view clouds with arcs; sheet clouds as `SheetLayout.clouds`, inked by `sheets/ink` (so window, SVG, PDF, DXF; DXF layer of the revision table) |
| Grips | `E/🧵️gestures/🎯️select/🤏️grips`: foundation line ends or point, pad corners, terrain points, scope box corners (resize), cloud corners plus a middle grip that moves it |
| IFC | stage `site`: `Semio_ProjectInfo`, `Semio_ProjectUnits`, `IfcActor`, `IfcPostalAddress`; terrain and pad as `IfcGeographicElement` (2x3 proxy) in the site; import of all of these; winder stair types; stage `line-styles`: `IfcPresentationLayerWithStyle` with `IfcCurveStyle` from object styles (export only, as the design says). Roof shapes were already written and read |
| Project units | schedule window and sheet schedule tables; typed line, offset, opening, fillet, rotation, dimension lock and place-at input |
| 3D window | setting `view` (four schema mirrors, chrome select): hidden categories, filters, element overrides and phase of that view apply; pinned elements get an annotation marker |
| Section window | pin marks |
| Template inputs | phase, top, bottom. Fixed: choosing a template in the select applied "none" (the value arrives as `value`) |

Tests (fixture, Rust, oracle): cloud arcs and box corners, box resize, typed units, schedule units, IFC project/terrain/pad and line style, roof presets, scope box drag; new tool-option cases.

## Not done

- 3D applies visibility only: no override colours, pens or halftone (no per-instance colour used).
- Rotate, mirror and copy still refuse clouds and terrain (no placement in the mutation kernel).
- CSV and XLSX schedules stay SI. Tool option fields, on-canvas readouts, camera, section box and boundary/support texts stay metres.
- A cloud drawn in a window without a view is stored on the storey's first plan view and only shows there. Scope boxes in plans hide with the Details category.
- Foreign IFC terrain without the authored record is only reported. IFC footing coverage not checked.
- No Rust test for the foundation gesture (the shared model fixture has no foundation type) or for the IFC winder type.
- No context-menu entries or keys for terrain, pad, scope box, cloud; no CSV import of survey points.

## Open for the merge

- New crate dependencies in `Cargo.toml` (lock not updated): move-storey (georeference, mutation crates 218, 221, 231, 236, 238), coordination (units), IFC export (terrain, graphics).
- New test mounts in the `editor/utilities` and `editor/gestures` test mirrors.
- `gbxml` export crate measured 4088 lines (over 4000); I did not edit it.
