# Refreshed-Turn Stock Audit

**Question.** Can `OriginalJobFixtureCaller::refreshed_turn` refuse (panic) when the caller's remaining stock has fewer copy bytes than the per-turn grant? The goal was to make a drained fixture stock fail loudly, instead of looking like an encoder that is "not ready" (the cause of the four `post-turn-relay` `original_unit_flow` failures).

**Method.** A static read of every call site of `refreshed_turn` / `refreshed_turn_with_decoder`: 68 files and about 336 lines, without compiling.

## Result

| Verdict | Files |
|---|---|
| Safe (stock far above grant × loop bound) | 1 |
| Risky (grant equals the whole stock, e.g. `..stock`) | 11, of which 7 are workspace tests and 4 are old ticket scripts |
| Unclear (values come from JSON fixtures or helpers) | 56 |

The risky workspace tests:
- `🧰️framework/🔨️modules/🧵️job/⏱️context/🧪️tests/📊️native-progress/🦀️.rs`
- `🧰️framework/🔨️modules/🧵️job/⏱️context/🎟️source/🏠️native/🧪️tests/🦀️.rs`
- `🧰️framework/🔨️modules/🧵️job/⏱️context/📦️return/🎟️place/🧪️tests/🦀️.rs`
- `🧰️framework/🔨️modules/🧵️job/🛬️receiving/🎟️native-turn/🧪️tests/birth-chain.rs`
- `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/📐️tessellate/🧪️tests/🦀️.rs`
- `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🧮️math/🧪️tests/🔬️extension-guest-standalone/🦀️.rs`
- `✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/🔌️jack/🔨️modules/🏠️host/🧪️tests/🔬️unit/🦀️.rs`

## Decision

The refusal is reverted. Many tests rely on `refreshed_turn` handing out whatever is left of the stock. The Source encoder's `Ok(false)` is the correct answer for a kernel that reissues grants, and each test's `assert!(ready)` already fails loudly. The real defect was only the post-turn-relay tests' stock: a hand-picked total that the encode loop drained. That stock is now sized from `FIXTURE_TURN_BOUND`, the test's maximum slice count, times the per-turn grant, plus the birth copy bytes.
