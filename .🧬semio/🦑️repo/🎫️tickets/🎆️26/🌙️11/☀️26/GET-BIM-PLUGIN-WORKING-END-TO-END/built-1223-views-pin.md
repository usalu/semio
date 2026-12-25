# 👁️ View graphics, line styles and pins: editor side (2026-12-23)

Written in `~/.frz/features1223` only. **Not compiled; no Rust test ran.** Checked: the changed `.rs` files parse (`rustfmt`), the graphics oracle passes (8 cases, stdlib only), editor crates stay within size limits (not measured: `plan-linework`, `graphics`).

`A` = BIM `🪆️subsets/✳️any`, `E` = `A/✏️editor`, `I` = `A/🧬️schema/💡️inferences`.

## Built

| Area | Where |
| --- | --- |
| Category hiding (regression fixed) | view properties, 19 visibility rows; `setGraphic` |
| Category, filter, element overrides | view properties: halftone, pen 1 to 9, line style, colour, hatch; add and clear |
| View templates | view properties: create from view, apply or detach, edit name, scale, detail, cut height, delete |
| Element override | context menu and keys: hide in view (Alt+V), halftone (Alt+Shift+V); listed and cleared in view and element properties |
| Filters, line styles, object styles, pens | properties with nothing selected |
| Pins | `togglePin` (Alt+X, context menu), `pinElements`, `unpinElements`, properties section with reason, outliner icon, pin mark in plan, translated refusal `bim.pin.pinned` |
| Drawing | new crate `I/🖌️graphics` (merge order of the design, pens, hatch, dependency); `resolved()` applies templates; `view_admits` honours all hiding; `PlanLinework.pens` (schema mirrors updated) drawn by canvas, SVG, sheet PDF and DXF |
| Commands | `E/🎮️commands/🎨️view-graphics`, `📌️pin-elements`; bridge, manifest, EN and DE labels and notices |
| Tests | `I/🖌️graphics/🧪️tests` (fixtures, Rust, `🐍️.py`), `view-graphics/🧪️tests` (fixtures, Rust); context-menu test updated; a test still using the removed `View.hidden` fixed |

## Deviations

- DXF R12 has no lineweight code 370: polyline widths (40/41), basic colour (62) and linetypes are written.
- Pattern overrides hatch in the view linework; the cut fill becomes the light projection fill. Solid patterns keep the poché.
- A view filter offers the rule fields id, name, type, storey, phase and any property; other fields read empty.
- Canvas dashes use a fixed 0.05 m per paper mm; canvas widths scale relative to the default strokes.
- Object styles of ceilings, components and MEP default to pens 2/4 (design), so their strokes are thinner than before.

## Missing

- 3D window: not bound to a view, so view graphics do not apply there; no pin mark in 3D or section windows.
- IFC export of line styles (design §3.7); template `phase`, `top`, `bottom` have no property inputs (the command accepts them).
- Keyboard and completeness tests were not run; `📋️build-owners.json`, `Cargo.lock` and the oracles production-package row for `semio-s-artifact-bim-model-graphics` are open (member and `📜️script.ts` rows added).
