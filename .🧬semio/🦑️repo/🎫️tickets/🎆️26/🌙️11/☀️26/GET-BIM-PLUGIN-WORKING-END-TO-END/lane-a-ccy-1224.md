# 🧮️ Lane A (schema) in `~/.frz/ccy` (2026-12-24)

**Written, not compiled.** No cargo, no Rust test, no TypeScript check was run. `rustfmt` parsed the Rust files without errors.

Paths: `A` = `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any`, `S` = `A/🧬️schema`, `I` = `S/💡️inferences`, `W` = `A/✏️editor/🎭️modes/✏️edit/🪟️windows/🧮️schedule`.

## Entry: row 3 (matrix 22), calculated schedule columns

### What was built

- **Schema.** `ScheduleKey::Calculated { name, formula }` in `S/📸️snapshot/🔍️properties-values` with JSON, TS, GraphQL and proto twins. The column holds the canonical formula; sort, filter and group name the column and keep `formula` empty (`ScheduleKey::reference`, `ScheduleKey::names`).
- **SQLite.** Kind `Calculated` and a `formula` column in the five tables that store a schedule key (`A/🚪️io/🪶️sqlite/📸️snapshot`: SQL, TS SQL string, scalar codec, cell plan and widths, TS codec).
- **Validity** (`S/📸️snapshot/📋️schedule-kit`): the name is an identifier that is no keyword and no field, unique; the formula parses and is canonical; a reference names a column of the schedule. View filters refuse calculated keys (`S/🧬️mutations/🧰️drawing-rules`).
- **Key text.** `name=formula` in the column list, split outside parentheses and quotes; sort, filter and group accept the name.
- **Inference.** `I/🧾️calculated-columns` is now a leaf row evaluator (no model dependencies). `I/📋️schedules/🧮️table` evaluates it per line before filtering. Fields and properties that only a formula names are read as hidden inputs (`formula_inputs` in `🗂️rows`). `ScheduleCell::Error { code }`, `ScheduleTable.units`, `ScheduleTable::in_units`. The old post-processing entry points (`calculate`, `calculated_schedule`, `CalculatedTable`) are gone.
- **Output.** A failed cell prints `#code` in CSV, XLSX, sheets and PDF, a failed total `#total-of-errors`. Project units apply to calculated lengths, areas and volumes.
- **Editor.** In the schedule window's definition editor: one formula input per calculated column, one input `name = formula` that adds a column, and the calculated columns in the column, sort, filter and group rows (keyboard reachable table inputs; command `editSchedule`, ops `calculate` and `formula`). Removing a column removes its sort, filter and group entries. The properties panel field "columns" takes the same text. The window says why a cell failed in English and German.
- **Faults.** `bim.schedule.formula-invalid`, `bim.schedule.column-name-invalid` (notices, labels, fixture list).

### Laws

- `I/🧾️calculated-columns/🧪️tests`: three row cases; the Python oracle passed 3/3 (`/Users/ueli/Documents/semio/.venv/bin/python3 -I`).
- `I/📋️schedules/🧪️tests/🧫️calculated` with a test at the end of `🧮️table/🦀️.rs`: filter, sort, group, collapse, totals, errors, units, text round trip. Its standard-library Python oracle passed 3/3.
- The totals, nested-group and collapsed cases of the old `calculated` fixture were dropped with the code they tested; nested groups with calculated totals are not covered by a new case.

### Partial

- No test of the editor rows, of `editSchedule` ops `calculate` and `formula`, of the SQLite round trip with a calculated key, or of the refusals in `schedule_problem`.
- The column heading in the CSV, XLSX and sheet output is the name without a unit, as for fields.
- No IFC mapping: schedules are not exported to IFC.

## New crates and dependencies

No new crate, no new root member.

| Crate | Change (already in its `Cargo.toml`) |
| --- | --- |
| `semio-s-artifact-bim-model-quantities` | adds `semio-s-artifact-bim-model-calculated-columns` |
| `semio-s-artifact-bim-model-calculated-columns` | drops `…-quantities`, `…-schema`, `…-snapshot` |

`Cargo.lock` (and any bridge lock) needs these edges; not edited.

## Changes needed in other lanes

None.

## Not started

Rows 2 and 11.

## Second reading (row 3)

**Written, not compiled.** Only the Python oracle of the table fixture ran (6/6).

- Fixed: a formula naming `material` in a schedule without a material column or material category got material ids, because `AuthoredView::of` ignored `formula_inputs` when deciding to load material names (`🗂️rows/🦀️.rs`); test added in `🧪️tests/🗂️rows`.
- Restored coverage in `🧪️tests/🧫️calculated` (oracle extended): nested groups with calculated subtotals, collapsed rows that share or differ in a calculated value, an empty result. Lost with the old fixture besides these: a total over a calculated text column, which used to fail with `operand-kind` and is now empty, as for a text field (not re-added).
- Read and found consistent: schema mirrors, SQLite columns and checks, crate edges (no cycle), graph parents and dependency of the schedule node, EN+DE, editor reachability.

## Third pass (row 3): totals say what they cannot sum

**Written, not compiled.** Ran: the Python table oracle (16/16). `rustfmt` found no syntax error in touched files; its two errors are a missing test file under `🖌️render/☀️sun` (not this lane).

- **Refused choice.** `schedule_kit::{text_columns, chosen_text_totals, summable}`. `create-schedule` and `set-schedule` refuse a newly chosen total on a column whose formula yields text (EN and DE in one message). Editor button disabled with the reason; `editSchedule` and `setField` raise the localized fault `bim.schedule.total-of-text`.
- **Undo.** A total a column kept when its formula turned to text cannot be chosen again directly, so the inverses of `set-schedule` and of the cascade delete restore it in two rows (stand-in formula `0`, then the column's own). `Removal::rows` counts the extra row.
- **Total cell.** `ScheduleCell::Error { "total-of-text" }` or `ScheduleCell::Partial { value, summed, left_out }`, in grand totals and subtotals; `total-of-errors` is gone. Window: reader's language. CSV, stream, XLSX, sheets: both languages.
- **Diagnostics.** `schedule.total-of-text` and `schedule.total-leaves-rows-out` (node `Diagnostics(Schedule(id))`, parent the schedule table, dependency the schedule's columns).
- **Laws.** `🧫️calculated` fixture and oracle: text total with subtotals (the lost case), partial and none-summed subtotals, findings per case, `choices` for refusals. Rust: fixture test for findings and choices, undo round trip (mutations tests), incremental equals cold (schedule graph tests), CSV, stream and sheet text.
- **Cost to check.** `NodeKind::Diagnostics` now requires `Schedule`, so a diagnostics run also plans the quantity nodes the schedules read.
- **Limits.** Text from a property value is only known once evaluated: it is not refused, but the total and Diagnostics say so. No law for the XLSX cell, the disabled button or the two commands' fault.
- **Shared tree.** The CSV, CSV stream and XLSX writers were changed by someone else during this pass (they call `ScheduleTable::printed`); kept as found.
- No new crate or dependency.

## Second reading of the third pass

Read only; nothing compiled or run.

- **Variants.** Every `ScheduleCell` site handles `Partial` and `Error`: ordering, formula input, text io, CSV, CSV stream, XLSX, sheets, window. No match on it outside the subset.
- **Incremental.** The findings node depends on the schedule node and the columns, and dirtiness is `true` for it, so it follows the table as a cold run does.
- **Cost, session (every edit): no duplicate work, not changed.** Diagnostics pulls the same `ModelNode::Schedule(id)` node the schedule window and exports use, held in the engine cache. `Demand::checks()` pulls only schedules with a summed calculated column (as ancestors), and already wanted the quantity nodes. A held table is recomputed only when its parents or dependency move; the dependency itself is read on each edit, as for most nodes.
- **Cost, one-shot.** `compute_diagnostics` (`kinds::DIAGNOSTICS`, diagnostics export) has no cache and now plans every schedule table, also unsummed ones. Extra work once per export, left as is.
- **Fixed.** `ScheduleTotalText` and `ScheduleTotalRows` were missing from the GraphQL and proto mirrors of `DiagnosticCode`. Both mirrors still lack older codes (not this lane).
- **Note.** The window words a failed cell; CSV, XLSX and sheets print `#code`. Totals carry the same words everywhere.

# 🧮️ Lane A, second round (2026-12-24)

**Written, not compiled.** No cargo, no Rust test, no TypeScript check. Ran: the profiled-wall Python oracle (4/4, standard library; shapely is not installed). `rustfmt` showed no syntax error in the five larger Rust files touched.

## Row 2: wall profile edit

### Built
- **Schema.** `WallProfile { outline, cutouts }` (`S/📸️snapshot/💠️values`: chains, validity, text form, reversed, slice) and `Wall.profile`, with patch, JSON, TS, GraphQL, proto and SQLite (tables `bim_wall_outline`, `bim_wall_cutout`, `bim_wall_cutout_point`, Rust and TS codecs, cell plan, counts fixture).
- **Mutation** `set-wall-profile` (new crate `S/🧬️mutations/⛪️set-wall-profile`, binary tag 8004, proto 8005). Refused with attached top or base; `set-wall-top` and `set-wall-base-slab` refuse on a profiled wall. Flip and mirror reverse the profile, split slices it.
- **Inference.** `I/🧱️wall-layout/✏️outline`: chains become `base_profile`/`top_profile`, cut-outs `WallLayout.cutouts`. Steps keep both points (solid builder, `elevation_after`). Cut-outs are removed from solid and quantities like openings; openings check the profile top and the bounds of each cut-out.
- **IFC.** Export: faceted body, `Semio_WallProfile` (text) and `Semio_WallAttach`. Import restores the profile.
- **Editor.** Tool `wall-profile` in section and elevation windows (`E/🧵️gestures/✏️wall-profile`, new crate): live preview, typed points, Back, a loop inside the outline is a cut-out. Menu (transform), key mod+alt+p, wall property "profile" as text. EN and DE labels, prompts, faults.

### Laws
- `I/🧊️element-solids/🧱️walls/🧪️tests/✏️profiled` (fixture, `🐍️.py`, Rust test mounted in the plan-linework test mirror): gable, steps, cut-out, notch over the top.
- Mutation fixture `⛪️set-wall-profile/✅️sketches-a-gable`, rows in `mutate-model-1-any` and the oracle catalogue.

### Partial
- Straight walls only in the tool (curved walls take the text field); a profile is redrawn, its corners are not dragged.
- Plan linework ignores a profile that dips below the cut height; wall sweeps, finishes and energy areas ignore cut-outs.
- An opening near a concave cut-out is refused by its bounding box. Trim, extend, fillet and `set-wall-axis` keep distances from the axis start.
- No test of: the tool, the refusals, split/flip/mirror with a profile, the SQLite and IFC round trips. No rejected-case mutation fixtures.
- Hand-written `✏️profiled` fixture only covers free straight walls.

### New crates and dependencies (for the coordinator)
| Crate | Need |
| --- | --- |
| `semio-s-artifact-bim-model-set-wall-profile` (new, `S/🧬️mutations/⛪️set-wall-profile/📦️packages/🦀️rust`) | root member, `Cargo.lock`, `📋️build-owners.json` |
| `semio-s-artifact-bim-model-gestures-wall-profile` (new, `E/🧵️gestures/✏️wall-profile/📦️packages/🦀️rust`) | same |
| `…-flip-wall` and `…-split-wall` mutation crates | add `…-formula` (in their `Cargo.toml`) |
| `…-gestures`, `…-entities`, `🧬️schema/🧪️tests/🔬️unit` | add the new crates (in their `Cargo.toml`) |

## Row 11: colour-fill legends, symbol legends, area plans
Not started; nothing of it is in the tree.

## Row 2: second reading (wall profile)

Read only, not compiled (`rustfmt` parses the touched files).

- **Plan** (`I/🗺️plan-linework/🧱️walls`): the poché and layer lines now open where the cut plane misses the profile (top below, base above, cut-out crossed) and the outline is drawn in projection there. Opening heights are measured from the base at the opening, as in `opening-frames`.
- **Sweeps** (`I/🧊️element-solids/🧷️wall-sweeps`): interrupted by cut-outs and where a profiled wall ends below the sweep; a base step splits the run instead of slanting across it. New law `a_baseboard_follows_a_step_of_the_wall_profile_and_stops_at_a_cut_out`.
- **wall-depth diagnostics**: the lowest height reads both sides of a step.
- **Tool**: an attached top is refused in the tool (localised), not only by the mutation.
- Checked, no change: no dependency cycle or undeclared BIM crate in the profile crates; no `Wall`/`WallPatch` literal without `profile`; layout carries `profile` effects to solid, quantities, frames, clashes and views, so no new graph dependency.
- **Still open:** no tests for the tool, the refusals, split/flip/mirror, SQLite and IFC round trips, or the plan gaps; energy areas, finishes and analytical members ignore cut-outs; no rejected-case mutation fixtures; mutation refusal texts are English only, as for other mutations.

## Row 2: coordinator follow-up (not compiled)

- **Areas.** One function, `element_solids::walls::missing_along` (the face and cut-outs the quantities cut), now feeds energy wall areas and room finishes; analytical wall members take `side_area - removed()` and follow the outline, cut-outs as `holes`. Declared: finishes dependency (axis, profile) and wall-layout parents of the space quantity; energy dependency (axis, profile). Law `a_cut_out_of_a_wall_profile_leaves_the_energy_finish_and_analytical_areas` (0.6 m2). Energy surface `polygon` stays the rectangle.
- **Refusals.** Mutation refusals are English only throughout the plugin; the editor now refuses first with EN+DE notices (`bim.wall.profile-attached`, `bim.tool.wall-profile-invalid`) in setField, attachWalls, attachWallBases and the profile tool.
- **Laws added:** flip, split, mirror with a profile; SQLite round trip of outline and cut-out.
- **Still open:** tool, IFC round trip and editor refusals untested; plan gaps have no law. The SQLite counts fixture (tableCount 140, ddlSha256) and the `138` table asserts were already out of step in ccx and are not repaired here.

# 🗺️ Lane A, third round: row 11, colour-fill legends, symbol legends, area plans

**Written, not compiled.** Replaces "Row 11: not started" above. No cargo, no TypeScript check. Ran: the legend Python oracle (8/8, standard library), `rustfmt` on the touched Rust files (no parse error), JSON parse of the touched schemas.

## Built
- **Schema.** `View.colour_fill` (`Usage|Name|Zone|Scheme`), `View.area_scheme`, `View.symbol_legend`, in `set-view`, the view patch, JSON/TS/GraphQL/proto and SQLite (3 columns, width 95 to 98). `view_problem` refuses a fill outside a plan, a scheme without `Scheme` and the reverse, a missing scheme. `delete-area-scheme` refuses a scheme an area plan shows.
- **Linework.** `PlanRegion.fill`, plan kinds `ColourFill`, `LegendText`, `LegendMark`.
- **Inference.** New crate `S/💡️inferences/🗺️legends`: tints rooms (cropped, hidden and phase-filtered spaces left out, colours alike on every storey), group rows with areas and a total beside the drawing, area plan measures on the space tags, symbol legend (wall, door, window, column, component types). Applied per print scale in `model-graph/compute`, which also depends on it, so views, sheets and their exports carry it.
- **Output.** Fill colour in the window canvas, SVG, PDF, DXF and raster export. Legends are not picked and survive hide/isolate.
- **Editor.** View properties "colour fill", "area scheme", "symbol legend"; `createView` kind `area-plan` (menu and palette), fault `bim.view.scheme-missing`. EN and DE.

## Laws
`🗺️legends/🧪️tests`: fixture and `🐍️.py` over the zoning snapshot (usage, name, zone, four schemes, two storeys); Rust tests in `🔬️unit` for rows and colours, swatches and tints, untouched view.

## Partial
- No test of the refusals, the symbol legend, the net measure on tags, the SQLite round trip or any export of a fill. No mutation fixtures for the new `set-view` fields.
- A sheet viewport with its own crop cuts the legend off; place the viewport uncropped.
- Legend areas are m², not project units. Legends have no heading word (no language in linework); an area plan is headed by the scheme's name.
- The legend sits right of the drawing and cannot be moved.
- Viewer windows not checked. No IFC mapping.
- The `PlanKind` mirrors under `S/💡️inferences` were already missing older kinds; only the new ones were added.

## New crates and dependencies (for the coordinator)
| Crate | Need |
| --- | --- |
| `semio-s-artifact-bim-model-legends` (new, `S/💡️inferences/🗺️legends/📦️packages/🦀️rust`) | root member, `Cargo.lock`, `📋️build-owners.json` |
| `semio-s-artifact-bim-model-inferences-core` | adds the new crate (in its `Cargo.toml`) |

## Changes needed in other lanes
None. Edits in shared or other-lane files are small and local: the plan and section windows, `🖌️render/🗺️plan`, the SVG/PDF/DXF/raster writers, one row each in the label files, fault notices and their fixture.

## Second reading of row 11 (read only, not compiled)

- **Fixed: cropped viewport cut the legend off.** A viewport with a crop now gets its own linework (`ScaledLines.viewport`): drawing cut to the crop, legends beside it; the window widens to hold them. SVG, PDF, DXF, sheet window and text picking read `ViewLinework::printed`. Viewport crops are a declared legend input. Law `a_cropped_viewport_sets_the_legend_beside_its_crop_in_the_units_of_the_project`.
- **Fixed: legend areas** use the project units (decimal comma for a German project); units and language are declared inputs.
- **New dependencies of the legends crate** (in its `Cargo.toml`): `…-model-units`, `semio-ui-locale`.
- **Open:** space tags, area plans included, still print `m²` in `render/plan` and the SVG `lines_of` (older than this row); group totals are of the view, not of the viewport crop; underlays also show in the widened part of a cropped window; no law for the sheet window of a framed viewport.
- The root `Cargo.toml` did not name the legends crate when read.
