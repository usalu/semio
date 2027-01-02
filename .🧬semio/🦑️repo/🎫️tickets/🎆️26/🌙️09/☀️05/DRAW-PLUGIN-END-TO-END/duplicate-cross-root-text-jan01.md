# Duplicate text with a separately selected guide

When text and its path/shape guide are selected as separate sibling roots, each DuplicateLayer event carries only its own exact subtree identity census. The copied text therefore retained its binding to the original guide. `editSelection` duplicate, Duplicate Again and Alt-drag all share this planner.

The planner now admits all original DuplicateLayer events first and appends existing ReplaceTextPath events for copied text whose valid path/shape guide was copied by a different selected root. The copied text ID, guide ID, start offset and side are preserved. Same-subtree references continue to be handled by the clone; uncopied or non-geometry references remain unchanged. The selection helper ignores these trailing field edits and still selects the new root IDs. No authored schema, mutation wire or version changed: all steps remain in the existing one-batch emission. Temporary identity lookup and result vectors are allocated through the existing NativeEncodeControl and traversal checks cancellation.

Production paths relative to `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any`:

- `✏️editor/🎮️commands/🎛️edit-selection/🦀️.rs`
- `✏️editor/🎮️commands/🎛️edit-selection/📋️duplicate/🟦️.ts`

The shared fixture `✏️editor/🎮️commands/🎛️edit-selection/📋️duplicate/🧪️tests/🧫️fixtures/cross-root.json` covers separate roots in either stack order, a nested text, external guides, same-subtree links and non-geometry targets. The two Bun suites passed nine tests / 42 assertions. Their independent SQLite oracle verifies mapping, batch rollback and replay. A Rust fixture test plans, applies, inverses in reverse order, and replays the real mutations; a mounted selection-law test exercises duplicate plus undo/redo. Those Rust tests and a native build were not run.

Cross-root Boolean operand references remain unresolved. DuplicateLayer still remaps only within its own subtree, and there is no equivalent existing Boolean operand replacement mutation. Valid group mask sources belong to their own group and are handled by the subtree clone. A future general fix needs a shared multi-root identity transaction or an explicit operand mutation with independently verified admission, inverse, redo and replay.
