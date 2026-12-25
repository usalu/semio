# 🪵️ BIM detailing, second pass (2026-12-23)

Written in `~/.frz/features1223` only. **Nothing was compiled and no Rust test ran.** Checked: the new and changed `.rs` files parse (`rustfmt --check`); the `material-hatches` and top-view Python oracles pass (standard library only, no third-party library); closure sizes of the touched crates.

`A` = BIM `🪆️subsets/✳️any`, `I` = `A/🧬️schema/💡️inferences`, `E` = `A/✏️editor`.

## Built

| Area | What | Where |
| --- | --- | --- |
| Hatches | New crate `material-hatches`: cut pattern (authored, else by material category), authored surface pattern; plan walls hatched per layer band, columns and foundations by type material, slab surfaces in plan; sections cut per layer, surface hatch in sections and elevations with hidden-line removal. View overrides win; coarse views none. Laid over storey plans, views and rescaled viewport variants (sheets, SVG, PDF follow) | `I/🪵️material-hatches`, `I/🕸️model-graph/🧮️compute` |
| Keynotes | Keynote entity rows (create, code, text, parent, delete); keynote input in properties for elements and materials (`setField` `keynote`) | `E/🧩️entities/🖊️drafting`, `set-field`, properties panel |
| Spots and details | Entity rows: outliner, selection by id, delete, rename (spots), property rows per shape | same module |
| Detail components | Tool `detail-component` (alt+m, ribbon, prompt, EN/DE); drawn as top view of the evaluated family | `drafted`, `I/🖊️detailing` |
| Drafting views | `createView` kind `drafting`; plan window lists, opens and annotates them | `create-view`, plan window, gestures |
| Callout | With another view selected: reference callout. Otherwise: detail view of the annotated view (or the storey's first plan), cropped by the two clicks, with bubble, 1:20 | `drafted` |
| Callout fields | `callout` row on detail views, `detail_number` row on viewports | entity views and sheets |
| IFC | `IfcAnnotation` for radial/angular/diameter dimensions, spots, details, reference callouts (export and import); keynotes as `IfcClassification` `Keynotes` both ways; material hatch ids in the material `Semio_Authoring` set | IFC export/import |

Wiring: workspace member and `📜️script.ts` row for `material-hatches`; new dependencies in the `inferences`, `detailing` (`ramp-runs`), `entities` and `commands-core` manifests. `Cargo.lock` not updated.

## Deviations and gaps

- Hatches: no `IfcFillAreaStyle` / `IfcMaterialDefinitionRepresentation` for patterns (design §3.2); only the pset round trip. Line styles of `IfcPresentationLayerWithStyle` were not part of this task.
- Keynotes assigned to materials are noted as skipped on IFC export (IFC cannot classify a material this way).
- Behaviour change: the reference callout no longer picks the first drafting view by itself; select the view first.
- Plan windows list drafting views last. An empty drafting view has no extent, so framing is untested.
- IFC: callout bubbles of detail views (`CalloutMark`) are exported only with a detail view that carries annotations (existing view round trip).
- Detail names in the outliner (`Line 1`, `Region 2`) and spot kinds are not localised, like tag names. Detail parameters, region holes, arc segments and `colour` still have no editor.
- DXF was not checked.
- Refused tools still report `bim.tool.rejected`.

## Tests

- New: `material-hatches` fixtures (band and cover clipping, 8 cases, oracle and unit test), top view of prisms (3 cases, oracle and unit test).
- Missing: tests for the entity rows, keynote assignment, drafting view creation, callout and component tools, and the new IFC mappings.

## Watch at first build

- Default category hatches now appear on most cut walls: drawing snapshots, IFC fixtures and tests that expect `Cut` style or exact linework of views may need regeneration.
- `plan-linework` closure: 30/32 files, 3954/4000 lines, 222,115 B.
- Plan and view graph dependencies are now wrapped with the hatch dependency.
