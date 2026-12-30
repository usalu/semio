# Selection stacking

The editor emits a sequential list of frame moves. Bring Forward and Send Backward use the nearest stationary frame on the same layer. Bring to Front and Send to Back preserve selection order at the page edge. The planner uses stationary neighbors and prefix counts for layer steps, with linear planning for page edge moves.

[The shared fixture](../../../../../../../✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🗂️order-selection/🧪️tests/stack-plan.json) covers all four directions, mixed layers, consecutive selections, full-layer selection and empty pages. The SQLite verifier maintains stack positions for each individual move in a table. The focused run exercises the authored Rust planner and agrees with SQLite on 4,108 cases and 8,580 moves, including stacks with 512 frames (`20261228T104810962Z-86625-lt3clr`). Before the planner was added, the dedicated regression run stopped at the missing planner (`20261228T104738169Z-85708-yb8v3m`).

The mounted Rust command test is pending. This change is newer than the sealed proof cut.
