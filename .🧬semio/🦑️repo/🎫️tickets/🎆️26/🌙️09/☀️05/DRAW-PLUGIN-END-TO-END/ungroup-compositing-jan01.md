# Ungroup preserves authored group compositing

The native edit-selection dispatch calls `ungroup::plan` (edit-selection/🦀️.rs:198). The plan promoted children and deleted the selected group after checking only isolation, opacity and blend. Scene preparation reads group masks and applies effects, so deleting a mask, nonzero blur or shadow silently changed the image. Both command implementations now refuse these cases atomically with the existing `drawing.group.compositing` fault. An empty facet and zero blur remain allowed.

The shared ungroup fixture adds mask, blur, shadow, and zero-blur cases; the existing Rust and TypeScript tests consume it. Before the fix the TypeScript test failed on the masked group. After the fix, the edit-selection Bun suite passed 10 tests / 628 assertions. `ungroup-compositing-oracle.ts` uses Sharp independently to show different pixels for the opaque mask fixture versus promotion and checks the actual TypeScript command refusal; it passed. The native Rust test was not run because this task excludes heavy builds.

Production paths, relative to `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any`:

- `✏️editor/🎮️commands/🎛️edit-selection/🧩️ungroup/🦀️.rs`
- `✏️editor/🎮️commands/🎛️edit-selection/🧩️ungroup/🟦️.ts`
- `✏️editor/🎮️commands/🎛️edit-selection/🧩️ungroup/🧪️tests/🧫️fixtures/🔣️.json`

This guard retains group-level effects instead of attempting to distribute them across children. No native build or mounted UI run was performed.
