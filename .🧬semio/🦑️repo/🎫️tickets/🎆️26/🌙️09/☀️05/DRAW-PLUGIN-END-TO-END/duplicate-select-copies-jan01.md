# Duplicate selects the admitted copies

The normal `editSelection` duplicate action is bound to Mod+D and exposed by the selection menu. Its planner produced valid DuplicateLayer mutations but the handler left the originals selected. The layer-list `duplicateLayer` route did the same. In contrast, Duplicate Again and Alt-drag already select their copies. After duplicating with either ordinary route, a subsequent move therefore acted on the original layers.

Both routes now select copied roots using the admitted source-to-target identity assignments. They preserve the original selection order and its primary item, ignore stale/repeated selection IDs, and refuse a malformed duplicate without a root assignment. Only the existing local interaction selection changes; the document remains one mutation batch and one undo boundary.

Production paths, relative to `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any`:

- `✏️editor/🎮️commands/🎛️edit-selection/🦀️.rs`
- `✏️editor/🎮️commands/📋️duplicate-layer/🦀️.rs`
- `✏️editor/🎮️commands/🎛️edit-selection/📋️duplicate/🟦️.ts`

The shared fixture and TS tests under `✏️editor/🎮️commands/🎛️edit-selection/📋️duplicate/🧪️tests/` cover group roots, selection order, stale IDs, duplicates, malformed identity sets, and empty batches. Six Bun tests passed, including an independent SQLite join. The Rust fixture test and the mounted test in `✏️editor/🧪️tests/🔬️unit/🎛️selection-laws/🦀️.rs` exercise both normal entry points and undo/redo; they were added but not run. The Bun oracle validates the TS twin, not the native mounted route.

A separate cross-root issue remains for follow-up: each DuplicateLayer mutation remaps only identities within its own cloned subtree. A copied text layer whose path is another simultaneously duplicated root appears to retain the original path reference. Fixing and testing that behavior requires coordinated cross-root identity planning and independent undo/replay verification; this change does not alter it.
