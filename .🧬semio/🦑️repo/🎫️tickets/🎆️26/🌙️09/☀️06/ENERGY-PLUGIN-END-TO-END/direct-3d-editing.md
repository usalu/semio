# Direct editing in the 3D model window

Status: code written, **nothing compiled and no test run**. A build pause was in force while the work was done.
`rustfmt` parsed the new and touched Rust files; that checks syntax only.

## Paths

`A` = `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any`,
`W` = `A/✏️editor/🎭️modes/✏️edit/🪟️windows/🧊️model`.

## What was built

Gestures use the framework's engagement pointer (`worldPointerDown/Move/Up` on a working plane), engagement preview,
window transient and utilities. No host or renderer code changed.

| Utility (key) | Behaviour |
| --- | --- |
| Select and move (`v`) | Drag a selected zone, wall or window to move it; drag a footprint corner or window corner to reshape. |
| Draw zone (`z`) | Click corners and close on the first one (or Enter), or drag a rectangle. Live prism preview. Height 3 m until `set-draw-height`. |
| Draw window (`w`) | Click a wall to select it, then drag a rectangle on it. |

`escape` cancels (`gesture-cancel`), `enter` finishes (`gesture-commit`). A finished gesture is one mutation batch.

Typed twins (artifact commands): `draw-zone`, `add-window`, `set-window-ratio`, `move-selection`, `move-corner`,
`match-zones`. Window actions: `gesture-point`, `set-draw-height`.

Rules:

- Sideways corner drags move the zone's whole vertical edge, vertical ones the whole level, so faces stay flat.
- A wall is pushed along its normal; a floor or roof dragged sideways moves the zone (vertical moves only typed).
- Refused with an English or German message: non-planar, self-crossing or inside-out faces, too small shapes, windows
  outside their wall or overlapping, overlapping zones.
- `set-window-ratio` replaces the windows of the addressed walls with one window each.
- `match-zones` pairs coincident faces, splits partly covered rectangles, grounds floors at z <= 0, and reports how many
  adjacencies it could not pair (non-rectangular partial overlaps, windows on the shared part).
- Editing geometry dissolves interzone pairs that no longer coincide. Zone volume scales with the enclosed volume.
- A zone drawn into a model without an opaque construction also creates a default material and construction.
- Snapping: zone corners, zone edges, the previous point's axes, 0.1 m grid (windows: wall and window edges, 0.05 m).
  Ctrl or Cmd switches it off in the draw tools.

## Files

Added:

- `W/🧵️gestures/` (`🦀️.rs`, `📐️geometry`, `🏗️building`, `🛠️plan`, `🖱️session`, `🧫️fixtures/🔣️.json`,
  `🧪️tests/🔬️unit/🦀️.rs`, `🧪️tests/🔮️oracle/🟦️.ts`)
- `W/🫧️transient/🦀️.rs`, `W/🪛️utilities/🦀️.rs`, `W/🎬️actions/🦀️.rs` (their `📌️.empty.md` removed)
- `A/✏️editor/🧵️gesture-reduce/🦀️.rs`
- `A/✏️editor/🧪️tests/🔬️unit/✏️direct-editing-laws/🦀️.rs`

Changed:

- `W/🦀️.rs`, `W/🧪️tests/🔬️unit/🦀️.rs`
- `A/✏️editor/🎭️modes/✏️edit/🦀️.rs` and its `📦️packages/🦀️rust/Cargo.toml` (adds `semio-framework-value-derive`)
- Shared with other agents, only new lines added: `A/✏️editor/🎮️commands/🦀️.rs`,
  `A/✏️editor/🧮️reduce-and-helpers/🦀️.rs`, `A/✏️editor/🦀️.rs`, `A/✏️editor/🖥️editor-impl/🦀️.rs`,
  `A/✏️editor/📚️examples-and-manifest/🦀️.rs`, `A/✏️editor/🎛️retained-commands/🦀️.rs` and `🧬️original/🦀️.rs`,
  `A/✏️editor/🧪️tests/🔬️unit/🦀️.rs` and `🧰️definition-and-vocabulary-laws/🦀️.rs`

## Still to run

1. Lock file. The check of the untouched tree before these edits failed with `cannot update the lock file
   A/../../../Cargo.lock because --locked was passed` (energy `🗿️artifacts/🔋️model/Cargo.lock`). The new dependency
   needs it too. `repo dependencies lock --scope <owner>` or `repo cargo ... -- update --workspace --offline`.
2. `repo cargo --store=shared --configuration=prototype -- check --manifest-path "A/✏️editor/📦️packages/🦀️rust/Cargo.toml" -p semio-s-artifact-energy-model-editor --tests --jobs 4`
3. `repo cargo --store=shared --configuration=prototype -- test --manifest-path "A/✏️editor/🎭️modes/✏️edit/📦️packages/🦀️rust/Cargo.toml" -p semio-s-artifact-energy-model-editor-edit --jobs 4 -- windows::model`
4. `repo cargo ... test ... -p semio-s-artifact-energy-model-editor --jobs 4 -- finished_gesture retained_roster publication_lane every_declared`
5. `repo test-file --language en -- "W/🧵️gestures/🧪️tests/🔮️oracle/🟦️.ts"` (only a dry run was done: it routes the file).
6. Regenerate the energy plugin descriptor (`describe`) and rebuild the React playground; new commands, actions and
   utilities are not in the committed descriptor.

## Not verified

- Compilation, every Rust and TypeScript test, and all browser behaviour.
- That the host sends `worldPointer*` for a selection-engaged plane on a wall (read in `World3dHost`, not run).
- That the window transient and the utility rail work for this window (patterned on BIM, block and CAD).
- That a batch with a default construction passes store admission.
- Preview cost per pointer move on large models: every move reads the whole building.
- Commands dispatched without a view (headless) name new elements in English and answer refusals in both languages.
- Corner drags of a face find only corners at its lowest level; sloped roofs are only partly covered.
