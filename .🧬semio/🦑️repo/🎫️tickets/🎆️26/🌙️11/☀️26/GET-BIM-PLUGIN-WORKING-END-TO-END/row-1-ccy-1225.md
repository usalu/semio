# Row 1, temporary dimensions (clone `~/.frz/ccy-r1`, 2026-12-25)

No Rust was compiled or run. Paths below are relative to `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor`.

## What already existed

The row text ("only live readouts while drawing exist") is out of date for this clone.

- `🧵️gestures/⏱️temporary-dimensions` (crate, fixtures, numpy oracle): wall, curtain wall and beam to the nearest parallel wall or grid on both sides, plus length. Column and free component to walls and grids in two directions. EN/DE note saying why a selection has none.
- Select tool: Tab or a press chooses a value, a typed value goes through `length_in` (author language, project units), Escape cancels, one history row, stretch refusals.
- Opening: distances to both host ends, choosable and typed.
- Not a plan-only stub. No live-while-drawing code was involved.

## Added

- **Wall, curtain wall, beam: distances along the axis from each end** to the nearest crossing line. A wall counts only beyond the end; a grid line counts anywhere on that end's half. No value while the end rests on one. Typing moves the whole element along its axis; joined walls follow as in a move.
- **Opening: gaps to the neighbouring openings** (nearest wholly before and wholly after), drawn on the other side of the host. Tab order: start, end, before, after. A press on the value chooses it. The neighbour never moves.
- **Pins:** a canvas write that a pin refuses now raises `bim.pin.pinned` with the element name. Before, it raised the generic "overlaps another element or leaves its host". The change is in `Step::write`, so it covers every gesture that writes through it. The command path now uses the same `pinned_by`.
- **Impossible values:** new EN/DE notice `bim.tool.dimension-value` (zero or negative on an element, negative on an opening). An opening distance that would overlap or leave the host keeps the existing notice. Retyping the current opening distance now does nothing.
- The chosen opening distance is bound to its element and dropped when the selection changes.
- Fixed a misplaced docstring above `axis_step`.
- Law: 3 new cases in `🔣️.json`, a new `🕳️along/🔣️.json` (3 cases), the numpy oracle extended to solve the crossings and gaps itself, one new Rust law and 3 select-tool tests.

## Where it works

- **Plan:** everything.
- **3D and section:** no temporary dimensions on walls, columns or components. Openings keep the existing Tab and typed distances (now including the neighbour gaps), with a guide for the chosen one but no value labels.

## Performance (reasoned, not measured)

- One selection scans the walls, curtain walls and grids of the storey once: O(n) plus a sort. Opening gaps are O(openings).
- A few thousand references should stay far below 100 ms. The overlay, the Tab check and the tool preview each recompute it, with no memo.
- The snapping search was not reused: `SnapIndex` answers "which points lie near the pointer" within a reach, while this needs the nearest line in a direction at any distance.

## Not done

- Distances are to axes and grid lines, not wall faces.
- Columns are not references for walls. Hidden elements are still measured to.
- A wall that overshoots a crossing **wall** gets no end value (only grid lines count inwards).
- No 3D or section dimensions for placed elements.

## Run and not run

- Run: the Python oracle (`ok`); source-closure sizes (move-storey 3563 lines, dispatch-context 3557, coordination 3436, temporary-dimensions 376, all under the limits); `rustfmt` comparison (the remaining differences seen were import order and layout in code I did not write).
- Not run: cargo check and tests, so the Rust is only read through. No app or browser check.
- No new crate and no `Cargo.toml` or lock change.

## Changed files

- `🧵️gestures/⏱️temporary-dimensions/🦀️.rs`
- `🧵️gestures/⏱️temporary-dimensions/🧪️tests/🔬️unit/{🦀️.rs, 🐍️.py, 🔣️.json}`
- `🧵️gestures/⏱️temporary-dimensions/🧪️tests/🔬️unit/🕳️along/🔣️.json` (new)
- `🧵️gestures/🎯️select/🦀️.rs`
- `🧵️gestures/🎯️select/🧪️tests/🔬️unit/🦀️.rs`
- `🧵️gestures/🪟️opening/🦀️.rs` (`span_marks`)
- `🧵️gestures/🧭️session/🦀️.rs` (`pinned_by`, `DIMENSION_VALUE`, `PINNED`)
- `🦀️.rs` (`pinned_target` uses `pinned_by`)
- `📢️fault-notices/🦀️.rs`
- `🗣️terminology/⚠️fault-and-utility-labels/🦀️.rs`
- `🧪️tests/📣️fault-notices/🔣️.json`

## Second reading

Read as a compiler would (signatures, callers, imports, borrows, match arms, crate dependencies), then for behaviour. No compile or type error found by reading. No defect found in what was added: typed values move only the selected element (joined walls follow as in a move), pins are refused by name, one history row per typed value, signs and sides are right, openings cannot overlap or leave the host, one selection costs a few O(n) passes per frame.

The two open items were cheap, so both are fixed (they replace the two lines under "Not done"):

- **Overshoot:** a wall that runs through the axis (crosses it strictly inside itself) now counts inside the half of an end, like a grid line. A wall that only butts against the axis still does not. New fixture case; the "wall there does not count" case now uses a butting wall.
- **Hidden elements:** `temporary_dimensions::of` and `blocked` take `shown: &dyn Fn(&str) -> bool`. `plan_records`, `plan_tab_cycles` and `blocked_note` take `&Shown`. Callers updated: select tool, play-app (plan window hide/isolate lists), 3 test sites. New select-tool test.

Further files: `🫧️overlay/🦀️.rs`, `🖥️play-app/🦀️.rs`, `🧵️gestures/🧪️tests/🔬️unit/🦀️.rs`.

Seen, left as is (the base does the same): Escape with a distance chosen on an opening also deselects the opening, while for a temporary dimension the first Escape only drops the choice.

Run: the numpy oracle with the repository `.venv` (`ok`); `rustfmt` parses the four files checked. Not run: cargo check and tests.

## Wall faces (third pass)

This replaces "Distances are to axes and grid lines, not wall faces" above.

- **What is measured:** clear distances by default. Walls use their layers and location line (`offsets_of`), curtain walls their deeper mullion, beams their profile width, columns their rotated profile. Grid lines have no thickness. Typing sets exactly that clear distance by moving the selected element.
- **Overlap:** touching or overlapping faces give no value. An end joined into a wall gives no end value.
- **Unchanged:** the length stays the axis length. Opening distances stay the clear jamb distances along the host axis (to the host's axis ends, not to the face of a wall joined there).
- **Switch:** `toggleDimensionReference`, key `mod+alt+f`, in the Tools menu, and a plan toolbar toggle labelled "Dimensions: clear (wall faces)" / "Dimensions: wall axes" (DE "Maße: lichte Weite (Wandflächen)" / "Maße: Wandachsen").
- **Remembered:** as `temporary-dimension.reference = axis` in the app config's existing `toolOptions`, so no schema change. Faces are the default and store nothing.
- **Law:** 6 new cases with faces, two walls derived from layers and location line; the numpy oracle measures face gaps by projection and crosses both faces of every wall. New select-tool test (layered wall placed by a face, joined room, both modes), command test, and toolbar, key and refresh-scope fixtures. Older value tests choose axes explicitly (`Rig.options`).
- **Cargo:** temporary-dimensions → wall-layout and dispatch-context → temporary-dimensions, in the two manifests and both lock files (`🌎️hub/Cargo.lock`, model `Cargo.lock`).
- **Not done:** components are measured from their placement point, not their faces (a family profile counts as no section). Column tilt is ignored. No face mode in 3D or section, which have no temporary dimensions.
- **Run:** oracle `ok`, lock files and fixture parse, crate sizes (move-storey 3565, dispatch-context 3568, gestures 3234, temporary-dimensions 489 lines). Not run: cargo check and tests, app or browser.

Further files: `🎮️commands/📐️toggle-dimension-reference/{🦀️.rs, 🧪️tests/🔬️unit/🦀️.rs}` (new), `🧵️gestures/📦️packages/🦀️rust/🪞️mirror/🦀️.rs`, `🧵️gestures/⏱️temporary-dimensions/📦️packages/🦀️rust/Cargo.toml`, `📮️dispatch-context/📦️packages/🦀️rust/Cargo.toml`, `🎛️chrome/{🦀️.rs, 🧪️tests/🔬️unit/🦀️.rs}`, `📋️manifest/🦀️.rs`, `🔀️args-bridge/🦀️.rs`, `🖥️play-app/🔄️refresh-scope/🦀️.rs`, `🗣️terminology/🎮️command-and-argument-labels/🦀️.rs`, `🧪️tests/{🔬️unit/🦀️.rs, ⌨️completeness/🦀️.rs, 🎯️refresh-scope/🗂️fixtures/🔣️.json, 🧰️fixture/🏗️model/🦀️.rs}`.

## Fresh read

Independent reading of the diff against `ccy-rows3-base`. No cargo, git, oracle or app run.

- **Checked, no defect found:** face distances (location line and layer offsets, side of the face, skew crossings, sign of a typed move), ends joined into a wall, opening gaps and typed offsets, config-only toggle (no undo row) and its persistence in `toolOptions`, menu, key and plan toolbar wiring, `mod+alt+f` against the completeness list and shell chords, EN/DE labels and notices, callers of the changed signatures, `Cargo.toml` edges and the model and `🌎️hub` lock files (the root `Cargo.lock` holds neither package), no dependency cycle.
- **Fixed:** one docstring typo in `🧵️gestures/🎯️select/🦀️.rs` ("by name.A section").
- **Minor, left:** a column whose neighbours all touch or overlap it gets the note for "nothing to measure to". In faces mode 0 cannot be typed, so a wall cannot be set flush through a dimension.
- **Still unverified:** compilation and tests.
