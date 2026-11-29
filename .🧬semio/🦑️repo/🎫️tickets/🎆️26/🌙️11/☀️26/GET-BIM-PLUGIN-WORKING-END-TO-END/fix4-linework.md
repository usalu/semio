# Fix round 4: linework floor, house attic, viewport row (no build run)

`S` = `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any` under `/Users/ueli/Documents/semio/`.

## 1. `the_elevation_of_a_room_is_its_outer_rectangle` (18.5997 instead of 18.6)
- Cause: round 3b made `vertical_view` drop every stroke shorter than `floor_of(scale)` = scale * 1e-5 m (1 mm at 1:100) (`S/🧬️schema/💡️inferences/🖼️view-linework/🏛️vertical/🦀️.rs`). The outline of the room is cut into pieces by `unique_strokes` (`hidden-lines/🦀️.rs`, a longer collinear edge of a neighbouring wall leaves a 0.1 to 0.3 mm remainder next to the main piece); the 0.3 mm remainder was part of the outline and was dropped (18.6 - 0.0003). The old total of exactly 18.6 shows nothing else changed.
- Fix: new `joined(pieces, floor)` in `hidden-lines/🦀️.rs`: a piece shorter than the floor is joined to the collinear, same-visibility piece it touches (the neighbour keeps its element), pieces still shorter afterwards are dropped. `vertical_view` calls `joined(pieces(..), MIN_STROKE)`.
- Unverified: that the lost 0.3 mm is touching a kept piece (derived from the exact old total, not run).

## 2. `a_view_is_drawn_at_its_own_scale...` (lines (46, 444) against (46, 472))
- Cause: the same floor depended on the scale (1 mm at 1:100, 0.5 mm at 1:50), so the number of strokes changed with the scale; the svg writer itself has no filter (grepped `io/📤️export/🎨️svg`).
- Fix: the floor is model metres and scale-free: `MIN_STROKE` = 1e-4 m (one micrometre of paper at 1:100, the sheet snap of `✒️path`), `floor_of` removed, `stroke` no longer takes a floor.
- Tests (`S/🧬️schema/💡️inferences/🖼️view-linework/🧪️tests/🔬️unit/🦀️.rs`): `no_stroke_of_a_view_is_shorter_than_ten_micrometres_of_paper` replaced by `no_stroke_of_a_view_is_shorter_than_the_shortest_stroke_whatever_its_scale` (scales 50, 100, 1000), new `a_sliver_at_the_end_of_an_outline_joins_its_neighbour_and_an_isolated_one_is_dropped`.
- Known limit: at scales above 1:100 a stroke between 0.1 mm and the paper snap can still snap to a point in the svg; scale invariance of the count is the stated law of the test.

## 3. oracle table `v-elevation-east.lines`
Not regenerated: items 1 and 2 change the svg output again (floor 1 mm to 0.1 mm, joined slivers). Another bless is needed first, then `🎨️export-bim-1-svg/🐍️.py write` for the house table.

## 4. house `the_house_infers_levels_heights_and_valid_openings`
- Cause (test wrong, implementation right): `underside_pieces` (`🧬️schema/💡️inferences/🧊️element-solids/🏠️roofs/🦀️.rs:256`) builds the underside over the footprint grown by the overhang (0.5 m) with the eave height `base_offset` at that edge. Roof `rf-main` (gable, ridge-direction 0 = ridge along x, overhang 0.5, base-offset 0.9, footprint 10 x 8) is therefore 0.5 * tan(0.6109) = 0.35 m higher at the axis of the south and north attic walls (y=0, y=8). Those eave walls are constant along the axis (`constant_dropped` in `🧲️attach/🦀️.rs:426` gives an empty profile) but their height is eave + 0.35, so the test's `height > eave` classed them as sloped.
- Fix: `S/📚️examples/🏡️house/🧪️tests/🧩️example/🦀️.rs:87-88`: `at_axis = eave + 0.5 * tan(0.6109)`, sloped means height above `at_axis`. Gable ends (west x=0, east x=10, along y) rise to the ridge (profile >= 2), eave walls have none, exactly two of each.

## 5. `every_utility_of_the_registry_arms_a_tool_that_owns_a_gesture` (row `viewport`)
- Cause: the `viewport` tool (`Place`, `✏️editor/🧵️gestures/🖼️viewports/🦀️.rs:176`) is a sheet tool: `target` returns none unless `Surface::Sheet`, the loop ran every row on a plan surface. The tool is right.
- Fix: `S/✏️editor/🧵️gestures/🧪️tests/🔬️unit/🦀️.rs:21-25`: the `viewport` row runs `Rig::on("viewport", model(), Surface::Sheet { sheet: "sh-any" })` (the demo model has drawable views, `next_view` finds one; the preview is the ghost window).
- Unverified: rows after `viewport` in the registry order (not reached by cycle 66) may carry their own surface needs.

## Files changed
- `S/🧬️schema/💡️inferences/🖼️view-linework/👁️hidden-lines/🦀️.rs`
- `S/🧬️schema/💡️inferences/🖼️view-linework/🏛️vertical/🦀️.rs`
- `S/🧬️schema/💡️inferences/🖼️view-linework/🧪️tests/🔬️unit/🦀️.rs`
- `S/📚️examples/🏡️house/🧪️tests/🧩️example/🦀️.rs`
- `S/✏️editor/🧵️gestures/🧪️tests/🔬️unit/🦀️.rs`

## Oracle runs
None (no Python oracle covers these items; the svg table is deliberately not regenerated).

## Needs another bless (after the cycle that builds these edits)
- `S/🧪️tests/🧫️fixtures/🚪️svg/🏠️house/🏠️house.svg` and then its table `🔬️measure/🔣️.json`; the other committed svgs/sheets with section or elevation views (`🪧️notated`, `🧩️components`, `A-101.svg`, `A-901.svg`, `A-902.svg`, `sheets.pdf`) if their drift tests fail.

## Unverified
No Rust build: `joined` (borrows in the match guard, closure captures) is read-checked only.
