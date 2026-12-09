# 🔬️ Receiving admission stall (typed-operation publication), 2026-12-08

Read-only analysis. Nothing was built or run. Evidence is the user's trace plus a read of the code.

## 1. Where Ok(false) comes from

Caller: `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs` (~line 236). `with_native_receiving_adaptive_work` returns `Ok(false)`. The wait text is "the original receiving scope was not admitted for this turn". The `have` values are `[receiving_quote.items=64, copy=1 MiB, fuel]`. The quote is not the limit, and fuel is not the limit (about 50M).

`with_native_receiving_adaptive_work` (`⏱️context/🦀️.rs` ~298) has two Ok(false) exits:

| # | Exit | Trace | Condition |
|---|------|-------|-----------|
| A | work == 0 | `adaptive-work-zero` | `adaptive_receiving_work(...)` returns 0 with a positive `source_maximum` (maximum 0 would be an Err WorkLimit) |
| B | `original_receiving_outcome_exact` returns Ok(false) | `adaptive-not-admitted` | see below |

Exit paths of `original_receiving_outcome_exact` (`⏱️context/🛬️owned/🦀️.rs` ~226-262), in order:

1. Decoder admission is not complete. The call admits a step and returns false. This is transient.
2. The return table is absent. The call admits the table and returns false. This is transient.
3. Cancelled or past deadline. Not the case here.
4. `exact && quote` is false, so the `over(remaining)` check is skipped.
   - `adaptive_work` passes `exact=false` and `Some(&mut refused)`. That selects `quote_work_exact` (`work_refusal.is_some()`).
5. `planned?` is None. This is `OriginalReturnScopePlan::quote_mode` (`📬️outcome/🪙️budget/📦️stock/🎟️scope/🦀️.rs:84-109`).
   - The scope is not loaned, so `viable` is false and every `return Ok(viable.then(..))` yields None.
   - `setup.fits(fresh)` is false or `fresh_work < setup_work`.
   - `need.items > free.items`, `need.copy > free.copy`, or `need.work > fresh_work - setup_work`.
   - `ready` is false because `covers(wanted)` fails.
6. `plan.quantum.restricted_by(limit) != plan.quantum` or `plan.quantum_work > fuel`. This runs only when the plan is ready.
7. After the claim is admitted:
   - `!plan.ready` returns false.
   - `grant != plan.quantum || work != plan.quantum_work` returns false. Here `limit` is recomputed after the claim's setup items were posted.

## 2. Top hypothesis: the Source stock is exhausted by earlier claims, and the typed claim needs more work than the leftover

Evidence from the silent trace: `held_items ~2096964`, `held_fuel ~2096951`, `claims 7`.

- The Source stock is 2^21 = 2097152 items and 2097152 work (cf. `Budget::original(.., 2_097_152, ..)`).
- Free stock is therefore about 188 items and about 201 work.
- Unquoted scopes are claimed at `min(half the turn grant, 1<<20)` items and `min(half the fuel, 1<<20)` work (`UNQUOTED_RECEIVING_ITEMS` and `UNQUOTED_RECEIVING_WORK`, `🛬️owned/🦀️.rs:12-18`).
  - With turn grants of about 2^31, each unquoted scope claims exactly 1<<20 items and 1<<20 work. Two of them equal the whole stock.
  - `admit_original_receiving_scope` (`🛬️owned/🦀️.rs:212`, called by the resident birth service `🛬️receiving/🎟️native-turn/🌱️birth/🦀️.rs:225`) claims at that unquoted share for every job born.
  - `quote_mode`'s `exact()` takes `min(quote+control, fresh+have)`. The first claimants therefore take everything available.
- The typed publication claim (loaned=false, reserve=2) needs `quantum_work + 2*control_work` of work, where `control_work = 4 + typed_placement_work`.
  - `typed_placement_work = typed placement copy_bytes + 2` (`🛬️receiving/🎟️work/🦀️.rs:46`). That is far above 4.
- `adaptive_receiving_work` (`🛬️owned/🦀️.rs:55`) uses `control = ORIGINAL_RETURN_SCOPE_CONTROL_WORK = 4` only, and ignores `outcome_work`.
  - The unloaned branch offers `min(max, turn-2c-2, free-2c-2)`, so `quantum_work = free - 10`.
  - The plan then needs `free - 10 + 2*(4 + pw)`, which is more than `fresh_work - setup_work = free - 2` whenever `pw > 0`.
  - `quote_mode` then returns None (exit 5, `need.work > fresh_work-setup_work` or `covers(wanted)` false). `ready` is false, `viable` is false (unloaned), and the result is a silent Ok(false) forever.
  - `source_maximum = free-10 > 0`, so `adaptive_native_receiving_work` never hits the `WorkLimit` Err.
  - `work_refusal` is also not set, because `refused` only comes from `run_scoped_on_caller`, which is never reached.
  - The caller's `Blocked` / `exhausted` escalation (`typed-operation-unit` ~290) therefore never fires.

Two defects combine:

- (a) Source stock is hogged by idle scopes and credits. These are the 7 claims and the roughly 2M held. They are only returned at job close, via the new `narrow_original_scope` and `narrow_original_credit` in `ErasedToolJob::close_step` (`🧰️framework/🔨️modules/🎯️action-bus/🦀️.rs` ~365).
  - Long-lived jobs (panels, Command panel) therefore pin 1M each.
- (b) The adaptive work quote under-prices an unloaned typed claim by `2*pw`, and an infeasible quote is silent Ok(false) instead of a typed `WorkLimit` refusal. That makes (a) a permanent hang rather than a visible error.

What the new `[TRACE]` line should show if this is right:

- `receiving adaptive-not-admitted quote=(.., ~fuel/2)`, `work=` about 190 (tiny), `credit=Some((~190, ~190))`, `refused=None`, `grant=` the phase grant (items about 64+headroom, not 0), `fuel` about 50M.
- `floor=` has only capacity and release (the `quote_floor` of the quote), which is not the blocker.
- `work` is tiny against a `quote.work` of about 25M. That is the signature.
- If instead `adaptive-work-zero` prints with `credit=Some((0, m))` and `m>0`, then `free <= 2c+2 = 10`. That is the same cause, with the stock even more depleted.

## 3. Which change introduced it

I could not isolate this with certainty, because most of the framework is staged against HEAD and I could not build. The ranking is:

1. The `close_step` narrowing and the new `narrow_scope` / `narrow_credit` (peer, 12-07 20:54).
   - These were added to relieve exactly this pinned-stock pathology.
   - They only relieve at close, so the stock is still exhausted by live claims before any close.
   - Their `ErasedToolJob::close_step` call runs before the `inner` check and calls `narrow_original_scope`. That call does `observe_native_scope` and can call `narrow_scope` on a decoder scope that other live jobs of the same Source do not own. It is idempotent, so it is probably benign.
2. A change that enlarged turn grants to about 2^31 items, so that `unquoted_receiving_grant` hits its 1<<20 cap. With the old 64-item interactive grant, an unquoted scope was 32 items and 32 work, and 7 claims were nothing.
   - Look at what feeds `cx.native_scope_quantum()` for births. This is `original_return_scope_quantum(retained_progress, reserved, self.retained, retained_policy)`.
   - The new `reserve_retained_items` in `poll-kernel-turn` (`retained_policy = (grant - held, ..grant)`) keeps `maximum_*` of the grant otherwise, so the policy is not the enlarger.
   - The enlarged grant probably comes from a separate peer change to the birth or ingress `StepBudget`. Check this against the 12-07 02:30 to 12-08 00:20 diff of whoever issues the birth turn budget.
3. Pre-existing latent flaw (b), which this makes fatal.
   - `adaptive_receiving_work` is unchanged in the diff. It was never exercised with a nearly empty Source before.

Ruled out:

- `quote_floor` for retirement receiving applies only to `with_native_retirement_receiving*`.
- The `publication_turn_funds_quote` and `settlement_witness` changes in `mounted-run-and-pump` and `stall-witness-and-unit-advance` only gate or observe. They add no stock.
- The clock stride changes are irrelevant.

## 4. Other hypotheses, lower rank

- H2: exit 7, `grant != plan.quantum`. The claim is admitted (so the scope IS held and the next turn takes the loaned branch), but the post-claim `native_scope_quantum()` is smaller than the quote by the posted setup. This self-heals on the next turn, because `scope_items` becomes 0. It would not persist. A persistent `held` scope with `Ok(false)` would show `credit=Some((x,y))` with a plan that already exists. Confirm with `grant.maximum_items < quote.0.maximum_items` in the trace.
- H3: exit 5 on items or copy, with `fresh.items < 64 + 2*(outcome_items+2) + 2`. Free items are about 188, so this is borderline. It is confirmed if `grant.maximum_items` in the trace is below about 64+2*control (control is typed outcome items+2).
- H4: `reserve_retained_items` leaks the policy. Early `?` between reserve and release in `poll_kernel_turn` skips `release_retained_reserve`, so the policy would persist. The turn would then fail rather than loop quietly, so this is unlikely. The `retained_policy` is also overwritten, not stacked.

## 5. Proposed clean fix

1. Make admission feasibility exact and typed, in `📬️outcome/🪙️budget/📦️stock/🎟️scope/🦀️.rs` `quote_mode`.
   - When a not-yet-loaned (or loaned) claim cannot be funded because `need` exceeds `fresh + existing` and exceeds the Source's total remaining stock, refuse with a `ValueRefusalKind::WorkLimit` or `OwnershipLimit` error. Do not return None. A wait is only legitimate when held stock could return.
   - Apply the same rule to `adaptive_receiving_work`.
2. Fix the pricing in `adaptive_receiving_work` (`🛬️owned/🦀️.rs:55`).
   - Include `outcome_work` (the `placement_work` from `typed_placement_work`) in `control`. The unloaned branch becomes `min(maximum, turn - 2*(c+pw) - 2, free - 2*(c+pw) - 2)`. `adaptive_native_receiving_work` must receive `placement_work`.
   - Then `quantum_work + 2*control_work <= free-2` holds by construction.
   - A zero result with `source_maximum == 0` becomes the intended `WorkLimit` Err.
3. Bound the idle claim. Change `unquoted_receiving_grant` and `unquoted_receiving_work` (`🛬️owned/🦀️.rs:12-33`) and the birth quantum in `admit_original_receiving_scope` (~215) so a single unquoted/birth claim never exceeds a fair share of the Source stock. For example, `min(half the turn, 1<<20, source_remaining / (claims+1))`, or a small constant for resident birth scopes (RESERVED_BODY_ITEMS = 32 items). `source_remaining` comes from `visible_source_remaining`.
   - The birth claim should be sized for its first receiving call, not for 1M items.
4. Return idle scope credit before a stalled admission instead of waiting.
   - On Ok(false) from exit 5 with held claims owned by this Source's idle decoders, call `narrow_original_scope` (and `relieve_original_stock`) for the idle owners. Today only `close_step` and `relieve_original_stock` (items==0) do this.
   - A narrower alternative is to extend `relieve_original_stock` to trigger on stock starvation (`source_remaining.work < needed`), not only `retained_grant().maximum_items == 0`.
5. Make the stall visible. The caller at `typed-operation-unit` ~236 should map `Ok(false)` to a typed fault once `source_remaining` cannot ever cover the quote, not `note_publication_wait` forever.

Order: 2 and 1 first (they turn the silent hang into a clear refusal and make the fix testable). Then 3 (stops the exhaustion). Add the unit test next to `scope` tests: free work 201, `placement_work` 300, `adaptive_receiving_work` must yield a plan that is `ready`.

## 6. How to confirm quickly

Check the existing diagnostic and `retained_axes_text` output on the stalled turn:

- `credit=Some((offered, source_max))` with `offered` below about 300 means H1. Compare `offered` to `typed_placement_work`.
- `hold_text` (the `s0..s3` rows) shows which escrow state holds the roughly 2M items. Expect two rows holding about 1048576 each.
- `source_stock=` in `retained_axes_text` shows about 188/small. `source_total` and `issued` show whether the turn grant is huge.
- If `grant.maximum_items` is below `quote.0.items` (H2 or H3), that is the claim's own setup.
