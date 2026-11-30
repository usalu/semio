# Minimal case: `publication_hash_fixed_header_clear_has_no_payload_copy` (2026-11-29, reading only)

Law: `[E]🎮️commands/📥️import-image/🧵️publication/🎟️close/🧪️tests/🦀️.rs:25` asserts that a close turn denied its grant (`RetainedCloneGrant::default()`, items 0, depth 0) keeps `cursor.value`, and returns `BudgetExhausted`.

## Calls the law makes
1. `AuthoringWallet::new(grant, 2)` then `wallet.run_invoked(grant, 1, |effect| ...)` (`🌱️value/🎟️control/🧬️contract/🎟️authoring/🦀️.rs:112` -> `run_with`:113+).
2. Inside, `cursor.close_into(body, effect, reply)` = the `native_retirement_reply!` macro (`🌱️value/♻️retirement/🦀️.rs:232-237`): checks `effect.invocation()`, then calls `PublicationHashRetirement::close_step(body, effect)`.
3. `close_step` (`📥️import-image/🧵️publication/🦀️.rs:82-102`): refuses with `BudgetExhausted` only if `effect.grant().maximum_items == 0 || maximum_depth == 0`, then `record_retirement_work`, then `self.value = None`.

## Why the denied turn takes the value (the mechanism)
`run_with` opens the effect with `invocation_extent(grant, work)` (authoring:29-33): `maximum_items = grant.maximum_items.max(1)`, `maximum_depth = grant.maximum_depth.max(handoff.depth)` with `transfer_reply_demand().depth = 1`, and runs the closure through `invoke_original(effect, None, operation)`. With `narrow = None` the closure sees the WIDENED effect (items >= 1, depth >= 1), so the cursor's zero-grant check can never fire under `run_invoked`. The doc of `invocation_extent` says "the operation itself still sees only the caller's own extent", which `invoke_original(.., None, ..)` does not do; passing `Some((grant, maximum_work))` would.

## History (git, read-only)
- `invoke_original(effect, None, ...)` and the `narrow` parameter were introduced together in commit 8fdb3e10b975 (11-10 01:12); `git log -S` finds no other commit adding or removing either. `invocation_extent`'s `let widened` line is byte-identical at 5db034ffe534 (11-20), a6e34dbae6f4 (11-23) and 5176def11ec0 (11-28). `native_retirement_reply!` is unchanged except for new uses (3b15468f9012, 11-24). `AuthoringWallet` gained a shared scope in a6e34dbae6f4 (11-23: "one wallet is one resident Work owner") but `run_with` already passed `None` before. The cursor file changed on 11-29 (a3fa1c8d2c77) only in an unrelated image publication arm.
- No ticket log shows this law green after 11-10: the only logs that name it are red (`g28-sm1-r1-a1.txt`); the test and cursor are unchanged since 11-20.

Verdict: the law's premise (a zero grant through `run_invoked` is denied) has not held since 11-10 by the framework's own code, so this is either an old regression of 8fdb3e10b975 (the wallet no longer narrows the invoked operation, contradicting the `invocation_extent` doc) or a premise outdated by design. I cannot tell which from the tree; deciding needs the author of 8fdb3e10b975. It is NOT a change from the last hours.

## Does the same change explain the other failures? No (on paper)
- Export `Work` close never terminal, and the returned-read drain: both laws drive `caller.turn(grant, ...)` / `effect_turn` (`OriginalRetirementPump`), not `AuthoringWallet::run_invoked`; they see the grant they pass, not a widened one. A widening of 1 item / 1 depth could only make steps easier to fund, never harder, so it cannot explain a close that stops being funded.
- `drawing_compressed_png_original_funding`: `physical_close` (`🧵️write/🦀️.rs:18+`) uses `OriginalRetirementPump` and `ControlledRetirement::step`: same conclusion.
- So the minimal case is a separate, older issue (wallet widening). The only shared ground with the export laws is the retirement stack (`ControlledRetirement`, `box_close_step`, store lease return), where the uncommitted/recent edits are: cold-bytes quotes in `♻️retirement/🦀️.rs` (3b15468f9012 and a3fa1c8d2c77) and the `step_original` reformat. None of them was shown to change a funding decision.
