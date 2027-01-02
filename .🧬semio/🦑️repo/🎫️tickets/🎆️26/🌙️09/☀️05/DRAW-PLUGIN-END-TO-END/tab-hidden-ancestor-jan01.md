# Tab selection after a parent becomes unavailable

The mounted `gestureNext` / `gesturePrevious` commands call `edit_selection::panel::stepped`. It found the selected layer parent and filtered only direct siblings. If a selected child remained selected when its group or a higher ancestor was locked or hidden, Tab selected an unavailable sibling. The layer flag commands do not themselves replace the selection.

`stepped` now follows the existing ancestor chain through each actual group; if any ancestor is hidden, locked or absent, Tab starts again at the visible, unlocked top-level stack. Normal sibling traversal is unchanged, and the fallback neither mutates the document nor fabricates a history entry.

Changed paths under `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any`:

- `✏️editor/🎮️commands/🎛️edit-selection/🎚️panel/🦀️.rs`
- `✏️editor/🎮️commands/🎛️edit-selection/🎚️panel/🧪️tests/🔬️unit/🦀️.rs`
- `✏️editor/🎮️commands/🎛️edit-selection/🎚️panel/🧪️tests/🧫️fixtures/🔣️.json`
- `✏️editor/🧪️tests/🔬️unit/🎛️selection-laws/🦀️.rs`

The shared fixture covers forward and backward traversal for locked and hidden groups plus nested blocked ancestors. The SQLite recursive-query oracle `tab-blocked-ancestor-oracle.ts` reproduces the old inaccessible-sibling outcome and passes six expected fallbacks. A mounted Draw test selects a child, locks or hides its group, invokes GestureNext, and asserts selection of the top editable layer and an unchanged document. The Rust tests and mounted test were not run: repo capacity withheld two lightweight rustfmt requests, which were cancelled. The SQLite oracle is an independent reference, not execution of the Rust command.
