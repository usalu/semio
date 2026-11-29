# Fix round 3b: editor failures of cycle 64 (no build was run)

`S` = `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any` (under `/Users/ueli/Documents/semio/`). All edits are test expectations except where noted; every one is read-checked.

## 1, 2, 3: family name `Table` vs `Dining table`
- Cause: the shared fixture `S/🧪️tests/🧫️fixtures/💡️inferences/🧬️families/🪑️table/📸️snapshot/🔣️.json` (loaded by `furnished()`, `S/✏️editor/🧪️tests/🧰️fixture/🦀️.rs:68`) names `fam-table` `Dining table` (fix2-model). Three other test files already require exactly that for this fixture (entities families tests `:28,:39`, family window test `:76`), so the fixture is right and the panel/place tests were stale. The authored assets (house, office: `Table`) are a different data set and untouched. The place tool names a new component `{family name} {n}` (`S/✏️editor/🧵️gestures/🪑️place/🦀️.rs:179`), hence `Dining table 1` (panic left value) and the ghost label starting with the family name.
- Fix: `S/✏️editor/📌️panels/🪑️families/🧪️tests/🔬️unit/🦀️.rs` (:61, :65 expect `Dining table`), `S/✏️editor/🧵️gestures/🪑️place/🧪️tests/🔬️unit/🦀️.rs` (:34 `Dining table 1`, :36 `Dining table 2`, :51 label starts with `Dining table`).

## 4: `every_utility_of_the_registry_arms_a_tool_that_owns_a_gesture` (row `component`)
- Cause: the loop used `model()` (the demo birth snapshot, `🖼️assets/🎬️demo` has `families={}`). The place tool needs a placeable family (`current_family`, `place/🦀️.rs:142`; `candidate` returns none, preview empty, `down` refuses with `FAMILY_MISSING`), so with no family it correctly shows nothing, and `component` is not in the no-marks allow-list.
- Fix: the `component` row runs on `furnished()` (a model with families); all other rows keep `model()`. File: `S/✏️editor/🧵️gestures/🧪️tests/🔬️unit/🦀️.rs`.

## 5: `the_schedule_lists_the_walls_and_the_section_cuts_them`
- Cause: the test looked for the record id `level:st-ground`, from the retired section drawing. The section now paints the `view-linework` inference; its datum lines are `PlanKind::Datum` polylines of the storey (`S/🧬️schema/💡️inferences/🖼️view-linework/🏛️vertical/🦀️.rs:65`) with id `{element}/{kind:?}/{n}` (`S/🧬️schema/💡️inferences/🗺️plan-linework/🦀️.rs:273`) = `st-ground/Datum/0`, and `render::plan::layers` uses that id. The demo views have no crop, so the line at z=0 is drawn.
- Fix: expectation `st-ground/Datum/0`. File: `S/✏️editor/🧪️tests/🔬️unit/🦀️.rs:477`.

## 6: house `an attached top is an authored-derived elevation outline`
- Cause: the implementation is right, the expectation was too strong. `attach::apply` (`S/🧬️schema/💡️inferences/🧱️wall-layout/🧲️attach/🦀️.rs:426-433`, `constant_dropped` documented: a wall along the eave stays a plain flat-topped wall) leaves `top_profile` empty where the roof underside is constant along the axis; the attach unit test `🧪️tests/🔬️unit/🦀️.rs:60` states the same. The house roof `rf-main` is a gable (ridge-direction 0, overhang 0.5, base-offset 0.9): two attic walls are eave walls (constant 3.3 m, empty profile), two are gable ends (rise to the ridge, profile >= 2). The test demanded a profile on all four.
- Fix: gable-end walls (height above the eave) must have a profile of at least 2 points, eave walls must have none, and exactly two walls are gable ends. Stricter, not weaker. File: `S/📚️examples/🏡️house/🧪️tests/🧩️example/🦀️.rs:87-89`.

## Unverified / bless
- Nothing compiled. Closure typing in the house test (`sloped(*id)` on `&&String`) read-checked only. Which two attic walls are the gable ends is derived from the asset (east/west along y, ridge along x), not run.
- Item 5 assumes the first vertical view of the demo (`v-elevation-east`) draws its datum lines in the cycle (no crop).
- No committed export is affected; no bless needed.
