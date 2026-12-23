# Commit compute (owner: commit-compute, 2026-12-22)

## Facts (read from code, nothing run)

`I` = `S/🧬️schema/💡️inferences`. One graph, 36 node kinds (`I/🕸️model-graph`). `plan::build` lists every node of every kind with its real
parent keys; `ModelInferenceSession` is instantiated with `kinds::ALL`, so every consumer (including a plan redraw or the status line) walks
and computes the whole plan. A node is skipped when the diff cannot have touched it and no parent moved (`carried`), or when its
dependency hash is unchanged (`confirmed`).

Readers: P plan, W 3D world, C section, H sheet, T schedule, F family windows; O outliner, I properties, D diagnostics, K coordination,
Op options panel / switcher, L family browser; S status line; G gestures; X exports.

| Kind | One node per | Parents | A one-wall edit recomputes | Read by |
| --- | --- | --- | --- | --- |
| storey | storey | storey below | nothing | O, I, W, G, C |
| band | wall | none | that wall | wall-layout |
| cut | opening | none | nothing | opening-frame |
| surface | attach target | storey | only if the wall targets change | wall-layout |
| wall-layout | wall | storey, own band, neighbour bands, surfaces | the wall and walls joined to it | O, I, G, X |
| curtain-layout | curtain wall | storeys | nothing | G, X, I |
| host | host of openings | storey, layout | hosted openings' host | opening-frame |
| opening-frame | opening | host, cuts of the same host | openings of the wall and of re-joined neighbours | G, X, I |
| stair-run / ramp-run | stair / ramp | storeys | nothing | I, X, solids |
| solid | element | storey, layout / frames / runs / family | wall, joined neighbours, hosted fillers, wall sweeps | W, X, sections/elevations |
| family | family | none | nothing | F, L, G, W |
| component / mep | element | storey, family, host wall | hosted components | X, I, solids |
| room | **storey** (all rooms) | storey, all wall layouts of it | rooms of that storey | G, I, energy, plan |
| annotation | storey | face walls | that storey | plan, G, X |
| plan | storey | every layout, frame, run, room of it | that storey | view (plan kind), G, IFC |
| view | **view** (10 in the house) | plan views: the plan's parents; section/elevation: levels and ALL solids of the building | every plan/ceiling view of the storey and EVERY section and elevation (hidden lines) | P, C, H, G, SVG |
| sheet | sheet (3) | its views | sheets showing an affected view | H, O (number and paper only), X |
| quantity | element (+ spaces) | layout, frames, solid | wall, neighbours, rooms of the storey | T, I, O (zones) |
| totals | storey / building / project | quantities | storey, building, project | X, I |
| schedule | schedule | its quantities and properties | schedules listing walls or rooms | T, CSV |
| zone / scheme | zone / area scheme | space quantities | if rooms moved | O, I |
| option-scope | model | **every quantity** | the whole model | P, W, C (visibility), Op |
| phase-visibility | storey | none | nothing | W |
| properties | holder | parent holder | nothing | I, T, X |
| diagnostics | storey, building, model, energy, data | layouts, frames, rooms, solids of roofs, MEP, envelopes | storey, building, energy | D, S (through the index) |
| diagnostic-index | model | all diagnostics | rebuilt | S, I (mep, components), D |
| probe | solid picked by a clash set (house: stair, wall, column, beam, slab) | solid | the wall and moved neighbours | clash-set |
| clash-set | set (2) | all its probes | **whole set**, pairwise | K |
| rule | rule (6) | rooms, runs, frames, zones | rules over moved rooms or doors | K |
| envelope | space (16) | rooms of 3 storeys, all layouts and frames of the storey | every space of the storey and of the storeys next to it | gbXML, I, W overlay |
| energy-totals | zone, building, project | envelopes | all | I, X |
| mep-clash | storey | its MEP | nothing | D |
| structural-analysis | model | **all** storeys, layouts, solids | **whole model** | W overlay, gestures, IFC, solver |

Per element and reused: band, cut, surface, wall/curtain layout, host, frame, runs, solid, family, component, mep, quantity, properties,
probe. Per storey: room, annotation, plan, phase-visibility, mep-clash, envelope (per space but storey-coarse). Whole model:
option-scope, diagnostics-index, structural-analysis, project totals; whole collection: clash sets, section/elevation views.

## Findings

1. All 36 kinds are computed before the first body renders, whatever the window shows. The status line alone needs `diagnostic-index`,
   whose closure is nearly the whole graph.
2. Sections and elevations are redrawn (hidden-line removal) for every view of the building on any wall edit, also views nobody shows.
3. `option-scope` needs every quantity only to fill the per-option takeoff. A model without design options (the house) has no takeoff,
   yet plan, section and 3D visibility wait for all quantities.
4. A node is computed by `F` `infer_field` in plan order only: there is no way to ask for some nodes first, and an abandoned run keeps no
   record of which nodes it moved, so the run after it examines every node again.
5. The framework already offers the background turn mechanism: `ArtifactEditor::pending_effects` is polled after window renders and
   document changes and may answer `Effect::DispatchAction`; `analyseModel` is the stepped, cancellable job.

## What changed

Framework (`commit-compute-1222.patch`, applied): `FieldUpdate::demand/release/is_ready`; a run that ends early keeps the regions and
moved entities, so the next one still carries what no diff reaches.

Contract of `demand` (to be written into the framework in a later patch): it reorders the plan from `next` on. That is only safe while no
compute is pending, which holds for `step_field_cold` by construction of today's driver but not by type. Never use `demand` with the funded /
original driver. Same later patch: `demand` should sweep entities that left the plan (today the BIM session does it, see below).

BIM (live):
- `model-graph/session`: `Demand` (+ `plan`, `section`, `world`, `schedule`, `sheet`), `try_toward` (demanded first, rest left open),
  `open_progress`, `step_background` (32 computes a slice), `claim_background`; entities that left the plan are withdrawn from the
  projection at once (one extra plan build per partial slice) and put back if they return.
- `model-graph/instance`: `with_view_demand`, `with_document_demand`, `checking`, `claim_background`. `Analysis::driving` (the `analyseModel`
  job) now runs slices and leaves the session in place between turns; `read_rendered` finishes an open run before lending, so mounted exports
  (model, gbXML, sheets, CSV) never read a missing kind. Every existing full call still settles everything.
- `model-graph/plan`: `option-scope` has no quantity parents without design options.

## Adoption: every read of the inference

S = the subset root, E = S/✏️editor. "demand" = only what the consumer shows; "full" = everything, on purpose.

| reader | what it asks | state |
|---|---|---|
| E/play-app status line (`problems_of`) | nothing; reads the diagnostic index once current, else "Checking model… n%" | demand |
| E/play-app plan body + switcher | `Demand::plan(view, storey)`, options | demand |
| E/play-app world | `Demand::world(structural_overlay, energy_overlay)` | demand |
| E/play-app section | `Demand::section(view)` | demand |
| E/play-app schedule (`with_view_deferred`) | nothing; the shown table, or all for the list, is brought up first by the background run | demand |
| E/play-app sheet | `Demand::sheet(active)` | demand |
| E/play-app family, family view, families panel | families | demand |
| E/play-app options panel | option scope | demand |
| E/play-app outliner | levels, wall layouts, zones | demand (refresh-scope moved sheet number/paper to the snapshot) |
| E/play-app properties, nothing selected; library; classification; issues | nothing (model only) | demand |
| E/play-app properties, one selected entry | `Demand::element`: its layouts, quantities, properties and what it is drawn or placed on; a larger selection shows no inferred field | demand |
| E/play-app diagnostics, clashes, rules | nothing; "Checking model…" while a run is open | demand |
| E/play-app `pending_effects` | dispatches `analyseModel` once per open revision | background |
| E/gestures `settle_taken` | `gestures::demand_of(surface, utility, selection)` | demand (gestures) |
| E/gestures area tool `probe_rooms` | rooms of a probe model, own session | demand |
| E/commands canvas-pointer-down (no gesture owner) | the plan of the storey | demand (gestures) |
| E/commands analyse-model: job | slices until nothing is open | full, background |
| E/commands analyse-model: `handle` (no mounted view) | everything | full |
| E/commands export-model, gbXML, export-sheets (`read_rendered`, `handle`) | everything (finishes the open run first) | full |
| E/commands export-schedule-csv (job and `handle`) | everything | full |
| E/commands coordinate (issues from clashes: an acceptance check) | everything | full |
| S/viewer bodies | `with_demand`: solids, or the plan of the storey | demand |
| S/io one-shot exports and IFC import | `try_with_inference` / `probe::<WANT>` | full or selected, no session of a view |

Reads without a committed render operation (`ArtifactEditor::render` without an owner, tests) ask for everything, because no
background run follows them.

Guard: `E/🧪️tests/🎯️demand/🦀️.rs` (law: `guard` in the demand fixture). On a warm session, after a wall edit, it runs the status
line, every default body and panel, the properties of a selected wall after another edit, an open schedule table and its background
slices, and pointer down / move / up. It fails if any of them leaves nothing open (a full read) or computes a heavy kind; a final full
read proves the detector. Registered in the model package mirror as `demand_tests`. The completeness test of the mounted
diagnostics panel runs `analyseModel` first.

**Properties.** While the run is open, the fields only the whole model answers (clashes, rules, issues, energy, template reach) read
"Checking model…" / "Modell wird geprüft…" (`waits_for_checks` in the panel).

**Schedules.** Nothing is waited for, also on the first display. While the shown schedules are not current, the table is built
from the current snapshot (`S/🧬️schema/💡️inferences/📋️schedules/⏱️live`): which rows exist, names, numbers, usages, types, phases,
storeys, hosts, swings, typed properties (effective values computed from the snapshot), opening width and height, stair width and
railing height. Only computed columns (`rows::computed`) keep the last values, marked "… · updating" / "… · wird aktualisiert"
as text; an element no run has measured shows "updating" alone there, and a filter on a computed column keeps it. When sorting,
grouping or filtering reads a computed column, rows keep the order of the last table (material take-offs, which have no typed
cells, keep it through the unchanged last values). Once current, the inferred table is shown unchanged. The list's row counts are
computed the same way and marked only where quantities decide them. The background run computes the shown schedule first; exports
settle everything.
Limits: computed cells turn current per table, not row by row. In material and finish schedules the layer and surface rows of an
existing element are computed, so they follow a type change only when current, and a new element shows one placeholder row.
Each rendering while updating reads every candidate element of the shown schedules once (not timed).
Guard: `E/🧪️tests/🎯️demand` checks that a value set with `setField` is in the next table, that a deleted element's row is gone,
and, in a second test, that the snapshot-built table with complete quantities equals the inferred one for every preset.
Not run. The preset used by the guard is inserted by the test; the reference model has no schedules.

**Progress of the background run.** No change needed: the shell reveals an operation's progress group only after the user's
`operationRevealDelay` (UI preference, default 400 ms, 0 to 2000), and the group sits in the outliner panel's scope, not over a
drawing, and takes no focus. Not verified in a running shell.

Visible consequences: until the background run is through, the status line, diagnostics, clashes and rules say "Checking model…".

## Not done

- Narrowing a view's parents to its volume: a node's hash chains the dependency hashes of its parents, not their values, so this needs
  conservative bounds of every family before its solid exists; a wrong bound is a stale drawing. The house's elevations and sections reach the
  whole building, so it would save nothing there. Sections and elevations are now simply not drawn until shown (demand), printed or exported.
- One edited wall recomputes the layouts within two touches of it (the join rule reads that far): on the house 8 of 9 ground-floor walls.
- The `component` dirty rule (any wall change) only costs a dependency hash, never a compute; left.
- Milliseconds: unmeasured (no builds).

## Tests

- SQLite references (run): framework `demanded entities…` with the file 8/8; `model-graph/🧪️tests/🎯️demand/🟦️.ts` 2/2.
- Rust, written and not run: 3 framework tests in the patch; `📈️incremental` `mod demand`: random edit/undo/partial-demand/interrupted
  sequences equal a fresh inference; census of one dragged wall on the house (untouched kinds, bounds, demanded + background computes equal
  one full update); a full read after a partial demand misses no kind. Law: `🧫️fixtures/💡️inferences/🎯️demand/🔣️.json`.

## Riskiest compile spots (re-read against the definitions)

Newest, parse-checked only: `schedules/⏱️live` (the `collect` into `BTreeMap<&str, &_>` for `with_effective` and `table_over`),
`table_over` (the `Source` list extended with borrows of `quantities`, the `unknown` closure), `current` / `table_rows` in the
schedule window (`Cow`), and the guard's use of `set_field`, `delete_selection` and `live`.

1. `session::step_cold`: `FieldUpdate::demand<P, F>(&P, impl Fn(&K) -> bool)` with explicit `P, F` is allowed; the closure captures
   disjoint fields (edition 2021). Checked.
2. `session::adopt` / `finish_cold`: `values` borrows `engine` only; `InferenceStep.key` and the `InferredField` import exist. Checked.
3. `instance::read_rendered`: the closure now declares its return type, so `?` inside it cannot be ambiguous. `advance_background`: fine.
4. `RetireOwned`: `BTreeSet<T>`, `bool`, `f32`, `usize`, `u64` have impls; `ModelNode` derives it. Checked.
5. Test crates: `parse_dsl`, the house example, `ModelDiff::walls(impl Into<String>, Entry)`, `protocol::apply_diff_cold` exist. Checked.
6. New and not type-checked: play-app `demand_of` / `scheduled` / `pending_effects` and the schedule branch, `Demand::element`,
   `instance::with_view_deferred`, the new parameters of `properties::render` and `schedule::{render, table_parts, list_rows}`, the
   viewer's `with_demand`, the guard test (`render_body` is now public for it).

## Review against views and groups (2026-12-22, read only, not compiled)

- Fixed: `view-linework/markers::dependency` hashed every viewport and sheet for every view, and every section line for section
  views, so moving one viewport recomputed all plan and section drawings. It now hashes what `draw` draws: plane, crop and
  label of each marked view, nothing when markers are hidden.
- Field selections: the IFC export has `VIEWS`; SVG and PDF exports ask for `VIEWS` / `SHEETS | VIEWS`; editor plan, section and
  sheet demands reach their `View` nodes. No further gap found. No inference reads element groups.
- View-hosted annotations are computed inside their `View` node, whose dependency covers the records, styles and referenced
  elements; a detail follows its parent through `resolved` in plan and dependency. In sections anchors are free points, so no
  wall layouts are needed.
- Group edits: `groups` is in `READS`, so a group edit walks the plan and recomputes nothing. Kept, the planned schedule group
  column needs it.
- For views (a9053ce1f39e331bf): `resolved` does not copy `depth` to a detail; properties show no measured or printed value for a
  dimension or tag on a view.
- For groups (a764df08dea71fa53): the group column belongs in `schedules::rows::Facts`, not in `rows::computed`.
- Expected outputs of the demand tests are unaffected by reading; the incremental annotation tests were not re-checked by running.
- A selected dimension on a view now demands the layouts of the walls it is anchored to (`Demand::element`); the properties compute its value from them and would otherwise read stale ones after a wall edit.
