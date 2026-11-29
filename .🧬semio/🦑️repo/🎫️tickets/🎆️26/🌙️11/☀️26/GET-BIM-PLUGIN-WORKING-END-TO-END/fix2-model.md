# Fix round 2: model group (no build was run)

`$S` = `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any`, `$I` = `$S/🧬️schema/💡️inferences`. Every Rust edit is read-checked against the types it touches.

## dispatch-context: `the_finish_schedule_shows_the_surface_...`
- Cause: the `Surface` cell of a finish schedule carries the stable token `floor|ceiling|wall`; `cell_text` translated phases, swing and leaves but not surfaces, so German showed `ceiling`.
- Fix: labels `sv_floor` (Floor/Boden), `sv_ceiling` (Ceiling/Decke), `sv_wall` (Walls/Waende) and the three `(ScheduleField::Surface, token)` arms in `cell_text`.
- Files: `$S/✏️editor/🗣️terminology/⚠️fault-and-utility-labels/🦀️.rs`, `$S/✏️editor/🎭️modes/✏️edit/🪟️windows/🧮️schedule/🏷️vocabulary/🦀️.rs`.

## entities-families-tests (2 tests)
- Cause: the handcrafted fixture `fam-table` was named `Table`; the tests (and the family edit test, which renames it to `Dining table`) expect `Dining table`.
- Fix: fixture name is `Dining table` (nothing else reads the old name).
- File: `$S/🧪️tests/🧫️fixtures/💡️inferences/🧬️families/🪑️table/📸️snapshot/🔣️.json`.

## entities-tests (2 tests)
- Cause: the table has gained rows the test did not know: `viewport` and `sheet-revision` are named by their content (label or view, mark and description) so they have no `rename`; `issue-comment` the same. The create test also gave them a storey as parent, but they need a sheet / an issue.
- Fix: those three kinds join `named_by_content`; parents `x-new-sheet` (viewport, sheet-revision) and `x-new-issue` (issue-comment). The sheet and the issue are created earlier in the same loop (table order).
- File: `$S/✏️editor/🧩️entities/🧪️tests/🔬️unit/🦀️.rs`.

## incremental-tests
- `dirty ... a_node_whose_dependency_a_diff_changed_is_always_reported_touched` (`delete column_types/ct-rect` vs `Properties("c-1")`): `Properties` reads `type_of(id)` (existence of the type row the element names), but `properties()` only looked at the holder's own row and the templates. Now an element's `Properties` is touched by the row of the type it names (`type_of` of the dirty module, the same table `element()` uses), also when that row was deleted (the reference stays in the element). File: `$I/🕸️model-graph/🎯️dirty/🦀️.rs` (`properties(regions, snapshot, id)`).
- `a_selection_plans_only_its_kinds_and_their_ancestors`: `WallLayout` requires `Surface` (attach) in `NodeKind::requires`, and `exhaustive()` has a wall on a slab, so the closure of `LAYOUTS` is Storey, Band, WallLayout, Surface. Expectation fixed (the plan law test `the_plan_is_topological...` already requires every named parent to be planned). File: `$I/🕸️model-graph/🧪️tests/🔬️unit/🦀️.rs`.
- `an_incremental_update_equals_a_fresh_inference_after_every_row_edit_and_back` (`delete curtain_wall_types/cwt-1`): NOT resolved. Findings: the incremental result keeps the old `curtain_layout["cw-1"]` (panel Glass, 4x2), the old solid and quantity of `cw-1`, the plan/view linework and lacks the diagnostic of the dangling type; everything else equals the fresh inference. By reading, `touched` is true for `CurtainLayout(cw-1)` (`element()` -> `type_of` -> `curtain_wall_types/cwt-1`), its dependency contains `type_*` and the engine would recompute it, so I suspect the run failed (`SessionModel::update` returns the last complete inference on a fault) rather than a missed dirty node. To see which, the assertion now prints `session.report()` (its `fault`): `$I/🕸️model-graph/🎯️dirty/🧪️tests/🔬️unit/🦀️.rs`. Next cycle's message names the cause.

## tests-3: schedules table `a cell with no value is null`
- Cause: the test looked at `rows[0]` of `sch-room`; that is an item row (every cell has a value, also in the committed oracle table `sch-rooms`: item, group, item, group, total). The null cells are the group and total rows.
- Fix: the assertion reads the first `Group` row. File: `$I/📋️schedules/🧪️tests/🧮️table/🦀️.rs`.

## wall-geometry: plan-kit `r-gable.volume`
- Cause: the test compared at a fixed 1e-9, but every row of the oracle states its own tolerance (`volume_tolerance` / `bounds_tolerance` = 1e-7 for the gable, the skeleton noise); the other test in the crate and the oracle `check` use them.
- Fix: the comparison uses the row's tolerances. File: `$I/🧊️element-solids/📐️plan-kit/🧪️tests/🔬️unit/🦀️.rs`.

## wall-layout: clash-sets `a_cancelled_run_stops_at_once`
- Cause: round 1 made `tested` a closed form over all pairs, so a cancelled run still reported 1.
- Fix: a cancelled run (loop break or cancelled at the end) reports `tested = 0` (documented in the module doc). File: `$I/🧨️clash-sets/🦀️.rs`.

## family-tests: energy `the_house_is_written_with_its_roof_space_floating...`
- Cause (round 1 switched the test to the gbxml house; this is the first time it runs): five floor/ceiling parts had no construction: (1) the part of a floor/ceiling is probed at one interior point; for the four stair-hole parts the point fell into the hole of a slab (`sl-g`, `sl-u`) although the rest of the part is slab; (2) the ceiling of `sp-u3` over the bay has no attic slab, and its roof `rf-bay` stands on the storey above (the lookup only tried roofs of the room's own storey).
- Fix: `covered_by` (slab of the storey whose cover, boundary minus holes, intersects the part by more than 1e-4 m2) is the fallback when the probe point finds none, for floors and ceilings; for a ceiling the roofs of the storey above are tried before the roofs of the own storey. The dependency of the envelope includes the roofs of the storey above. A part completely inside a hole still has no data. Behaviour of every case where the probe point already finds a slab or roof is unchanged (the oracle `🌡️infer-bim-1-energy` ignores holes and only uses the own storey's roof, so fixtures without a hole or a bay roof agree).
- File: `$I/🌡️energy-envelope/🦀️.rs`. Not verified by a build; if a part lies entirely in a hole the note stays and the house fixture needs a slab there.

## tests-5: svg projection `v-elevation-east.lines`
- Not a code fault: the oracle table `🔬️measure/🔣️.json` is measured from the committed `house.svg`, which is stale against the current export (the three svg `committed export drifted` tests). Bless, then rewrite the measure table with the oracle's `write` (see the bless list of `fix-exports.md`).

## v1
- `a_wall_offers_flip_split_place_...` (`Remove property Pset.Load`): the panel built the remove label from the display caption `Pset · Load`; the test, the German text and the mutation label (`Remove property {pset}.{property} of ...`) use the identity `Pset.Load`. The input row keeps `Pset · Load (real)`. File: `$S/✏️editor/📌️panels/🔍️properties/🦀️.rs`.
- `the_schedule_lists_the_walls_and_the_section_cuts_them` (:449): the wall schedule's columns are labelled `Net volume` (`sf_net_volume`), the test looked for `Volume`. Expectation now `Net volume`. File: `$S/✏️editor/🧪️tests/🔬️unit/🦀️.rs`.
- house `attached attic walls rise into the roof...`: the old bound `0.9 < height < 2.4` cannot hold: the roof underside lies at storey top + `base_offset` (`roofs` doc, oracle `🧗️infer-bim-1-wall-depth`: `levels_[roof storey][1] + base_offset + ...`), so the attic walls (attached since c44e964) are 3.3 m (eave) to 6.45 m (gable ridge) above the attic base, and the gable ends reach the ridge in any model. The test now asserts the oracle's range: eave underside `top_elevation + base_offset - elevation` up to that plus `4.5 * tan(0.6109)` (half span 4 m plus 0.5 m overhang). If the author meant a knee wall of 0.9 m the house asset should put the roof on `st-upper` (base 5.5 m), a design decision I did not take because it changes every house export. File: `$S/📚️examples/🏡️house/🧪️tests/🧩️example/🦀️.rs`.

## Not resolved
- `incremental ... delete curtain_wall_types/cwt-1` (see above).
- Energy house: unverified without a build (see above).

## Bless
Nothing new beyond the ones named in the brief (svg house/notated/components, energy `room`, bcf, gltf, ifc frame, ifc4 examples, sheets `A-101.svg`, element-solids `frame-tilt-joins`). After the svg bless the `🔬️measure` tables must be rewritten with the oracle `write`; that fixes `v-elevation-east.lines`. Possible extra effect of my energy change: `🌿️gbxml/🏠️house` outputs if they contain floor/ceiling parts that now get constructions (check the first cycle).
