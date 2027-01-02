# Select Same painted strokes

The Draw editor previously projected every stroke to `(fallback color, width)` when computing Select Same Stroke and Select Same Appearance. Consequently two different gradient or pattern strokes with the same fallback color were selected together, while identical authored paints with different fallback colors were missed.

The Rust editor now projects the actual stroke paint using the same paint-comparison rules as fills, falling back to the stroke color only for a solid stroke without an authored paint. The Rust and TypeScript similarity models represent a stroke as paint plus width. Stroke-width selection remains independent of paint; pattern comparison also checks opacity (see `select-same-pattern-opacity.md`), and gradient comparisons continue to compare kind and stops rather than geometry.

Changed production paths:

- `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎛️edit-selection/🎯️select-same/🦀️.rs`
- `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧮️geometry/🎯️similarity/🦀️.rs`
- `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧮️geometry/🎯️similarity/🟦️.ts`

Tests and shared neutral input: sibling `🧪️tests/🔬️unit/🦀️.rs` under the editor selection command; sibling `🧪️tests/🔬️unit/🦀️.rs`, `🧪️tests/🔬️unit/🟦️.ts` and `🧪️tests/🧫️fixtures/🔣️.json` under the similarity module. The fixture checks equal/different gradients and patterns, width and appearance; lodash independently checks exact paint comparisons. The document-level Rust test checks authored patterns against different fallback colors and solids.

Test-first evidence: the Bun similarity test failed against the old color-only contract after changing the shared fixture; after implementing the paint contract it passed 3 tests and 144 assertions, including the lodash oracle. Command: `repo tools exec --light bun -- test './✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧮️geometry/🎯️similarity/🧪️tests/🔬️unit/🟦️.ts'`. Rust tests were not run because host build capacity remains unavailable; they must be included in the eventual native check. No runtime dependency or lockfile changes.
