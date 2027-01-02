# Copy Style uses the first selected source

The mounted `copyStyle` command records style in the addressed window transient and has a `mod+alt+c` binding. The command promises the first selected source, but `selected_drawing_layers` enumerated document tree order. For the shared fixture selection `[plain, source]`, it therefore copied the earlier tree layer `source` instead of `plain`; a missing first ID after a concurrent change could likewise produce a later tree-order source.

The Rust command now ranks the first occurrence of each selected ID and chooses the earliest still-present layer while visiting the selected tree once. The TypeScript style-transfer twin implements the same selection. An all-missing or empty selection keeps the existing copy-source fault; copying still changes no document/history and stays in the addressed window transient.

Production paths relative to `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any`:

- `✏️editor/🎮️commands/📋️copy-style/🦀️.rs`
- `✏️editor/🎮️commands/🖌️style-transfer/🟦️.ts`

Shared fixture and tests are under `✏️editor/🎮️commands/🖌️style-transfer/🧪️tests/`. The cases cover reversed selection order, nested source, missing IDs, duplicates, and empty selection. The Rust test exercises both the source selector and the actual CopyStyle handler and its transient clipboard; it was not run. The Bun suite passed 15 tests, including a SQLite reference query ordered by selection position. This oracle verifies the TypeScript twin; it does not execute Rust or a mounted UI.
