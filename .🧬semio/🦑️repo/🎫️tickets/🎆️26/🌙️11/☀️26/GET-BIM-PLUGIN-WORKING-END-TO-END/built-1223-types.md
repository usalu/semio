# 🗐️ Duplicate type and editable material colour

Nothing was compiled or run. No schema, mutation or Cargo change.

## Behaviour
- `duplicateSelection` takes optional `ids`. A type among the ids, else (no element selected) the library selection, is duplicated: `create-*-type` for wall, slab, ceiling, roof, column, beam, curtain wall, window and door, plus its property sets and classifications, in one emit (one undo step); copies are selected. Name `{name} copy` / `{name} Kopie`, then `... 2`.
- Reached by Ctrl/Cmd+D, the properties panel action row "Duplicate type" and the library row menu.
- Material field `color`: a colour input (`#rrggbb`, sRGB) stored as linear RGB through `set-material`; anything else is `bim.set.value-invalid`.

## Files (under the BIM `✳️any` subset, `✏️editor/`)
- New: `🧩️entities/🗐️type-copies/🦀️.rs`; `🎮️commands/📋️clipboard-actions/🧪️tests/{🔬️unit/🦀️.rs,🧫️fixtures/🔣️.json}`; `🎮️commands/🩹️set-field/🧪️tests/{🧫️fixtures/🎨️colors.json,🎨️colors/🟦️.ts}`
- Changed: `🧩️entities/{🦀️.rs,🔤️field-codecs/🦀️.rs,🧮️field-tables/🦀️.rs}`; `🎮️commands/📋️clipboard-actions/🦀️.rs`; `📌️panels/{🔍️properties,🛍️library}/🦀️.rs`; `🗣️terminology/{🏠️model-and-window-labels,🎮️command-and-argument-labels}/🦀️.rs`; `📋️manifest/🦀️.rs`; `🔀️args-bridge/🦀️.rs`; `🧪️tests/🔬️unit/🦀️.rs`; `🎮️commands/🩹️set-field/🧪️tests/🔬️unit/🦀️.rs`; `📌️panels/🪑️families/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/🦀️.rs` (mounts the new test)

## Untested / open
- Compilation, the two new Rust tests and the three.js `bun` test (not registered with a test target).
- No test renders the new properties row or library menu.
- Crate sizes by a local estimate (path-mounted non-test files): `🧩️entities` 255,907 of 262,144; `✏️editor` 279,674, above the limit before this change (277,666 at first measure, about 100 bytes of it mine).
