# 🦀️ BIM schema 1223: Rust part (2026-12-23)

Written in `~/.frz/features1223` only. **Not compiled, no test run.** Checked: every changed `.rs` parses (`rustfmt`); the SQLite Rust mapping has the same tables and column counts as `🗄️.sql`; no table missing or extra. Sizes of the snapshot, diff and ramp-runs crates are within limits (others not measured).

`S` = `…/✳️any/🧬️schema`.

## New crates (workspace members and `📜️script.ts` list added; `Cargo.lock` not updated)

| Package suffix (`semio-s-artifact-bim-model-…`) | Folder | Module |
| --- | --- | --- |
| `drawing-values`, `site-values` | `S/📸️snapshot/🖊️drawing-values`, `🏔️site-values` | `…::snapshot::values` |
| `drawing-records`, `site-records` | `S/📸️snapshot/🧱️entities/🖊️drawing`, `🏔️site` | re-exported by `snapshot::entities` |
| `drawing-patches`, `site-patches` | `S/🔺️diff/🩹️patches/🖊️drawing`, `🏔️site` | `…::diff::patches::{drawing,site}` |
| `drawing-rules`, `site-rules` | `S/🧬️mutations/🧰️drawing-rules`, `🧰️site-rules` | `…::mutations::{drawing_rules,site_rules}` |

`hatch` also became a member. Value types: see `values-ready-1223.md`.

## Done
- Changed records, enums, 18 snapshot maps, `collections!` rows, patch fields (`View.hidden` removed).
- `view_problem` for drafting, template, view range, section box, scope box, callout; `category_hidden(base, view, category)`; `view_admits` / `lets_through` now take the view id; viewport `detail_number` rule.
- `keynote_of` / `type_id` (`S/📸️snapshot/🔑️keynotes`); keynote tags print the code.
- Exhaustive matches for every enum change; `Placement::{Foundation,BuildingPad,ScopeBox}` with modify map, copies, `storey_of`, `restorey`, `phase_of`, `rephase`, `rename`, `exists`, `holds_data`, `taken`, `groupable`, class and category lookups.
- Cascade (design §5) for the new records and keyed rows; `data_diff` also drops keynote assignments; pinned elements refuse in `cascade::closure` and `elements::changes_by`; `pin_guard` module in the diff crate.
- Dimension kind anchor rules in `annotating`; footprint/edge count rule for `PerEdge` in create-roof, set-roof-shape, set-roof-footprint.
- SQLite project/restore/census for all of it (`Cells` widened 64 → 128).
- Assets: three `.dsl.semio` files got the new fields and maps; `hidden` removed from JSON/DSL views; two inference snapshots got `category_overrides`; view and view-linework unit tests adjusted.

## For the mutation writer
- Diff helpers: `ModelDiff::{pins,line_styles,object_styles,view_templates,view_filters,element_overrides,category_overrides,filter_overrides,details,spots,scope_boxes,revision_clouds,keynotes,keynote_assignments,foundation_types,foundations,terrains,building_pads}(id, Entry)`; patch types `<Record>Patch` (assignments use `ElementMembershipPatch`).
- Keys: `CategoryOverride::key_of(owner, category)`, `FilterOverride::key_of`, `ElementOverride::key_of`; `object_styles` key = `ViewCategory::name()`; `ObjectStyle::standard(category)`.
- Override patches carry the six graphic fields (and `order`) flat. Removing a row that has no graphic field left is the leaf's job. Spot patch has no `on`/`kind`, detail patch no `on`.
- Validators: `drawing_rules::{material_hatch,spot,detail,view_template,view_filter,graphic,category_override,filter_override,element_override,line_style,object_style,scope_box,cloud,keynote}_fault`, `line_style_user`, `has_child_keynotes`, `style_spot` (for delete-annotation-style); `site_rules::{foundation_type,foundation,terrain,building_pad}_fault`, `material_user` (for delete-material), `foundation_type_used`; `Project::problem`, `Georeference::problem`.
- Pins: call `pin_guard::pin_fault(base, &diff)` (or `guarded`) last in every pinned-field diff of design §3.1 and in mirror-elements; `placed` leaves and all cascade deletes already refuse. The refusal is English only and has no `bim.pin.pinned` fault code yet.
- **Restore side**: `Removal` has new sets (`terrains, building_pads, scope_boxes, details, spots, revision_clouds, foundations, pins, element_overrides, category_overrides, filter_overrides, keynote_assignments`). `cascade-restore` must emit rows for all of them, and `data_inverse` must restore keynote assignments, or inverses lose data. `delete-view-template` / `delete-view-filter` / `delete-keynote` own their row removals; `delete-sheet` must also use the sheet clouds.
- Existing leaves: `set-view`, `set-site`, `set-material`, `set-viewport`, `set-project-info` only got compile fixes (`hidden` removed, `..Default::default()`). Their new payload fields, `set-stair.winders`, `create-dimension` kind handling and `split-wall` (copy wall foundation, element overrides, keynote assignment) and `set-element-storey` are open; `create-material`/`set-material` must call `material_hatch_fault`.
- Fixtures of `set-view/hides-categories` and `create-view` (`configured-plan`, `unordered-hidden`) lost `hidden` and need replacing by the override leaf.

## Deviations
- New fields of existing records are omitted from JSON when default (`skip_serializing_if`), so old fixtures stay valid; mirrors should treat them as optional. In the DSL text they are required.
- Patches carry every settable field, also `on` of a cloud and `building` of a scope box.
- The editor's "hidden categories" property row is gone until `set-view-category-override` exists: **categories cannot be hidden from the editor now**.

## Not implemented (inference and editor batches)
- Angular, radial and diameter dimensions validate but are still laid out as linear.
- Template settings, view range, scope box crop, section box, object/line styles, hatches and graphic overrides are stored but no drawing reads them.
- The four new roof shapes render flat with the invalid-pitch finding until `roof-forms` is wired into `element-solids/🏠️roofs`.
- Foundation and keynote schedules have no measured rows; foundations, terrains and pads have no solids or plan linework.
- Drafting views draw nothing, no window opens them and `createView` has no drafting kind.
- No new tests (language-agnostic or third-party) were written for this part.
