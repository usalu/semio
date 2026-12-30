# Native forms suite, 2026-12-28/29

## State

Last full run (`cargo test --workspace --lib --tests`, forms workspace): 507 passed, 0 failed, 23 test binaries.
Product fixes were checked natively only; none of them was checked in a browser.

`B` = `✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any`
`P` = `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin`

## Product fixes

"User" says whether a person using the app could have hit it.

| Fix | File:line | User |
|---|---|---|
| Browser host lent guest turns depth 64; a form with an "is answered" condition never reopened | `🧰️framework/🔨️modules/🎭️actor/🎟️retained-turn/🟦️.ts:98` | Yes |
| Same depth in the native host's self-issued job grant | `P/🖥️host/🚪️io/🎛️operation/💼️job-funds/🦀️.rs:26` | Yes, native host |
| A depth no turn can grow into now ends the load with a named fault instead of hanging | `P/🪜️maintenance-ladder/🦀️.rs:726`, `P/🧵️instance/🏁️close-maintenance/🪜️maintenance-ladder/🦀️.rs:288` | Not with depth 4096 |
| Block list with a selection, commands or palette group could not be decoded | `🧰️framework/🔨️modules/🖱️ui/🎬️scene/🧬️schema/🧩️block-list/🦀️.rs:33` | Yes, wherever Rust decodes it |
| Try window declared no native pack receiver, so its stored answers and page could not be restored | `B/✏️editor/🎭️modes/📝️blueprint/🪟️windows/▶️try/🎚️config/🦀️.rs:58,113` | Yes, on reload (native restore path) |
| Label-only question CSV was refused with a generic "field" error | `B/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📊️csv/🔖️rfc4180/✳️any/🦀️.rs:80`, `B/✏️editor/🎮️commands/📂️import-form/🧭plan/🦀️.rs:238` | Yes |
| Result ranges were missing from the declared encoding work, so such a form failed to encode | `B/🚪️io/💾️binary/📸️snapshot/📦️pack/📤️projection/🦀️.rs:28` | Yes, scored templates |
| Page conditions claimed memory before a blank question kind could cancel | `B/🚪️io/🪶️sqlite/📸️snapshot/📏️admission/🦀️.rs:78` | No |
| Edit slots silently accepted unknown members | `B/🧬️schema/🔺️diff/🦀️.rs:114` | Only with a foreign or malformed edit |
| Unknown answer view facet was accepted | `B/✏️editor/🎮️commands/🎯️set-try-value/🦀️.rs:396` | No, the UI sends known ones |
| First edit of one extension parameter dropped the other authored parameters | `B/✏️editor/🎮️commands/🎯️set-try-value/🦀️.rs:502` | Yes |
| Answers to removed questions did not count toward the inline result budget | `B/✏️editor/🎭️modes/📨️responses/🪟️windows/📊️results/🦀️.rs:66` | Yes, slow render on large sets |
| Table view hid answers to removed questions (small result sets only; large sets still do) | `B/✏️editor/🎭️modes/📨️responses/🪟️windows/📊️results/🦀️.rs:382` | Yes |
| New yes/no question was seeded "Boolean", which has no German translation | `B/✏️editor/❓️questions/🦀️.rs:273`, `B/✏️editor/❓️questions/🟦️.ts:181` | Yes |
| Viewer `setContributions` did not declare its argument as required | `B/👁️viewer/🦀️.rs:163` | No, host only |
| Mutation catalog lacked page condition and form setting | `B/🔮️oracles/🔣️.json:282` | No |
| Onboarding example had an empty image source that table export could not keep | `B/🖼️assets/🌱️onboarding/🗣️.dsl.semio:10` | Barely |

## Open

- A number field press that only commits, with no frame before it, never settled in the fixture on a freshly opened app. Not established whether the runtime or the fixture causes it. `a_history_edit_of_a_scrubbed_value_replays_downstream_and_overwrites` now sends the edited presses as two frames, like the original run.
- After a depth shortfall the retained owners stay allocated until the instance closes, and closing needs the same depth.
- A question table with `id` and `stepId` columns and `a|b` option lists is read as a definition table, whose option cells are JSON.
- `try_window` ownership law runs on a 64 MB stack; it overflowed 8 MB in a debug build.

## Test-side changes worth a second look

- Expected values changed where product behaviour had moved on: no inverse for a refused or unchanged mutation, 1 MiB + 64 KiB answer wire, 131,072 byte chunked answer ceiling, skipped text for an unavailable question kind, note drawn as a container, reset publishing several configuration mutations.
- Fixture paths, UI arenas, map retirement and current signatures were adapted throughout.

## 🧮️ Later run: WorkLimit in edit transactions

- Product fix: `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs` (`receiving_quote`): the publication receiving step quoted the whole remaining release grant, so its retained row held the whole Source release stock and nothing else could retire. It now quotes half.
- Trigger: the settlement fixture (`🏗️registered-app-construction-and-typed-operation-settlement/🦀️.rs:368`) now lends each turn the whole event stock (changed by another worker, left in place).
- Open: whether a browser host can reach the same state is not verified; the other adaptive quote callers (child group, manifest metadata) were not reviewed; only the forms suite ran against this framework change.
- Result: 509 passed, 0 failed, 23 binaries.
