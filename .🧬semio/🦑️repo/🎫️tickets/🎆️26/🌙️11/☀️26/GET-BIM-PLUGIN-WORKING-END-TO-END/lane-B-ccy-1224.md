# 🖱️ Lane B (canvas and tools) in `~/.frz/ccy` (2026-12-24)

**Written, not compiled, no Rust test run.** Only the Python oracle of the temporary-dimension cases ran (passes). Some changed `.rs` files were syntax-read with `rustfmt`.

`A` = subset root, `E` = `A/✏️editor`, `G` = `E/🧵️gestures`.

## Row 1: editable temporary dimensions

- New crate `G/⏱️temporary-dimensions` (pure geometry plus marks). A straight wall, curtain wall or beam shows the perpendicular distance to the nearest parallel wall or grid line on both sides and its own length. A column or unhosted component shows distances to the nearest wall or grid line on each side in two directions.
- `G/🎯️select`: Tab / Shift+Tab (the existing `gestureNext` / `gesturePrevious`, already in the tools menu) or a press on a value chooses a dimension. A typed value moves the element (`move-elements`) or the axis end (length). Escape drops the choice first. The two end distances of an opening can now be pressed too.
- `G/🫧️overlay`: draws them on a plan while the select tool is armed; `plan_tab_cycles` makes Tab belong to them. `E/🖥️play-app`: two lines.
- Schema, mutation, inference and IFC: none needed, the values are derived and write existing mutations. No new labels: a dimension shows numbers only.
- Laws: `G/⏱️temporary-dimensions/🧪️tests/🔬️unit/{🔣️.json, 🦀️.rs, 🐍️.py}` (numpy oracle), three tests in `G/🎯️select/🧪️tests/🔬️unit`.
- **Partial:** plan only (not 3D or section); distances run between axes, not faces; arc walls, stairs, slabs and other elements have none; a reference must reach past the middle of the element.

## Row 6: project units

- Gestures: every hard-coded metre or degree readout goes through `ToolContext::{length, angle}` (new, in `G/🧭️session`); `length_label` now takes the context. Typed `z`, `rot`, section sizes and underlay calibration/turn read project units; `place::length` is removed.
- Tool options (`E/🎛️chrome`, `E/🎮️commands/🧰️set-tool-option`): fields show and accept the project unit with its sign in the label; stored values stay metres and degrees. `stored()` takes `ProjectUnits`.
- World window: section offset in project units (`E/🎛️chrome`, `E/🎮️commands/🪟️set-view`). View camera and section box in the properties: each part converted (`E/🧩️entities/📏️display` `editable_list` / `typed_list`, `🩹️set-field`). Issue viewpoint distance too.
- Plan window room tags, locked-dimension prefill, fillet notice (`{max}` now carries its unit).
- CSV and XLSX schedules: measured numbers in project units, unit named in the heading; default projects are unchanged apart from angle columns, which are always in the project angle unit. `schedule_records` and `ScheduleCsvCursor::write` take `ProjectUnits`.
- `units::in_unit` (new): the bare number and unit sign of an SI value.
- Laws: new cases in `set-tool-option/🧪️tests/🗂️fixtures`, `📏️display/🧪️tests/🔣️fixtures/lists.json`, one CSV millimetre test. Conversions checked by hand and with Python `math`; no third-party units library is installed.
- **Partial:** not converted: outliner and families panels, family editor volume, room tags in the viewer, section and sheet windows and sheet/SVG export, detailing tool options (row 7). The words of the issue viewpoint stay English. Comma-separated lists (camera, section box) always use the decimal point. A foot-inch project enters tool options as decimal feet.

## For the coordinator

- New crate `semio-s-artifact-bim-model-gestures-temporary-dimensions` at `E/🧵️gestures/⏱️temporary-dimensions/📦️packages/🦀️rust`: add to the BIM model `Cargo.toml` members, `📦️packages/🦀️rust/{Cargo.toml, 📜️script.ts}`, `📋️build-owners.json`, and lock.
- New dependencies (manifests already edited):
  - `move-storey`: `gestures-temporary-dimensions`, `units`
  - `dispatch-context`, `commands/core`, `🚪️io`: `units`
  - `window-plan`: `units` (and `schema` where it was missing)

## Other lanes

- A (CSV, schedules): the two changed signatures above; `column_unit` / `column_value` in `📊️csv` convert calculated columns by their unit symbol, so a new unit symbol needs a row in `converted`.
- D: `🚪️io/📤️export/{📊️csv, …/📕️xlsx}` changed here; `🎨️svg/🖍️drawing` still writes `m²`.
- E: `E/📌️panels/{🌳️outliner, 🪑️families}` still write metres.

## Second reading (2026-12-24, rows 1 and 6, read only, nothing compiled)

Fixed:
- `🚪️io/📤️export/{📊️csv/🧵️.rs, 📕️xlsx}`: the matches on `ScheduleCell` lacked the `Partial` variant of the calculated-columns lane (would not compile).
- The same files and `📊️csv/🦀️.rs`: a partial total was worded with its SI sum under a converted heading; it now goes through `ScheduleTable::printed`, and the streamed and the whole CSV word failed totals alike.
- `🎯️select`: Escape inside an entered group left the group before dropping the chosen dimension.

Checked: signatures and callers, manifest dependencies of the crates that mount the changed files, no new cycle, direction of a typed distance and length, one mutation per typed value, `shows()` compares placed coordinates with the section box.

Open:
- Walls joined to a moved wall do not stretch with it: `move-elements` patches only the named ids (same as a drag). Openings and hosted components follow.
- A chosen dimension is an index; a selection changed from a panel keeps it, so it then names the same position of the new element (shown in brackets).

Follow-up, the second open item is fixed (not compiled): a chosen dimension is bound to its element's id (`🎯️select`, `settle` on every event, key and typed line, and in the preview), so it is dropped under any other selection and never names another element. Law: `a_chosen_dimension_is_dropped_when_the_selection_changes_so_a_typed_value_reaches_no_other_element`. Remaining edge: a selection changed away and back with no canvas event, key or typed line in between is not observed by the tool; the choice then still names the same element it was made on.

## Row 6 finished (2026-12-24, second agent; written, not compiled, no Rust test run)

`A` = subset root.

- **Law** `A/🧬️schema/💡️inferences/📏️units/🧪️tests/🔬️unit`: `🔣️fixed-units.json` (rule, cases, allow-list with reasons), two tests in `🦀️.rs`, oracle `🐍️.py`. Only the oracle ran: it passes.
- Space tags: `PlanText.measure` is now the printed string (Rust, both TS mirrors, legends), so plan and section windows, sheets, viewer, SVG, PDF, raster, DXF and DWG print the project area unit. Plan and view dependencies declare `units` and `language`; plan `READS` has `project`. Fixed on the way: a ramp tag passed its slope as the area and printed it as m².
- Also in project units: section datum levels, angular dimensions (dependency declares `units`), outliner, families panel, family window and override rows, clash and rule rows, raised-issue descriptions, issue viewpoint, envelope markers, sun marker, diagnostics panel (`render_in`; the unit after a placeholder in `💬️messages` declares the quantity).
- Properties: inferred rows are converted (they showed SI in every project), labels carry the unit only where the value is a bare number (`display::unit_label`), terminology no longer spells units. Component and underlay rotation are held in radians (the underlay one was converted twice).
- History labels and refusals of move, offset, copy, rotate, align, base offset, storey height and opening fit state no numbers: a mutation has no project at hand.

### For the coordinator

New dependencies (manifests edited, lock not): `units` in `plan-drawing` (also `semio-ui-locale`), `plan-linework`, `components`, `wall-layout`, `inferences/🧪️tests` (tests-5), `🧵️gestures`, `🎮️commands`.

### Open

- Changed default texts may still be asserted by tests I did not find (diagnostic texts now read `m³` and a German decimal comma, family values read `1.6 m`, ramp `measure` is none).
- The law scans `.rs` only. Mutation schema `🔣️.json` argument labels still say `(m)` and `(rad)` (SI payloads); the diagnostics CSV and JSON exports render in default units.
- Ramp tag, ramp slope row and spot slope texts keep their own percent and ratio format, not the project slope format or decimal comma.
- A foot-inch length in diagnostics and tags rounds to at least 1/8 inch.

## Row 1 finished (2026-12-24, third agent; written, not compiled, no test run; `rustfmt --check` and JSON parse only)

- **Dragging did not stretch joined walls either** (`move-elements` patches only the named ids). Both do now, through one function: `🧵️gestures/🚚️transform` `move_step` (select drag, move tool, 3D drag, typed temporary dimension) writes `move-elements` plus one `set-wall-axis` per joined wall in one step (one undo), refused whole if any part is refused.
- "Joined" is the wall-layout inference's `Miter` or `Butt` at that wall's end (`stretched`): the joined end follows by the move vector, the other end stays, bulge kept. A wall the moved wall butts against stays. `stretch_marks` ghosts the new axes during a drag (not during a copy).
- **Why no dimensions:** `⏱️temporary-dimensions` `blocked` (curved, hosted component, other kind, no reference beside it, several selected) and `🫧️overlay` `blocked_note` draw one plan label; EN and DE in `🗣️terminology/🏠️model-and-window-labels` (`dimension_blocked_*`). Openings keep their end distances.
- Laws (hand-computed): `🎯️select/🧪️tests/🔬️unit` (stretched axes for drag and typed value, typed equals drag, butting wall, notes in both languages); updated move expectations there, in `🔣️.json`, `🚚️transform` and `⌨️typed` tests.
- **Coordinator:** new dependency `mut-any-161` (set-wall-axis) in `📌️panels/🤝️coordination/📦️packages/🦀️rust/Cargo.toml`; lock not updated.
- **Partial:** notes are plan only (3D and section show nothing) and cover placed elements, not annotations or views. A typed length and a dragged end handle still move only that wall's end. Rotate does not stretch joined walls.

## Second reading of the wall stretching (2026-12-24, fourth agent; written, not compiled, no Rust test run)

Fixed in `🧵️gestures/🚚️transform` (`stretched`, `move_step`):
- A shared corner was followed only for `Miter`/`Butt`. A wall that runs through the corner (`Through` at its own end) or a third wall at a node with an explicit butt stayed behind. Every join at that end now counts, plus a joined end of a moved wall lying on it.
- A joined wall reduced to zero length showed the generic refusal, and an inverted one was written. Both are now refused whole with `bim.tool.stretch-collapses`.
- A joined wall shortened past an opening that fitted was written. It is now refused with `bim.tool.stretch-openings`. Both codes have EN and DE notices and are in the fault-notice fixture (its Python check passes).

Law: `a_move_that_would_collapse_turn_or_cut_an_opening_of_a_joined_wall_is_refused_whole`. No law yet for the through-corner case.

Read and unchanged: L, T (the butting wall follows, the through wall stays), cross joins (not stretched), both walls selected (stretched only once), one history row, curved neighbours (bulge kept), no new dependency or cycle.

Open:
- Concurrent editors: `move-elements` is relative, but each `set-wall-axis` carries an absolute axis from the mover's snapshot, so it overwrites a concurrent edit of that neighbour (also its far end). A relative stretch mutation would be needed.
- A preview still ghosts a move that will be refused.

## Open items fixed (2026-12-24; written, not compiled, no Rust test run)

This replaces the "Open" list above.
- `move-elements` derives the stretched walls from the base it is applied to (`🚚️move-elements/🔺️diff`: `stretched`, `blocked`, `change`); the gesture writes that one mutation, the payload is unchanged and the inverse places the stretched walls back. Collapse, cut-off opening and pinned joined wall are refused there.
- The preview runs the same check and draws a warning with the refusal's notice.
- Laws: shared corner with a butting wall; move against a far-end edit and a rename. The `moves-a-wall-and-its-opening` fixture now stretches `w-east` (its Python oracle did not run: `deepdiff` is not installed).
- Coordinator, lock: `move-elements` gains `wall-layout`; `coordination` no longer needs `mut-any-161`; `gestures/tests/editing` gains dev `mut-any-86`, `-133`, `-161`.
- Left: a concurrent `set-wall-axis` applied after a move still writes its whole axis.

## Typed lengths and end handles stretch too (2026-12-24; written, not compiled, no test run)

- `set-wall-axis` has `stretch: Option<bool>`; the end/curve handles, the typed length and the properties `axis` field set it. Fillet, split-wall and undo leave it out, so they move one axis only.
- Both mutations derive followers at apply time through one function (`move-elements/🔺️diff`: `followers`, `blocked`, `carry`), so concurrent edits to neighbours stay. Undo is one `place-elements`.
- A butting wall follows a translation as before; when only one end moves it slides along its own line to meet the new axis.
- Refusals: joined walls as for a move; the edited wall only for a cut-off opening (it may turn any way). Notices reworded (EN, DE) to cover both. Handle drags preview the refusal; a typed value is refused on entry.
- Laws in `🎯️select/🧪️tests/🔬️unit`: move, typed length and dragged end agree (corner, three-wall corner, cross); refusals; concurrent edit and undo.
- Coordinator, lock: `mut-any-161` (set-wall-axis) gains `mut-any-84`, `mut-any-133`, `ramp-runs` (also dev and testkit).
- Open: bent (arc) butting walls and arc hosts do not follow a one-end change; rotate still does not stretch.

## Second reading of typed lengths and end handles (2026-12-24; read only, nothing compiled)

- Fixed: `〰️set-wall-axis/🔺️diff/🦀️.rs` had `usesemio_…` (missing space), a syntax error.
- Checked: every `SetWallAxis` literal sets or spreads `stretch`; JSON schema, TS, proto and graphql mirrors carry it (binary payload is opaque, no SQL mirror found); the three new dependencies resolve and no BIM crate cycle exists; preview, refusals, concurrent neighbour edits and the one-step inverse read as described.
