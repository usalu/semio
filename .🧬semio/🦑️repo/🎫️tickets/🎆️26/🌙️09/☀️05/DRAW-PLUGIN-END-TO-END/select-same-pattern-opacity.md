# Select Same pattern opacity

Select Same Fill, Stroke and Appearance previously compared image patterns only by asset identity. A fully opaque tile and a translucent tile using the same image were therefore selected together. Pattern similarity now compares both asset identity and paint opacity using the existing half-of-one-8-bit-step tolerance. The Rust editor maps omitted opacity to 1.0, so implicit and explicit fully opaque paints match. This operates on fill and authored stroke paint separately and does not change layer opacity or stroke geometry.

Changed production paths:

- `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎛️edit-selection/🎯️select-same/🦀️.rs`
- `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧮️geometry/🎯️similarity/🦀️.rs`
- `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧮️geometry/🎯️similarity/🟦️.ts`

Sibling Rust editor tests and Rust/TS similarity tests use the shared `🧪️tests/🧫️fixtures/🔣️.json` fixture, covering fully opaque, half transparent, near-equal, and transparent patterns for fill, stroke and appearance. At zero tolerance the TS suite checks equality independently with lodash. The new opacity fixture failed before the production change (all four opacities selected), then passed with the full suite: 4 tests and 165 assertions. Command: `repo tools exec --light bun -- test './✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧮️geometry/🎯️similarity/🧪️tests/🔬️unit/🟦️.ts'`. Rust tests were not run because host build capacity remains unavailable. No dependency or lock changes.
