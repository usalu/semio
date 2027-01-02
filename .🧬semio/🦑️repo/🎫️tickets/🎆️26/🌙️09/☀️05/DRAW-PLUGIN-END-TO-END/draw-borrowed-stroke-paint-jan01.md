# Borrowed stroke paint

The neutral vector stroke head now carries the authored paint descriptor, borrowing pattern asset keys in Rust, and indexed stroke stops are exposed separately from fill stops. Draw implements the same projection in Rust and TypeScript. Existing color, width, cap, join and dashes are preserved. Layout composition rejects explicitly painted strokes at its full-paint guard. STEP accepts a solid paint color and refuses patterns and gradients using its existing accurate error categories, before mutating traversal state.

The shared conic and pattern fixtures exercise both language adapters, including gradient stops and zero retained allocation in the Rust read. The existing external oracle validates the TypeScript projection. The Bun regression failed before implementation (run 20270101T055937595Z-29029-bduvua) and passed afterward (20270101T060027937Z-91588-1vw65v). Rust compilation was not run under the requested no-heavy-build constraint. The repository typecheck did not complete after more than one minute and was stopped.

Production paths:

- `🧰️framework/🔨️modules/🚪️io/🔌️ports/🧩️admission/🧵️vector/🦀️.rs`
- `🧰️framework/🔨️modules/🚪️io/🔌️ports/🧩️admission/🧵️vector/🟦️.ts`
- `🧰️framework/🔨️modules/🚪️io/🔌️ports/🧩️admission/🧵️vector/🔣️.json`
- `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧵️vector/🦀️.rs`
- `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧵️vector/🟦️.ts`
- `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🎬️scene/🧵️drawing/🖼️composition/🦀️.rs`
- `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🎬️scene/🧵️drawing/🖼️composition/🟦️.ts`
- `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🔀️interchange/📐️step/🖍️background/🦀️.rs`

Tests: `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧵️vector/🧪️tests.rs` and `🧪️tests.ts`.


## Edge-case audit

The shared neutral fixture now covers solid, linear, radial, conic and pattern stroke paints with independent indexed fill and stroke stops. Rust and TypeScript tests cover missing stroke, missing paint, out-of-range stops, and preserved fill stops; Rust also checks that the pattern key is the original borrowed field. TypeScript additionally checks a null fill with a conic stroke. The adapter helper now explicitly accepts the nullable fill permitted by the Draw schema. The expanded Bun test passed in run 20270101T060644543Z-82038-t9470s. Rust tests remain uncompiled under the no-heavy-build constraint, so native type and lifetime verification remains outstanding.

Additional changed fixture: `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧵️vector/🧪️.json`.
