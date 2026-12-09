# Close `step:no-items` gate: where the items axis goes to zero (Dec 07)

## Status
Root cause NOT yet proven. No behavioural fix landed. A discriminating diagnostic landed so one more run names the zero layer.

## Evidence from claude-diag-close-dec07.log
- The pre-close turn grants shrink on items only: 31100 -> 30165 -> ... items at turn start while copy stays ~31.8M. At closing=1 the grant is `items 0` with copy 30,467,088 / capacity 32,621,385 / release 27,505,152, identical on 9 consecutive turns (zero spend), then a successor stock lifts copy to 31,885,509 and gives about 7 gate=none progress turns, then items are 0 again for 9 turns (twice: successor stocks 3 and 4).
- So every fresh stock funds roughly 7 close turns of items (about 9k items per turn) and then runs dry on items alone, while every byte axis stays large.
- The byte magnitudes (30 MB) are Source-sized, not the 1 MiB mounted policy, so the zero is seen on a context whose bytes are not narrowed by the mounted loan.

## Where the grant is built (read from source)
`StepContext::retained_grant` (framework/modules/job/context) = min(turn remaining = issued grant min policy slice, Source total remaining min Source stock). Source stock = raw (granted - spent) minus escrow holds (`held_items`; each claim holds 2 items, redemptions release them). Mounted close admits only if items > 0 (`MountedOwnerTurnV1::admit`, `mounted:admit-no-items` would fire otherwise), so items are positive when the batch starts. `original_lifecycle_grant` caps the quoted grant at 1 item; the nested `with_retained_loan` ceiling carries `min(cx items, loan items)`. `advance_close_batch` loops up to 64 units sharing one item budget, so earlier units in a turn consume items that later units (the worker pump) then miss.

## Candidate layers (not yet separated)
1. Source stock items exhausted by close itself (about 9k items per turn); the only fix is a stock-short signal (typed refusal / succession), which the host contract has no wire for (see claude-close-cleanup-stock-dec07.md).
2. Escrow holds (`held_items` 22k-37k of raw 26k-64k before close) still held by retiring typed operations, so `remaining = raw - held` is 0 while raw is not.
3. The mounted batch item budget (64) consumed by earlier units of the same turn.

## Change landed (diagnostic only)
- `framework/modules/job/context/🦀️.rs`: `StepContext::retained_axes_text()` prints items/copy/capacity/release for `issued`, `policy`, `source_total`, `source_stock` plus `posted_items` and `reserved_items`.
- `framework/modules/job/worker/worker-job-session/🦀️.rs`: `step:no-items` now uses `note_silent_gate_detail` with that text, so the `[TRACE] reactor more-work` line names which layer is 0.
- Test: `the_axes_text_names_the_layer_that_zeroes_the_items_axis` in `framework/modules/job/budget/tests/budget/🦀️.rs` (job crate, `--features testkit --test original-core-budget`).

## Next step (one rebuild)
Run the close scenario again and `grep -a "step:no-items"`: `source_stock=0/...` with `source_total>0` means layer 2 (release holds at close), `policy=0/...` means layer 3, `issued=0` means the turn issuance, all of `source_total`, `source_stock` zero with `posted_items` near the stock means layer 1 (needs the typed stock-short outcome).

## Layer 2 (escrow holds)

Status: analysed from the log and source, hold mechanism located, NO code change landed (root cause not proven; a blind fix would be a guess). No build or test was run.

### Log facts (claude-diag-close-dec07.log)
- All `held_items` evidence (30 lines, last at line 15383) is BEFORE close (first `closing=1` at line 15843). No claims line exists during `closing=1`; the log cannot show holds during close. The diagnostic `retained_axes_text` was not in that build (no `source_stock=` in any `step:no-items` line), so layer 2 is unconfirmed directly.
- Pre-close: raw items 63.8k, held 37154 (4 claims, table states 2 = live, `acknowledged 0b0`), remaining 26.6k, stable across ~15 turns. Earlier cycle: raw 26.4k, held 22.4k, remaining 3.9k. So holds are about 58 percent of raw and constant while only the 26.6k remainder is spendable.
- `typed-operation slots live=0/64` at lines 15813/15825: the typed operations are retired before the first no-items turn, yet the holds are not shown to be released.
- Arithmetic fits layer 2: close spends about 9k items per turn from raw; remaining = raw - held reaches 0 once raw falls to 37154 (about 3 turns), then `maximum_items: 0` until the successor stock lifts raw (lines 11869, 16066, 16211), then about 7 turns of progress and 0 again.

### Where the holds are created and released
- Creation: `OriginalReturnBudget::claim_stock`/`admit_scope` (framework/modules/job/outcome/budget/stock, scope/) holds the quoted scope quantum (thousands of items, not the 2 items of a control claim in budget/book `claim_inner`). `remaining() = raw - held` (budget/🦀️.rs `snapshot().remaining()`).
- Custody: when a typed tool job is built, `cx.adopt_original_credit(())` moves the scope credit into `ErasedToolJob.credit` (plugin declaration job request construction, `finish_tool`; `attach_credit` in framework/modules/action-bus/🦀️.rs).
- Release: only `ErasedToolJob::close_step` settles it (`cx.settle_original_credit`), and only AFTER the inner job is closed, the inner box is dropped (`drop(self.inner.take())`) and a further close poll runs. `settle_credit` itself is one shot (settle_stock with unused = held - redeemed, then acknowledge), so the unused hold could be released at any time; the code orders it last.
- Also `close_step` of the Source budget refuses progress while `held_items != 0 || claims != 0` (budget/🦀️.rs line 51), so the Source cannot retire before every credit is settled.

### Likely root cause (hypothesis, to be confirmed by one run of the new diagnostic)
During editor close every tool job spends Source items to close its inner job while its whole unused scope hold (about 9k items per job) stays locked until the very end of that job's own close. The items needed to finish closing are therefore pinned inside credits that can only be released by closing. Fix direction: settle (release the unused part of) the credit at the start of `ErasedToolJob::close_step`, i.e. before the inner close consumes items, if the credit is not needed to fund the inner retirement (verify against `retirement_required` / `scope_requires_retirement` semantics: if it is, release only `held - redeemed - retirement need`).
- Test shape (red before, green after), job crate budget tests (stock/🦀️.rs pattern at lines 88-95): admit a scope with a large item quantum, `CreditedOutput::adopt`, spend raw down to the held amount, assert `remaining().items == 0` with held > 0 (red: the closing job cannot get items), then run the new early release and assert `held_items == 0` and `remaining().items > 0`.

### Verification still needed (one run, no code change)
Run the close scenario with the already landed `retained_axes_text` and `grep -a step:no-items`: `source_stock=0/...` with `source_total>0` confirms this layer; then implement the early credit release above.

### Changed files
- claude-close-items-slice-dec07.md (this section only). No source changes.

## Layer 2 fix

### Design decision
- The adopted scope credit does NOT fund the payload retirement from its unspent items: after `finish_scope` the consumed payload is already in `redeemed`; nothing spends the credit afterwards (`scope_remaining`/`stock_remaining` are read-only, retirement is paid from fresh Source stock via `native_retirement_quote`). `settle_credit` finally releases `held - redeemed` entirely, so items, copy bytes and work of the unspent part were pinned only by ordering.
- `retirement_required` only forbids releasing physical capacity/release bytes early (`finish_scope`: `release_unused && !retirement_required`). The narrowing therefore keeps capacity and release bytes as they are and returns items, copy bytes and work to Source stock at once.
- `settle_credit` is one shot for the whole credit, so a new idempotent operation `CreditedOutput::narrow_credit` was added (cumulative `settle_stock(redeemed, unused)`; the later `settle_credit` still settles the remainder).

### Changes
- framework/modules/job/outcome/budget/stock/scope/rs: `CreditedOutput::narrow_credit`.
- framework/modules/job/context/owned/rs: `StepContext::narrow_original_credit`.
- framework/modules/action-bus/rs: `ErasedToolJob::close_step` narrows its credit first on every close step (idempotent), before the inner close spends items.
- framework/modules/job/outcome/budget/stock/rs: test `closing_credit_returns_unspent_items_to_source_stock_while_retirement_keeps_its_bytes` (spend remaining to 0 with held > 0, narrow, assert held_items 0, remaining items > 0, capacity unchanged, idempotent, final settle clean).

### Results
- `-p semio-framework-job-return-budget --lib stock::`: 7 passed including the new test (red before: method absent; one intermediate run failed only on my own wrong capacity assertion, items assertions passed).
- `-p semio-framework-job --lib` compiled with the new StepContext method.
- action-bus compile check pending (shell classifier outage); the Puzzle close scenario is not verified end to end (no WASM build run).

## Layer 1 (bridge low-water view)

Status: traced and root-caused by reading; NO code change landed (the only sound fix is a wire change with a very wide blast radius that cannot be verified without a WASM build, which was forbidden). Needs a decision.

### What the receipt carries (per turn)
- Wire: `reactor.wit` `retained-turn-receipt { input, spent, work-units-spent, remaining, remaining-fuel }`. Rust `RetainedTurnInput::return_original(spent, work)` (framework/modules/actor/retained-turn rs line 36) computes `remaining = input.grant - spent` per axis; `RetainedTurnReceipt::validate_for` re-derives it, so `remaining` is a pure function of the issued grant and the spend, never of any stock.
- Only `poll` returns a full `retained-turn-receipt`; `admitActorContext`/`admitActorInput`/job calls return `input + spent + work-units-spent` only (`originalReceiptFromWit` leaves `nativeRemaining` undefined for them).
- TS `OriginalOperationSource.receive()` (retained-turn ts line 87) checks `nativeRemaining + spent == input.grant` and sets `#remaining[axis] -= spent[axis]`. `lowWater` = any axis `#remaining < ceil(tenure.grant / 4)` (policy.json lowWaterDivisor 4); `advance()` additionally needs no held output and no job; starvation fallback = 8 consecutive poll turns with all-zero spend, no effects, patches, lifecycle receipt and idle ingress (`observeTurn` in component-bridge-source line 304).

### The mismatch
- The bridge's `#remaining` is grant minus the sum of receipt `spent` only. It is blind to everything the guest's Source stock (`OriginalReturnBudget::remaining() = raw - held`) deducts that is not a spend: escrow holds (`held_items`, 22k-37k of raw in the earlier log) and any claim/reserve in flight.
- The close log fits this exactly: `source_total=32226` (turn-receipt view, grant minus spent, equals what the bridge holds, above the grant/4 floor of 16k for a 64k stock) while `source_stock=0` (guest ledger after holds). Each close turn the bridge sees only the 1-item/89-byte admission spend (source_total drops 1 per turn), the poll receipt spends 0, and the guest answers `more-work` at `gate=step:no-items`. So `lowWater` never fires; only the fruitless-turn counter does, after 8 turns. Whether the pinned part is raw spend (posted 31718) or holds cannot be separated from this log (no raw/held print in `retained_axes_text`); either way the bridge cannot see it because the receipt has no stock field.

### Why no fix landed
- Direction (a) needs a new `stock` (guest Source remaining per axis) field on `retained-turn-receipt`, or on `turn-result`. `remaining` cannot be reused: it is validated as `grant - spent` in Rust (`validate_for`, kernel-core line 84 `claimed_remaining`) and TS (`receive`).
  - Blast radius: WIT `reactor.wit`, actor `RetainedTurnReceipt` (every `return_original` caller, 52 files), kernel `RetainedTurnReceipt` (json kernel), `kernel_retained_receipt_to_wit` (wit-bridge), `component-codec` `receipt_from_wit`, wasmtime-node-host, mock/test guest runtimes and about 33 files that build `TurnResult`, plus the TS `OriginalWireReceipt`/`originalReceiptFromWit` and the generated bridge.js. All need a guest WASM rebuild to verify; blind edits there would break the shared tree.
- Direction (b) needs a new `turn-status` variant (e.g. `stock-short(axis)`) with the same breadth, because every `more-work` match site changes.
- Forfeiting the unusable grant as receipt `spent` was rejected: it breaks the equality between receipt spend and the Source ledger.

### Recommended design (when approved, one coordinated change)
- Schema first: add `stock: retained-grant` to `retained-turn-receipt` in `reactor.wit` meaning "guest Source stock remaining after holds, per axis, at the end of this turn", filled in `poll-kernel-turn` from `StepContext::visible_source_remaining()` (the same value `retained_axes_text` prints as `source_stock`; None maps to the turn's own remaining).
- Bridge: `OriginalOperationSource.receive()` keeps the conservation check on `remaining` and stores `#stock = min(#remaining, receipt.stock)`; `#below()` and `lowWater` read `#stock` so the succession fires on the real stock at once; `succeed()` resets `#stock` to the successor grant. Tests: TS retained-turn test (receipt with stock below grant/4 while remaining is large turns `lowWater` on) and a Rust `return_original`/wit round trip test.
- The 8-turn starvation detector stays as last resort.

### Cheap diagnostic to settle layer 1 versus 2 first (not applied)
Print `raw` and `held` of the Source budget in `retained_axes_text` (framework/modules/job/context rs line 363): `source_stock=0` with `raw` near `source_total` and `held` near `raw` means holds (layer 2 narrowing incomplete, e.g. credits not owned by `ErasedToolJob`); `raw` near 0 means genuine spend. Layer 2 holds would then be fixed in the guest and need no wire change at all.

### Bridge.js note
The bridge source is `originalOperationWorkerSource()` in retained-turn ts (`OriginalOperationSource.toString()` embedded in the worker) and `component-bridge-source` ts; any bridge change needs the bridge.js regeneration (T/claude-regen-bridge.ts) plus rebuild. Nothing was changed, so nothing to regenerate now.

### Test results
None run (no code changed).

### Changed files
- claude-close-items-slice-dec07.md (this section only).

## Layer 2b (remaining hold)

Status: hold kind narrowed to a prime suspect by reading; NOT proven; no behavioural fix (not high confidence). Diagnostic extended so the next run names it.

### Reading of the log
`source_total` 32.2k is raw items left (64k stock minus 31.7k posted); `source_stock = raw - held_items = 0`, so held_items >= raw (about 32k+; pre-close 4 claims held 37154). Copy/capacity/release hold is small, so the hold is items-dominant and is not a bytes escrow.

### Hold kinds that reduce `remaining()` (raw - held)
- Control claim (`claim_inner`, budget/book): about 2 items per claim; negligible.
- Guard hold (`plan_guard`, return-escrow guard): copy/work, small.
- Scope credit of a typed tool job (`admit_scope` then `CreditedOutput::adopt`): sized from the quote; released by `ErasedToolJob::close_step` (`narrow_credit`, layer 2 fix). Not the survivor.
- Owner decoder scope (`StepContext.original_decoder.scope`, framework/modules/job/context/owned rs): claimed by `original_receiving_outcome_exact` when the call is UNQUOTED (`quote=None`) and by `admit_original_receiving_scope`; size is `unquoted_receiving_grant(native_scope_quantum())` = `remaining.div_ceil(2)` capped by `UNQUOTED_RECEIVING_ITEMS = 1<<20` (effectively unbounded), i.e. HALF the turn's remaining items. It persists as the owner's "one persistent escrow row" and is only returned by `release_original_scope` when the owner retires. This matches "about half of the 64k stock held for many turns without being spent".
- Mounted/close loans (`covering_grant`) only widen a physical grant; they take no Source hold.

### Prime suspect
A long-lived owner (decoder owner of lifecycle/cleanup/mounted receiving) that claimed an unquoted receiving scope (half the remaining items) and keeps it until it retires; close needs the items before the owner can retire. Fix direction (not done): size the unquoted receiving claim to its real need (`quoted floor`, a small item quantum) or narrow the owner scope's unspent items back at the end of each receiving call (observe_scope_loan then idempotent narrow, as `CreditedOutput::narrow_credit` does for credits).

### Change landed (diagnostic only)
- return-escrow rs: `OriginalReturnEscrowTable::hold_text` (rows per state: `sN=count x unspent items`).
- budget rs: `OriginalReturnBudget::hold_text` (raw items/copy, held items/copy/capacity/release, claims, rows).
- context rs: `retained_axes_text` appends `holds=[raw=.. held=items/copy/capacity/release claims=.. rows=s0=..,s1=..,s2=..,s3=..]`.
- Tests: stock test `closing_credit_returns_unspent_items...` asserts `hold_text` before and after narrowing; `the_axes_text_names_the_layer...` asserts `holds=[none]` when unbound.

### Reading the next run
`grep -a step:no-items`: `holds=[... held=H/...]` with H >= raw; rows `s2=1xN` with N about half means the decoder/owner scope (unquoted claim); `s2=4x...` several rows means typed credits not narrowed; `claims=` large means control claims.

### Test results
- `-p semio-framework-job-return-budget --lib stock::`: 7 passed.
- `-p semio-framework-job --features testkit --test original-core-budget the_axes_text`: 1 passed.

## Layer 2b fix

### Lifecycle (read end to end)
- The owner decoder scope row is claimed unquoted by `original_receiving_outcome_exact` (half the turn quantum of items) and by the resident birth service `admit_original_receiving_scope` (same half, claimed in advance for the callback's first receiving call).
- Each receiving call ends in `run_scoped_on_caller` -> `finish_scope(release_unused = idle)`: an IDLE scope returns its unspent stock at once, but only when `!retirement_required`. `retirement_required` is sticky (typed/retained output or any capacity spent), and the birth-service claim pays its control with `release_unused = false`, so in both cases the unspent half of the items stock stays pinned until `release_original_scope` at owner retirement, which runs after every tool job has closed.
- Decision: sizing the unquoted claim smaller was rejected (the quantum is what lets one call run without a top-up turn, and the birth claim must cover the callback's first call). The root fix is the close-time narrowing already used for credits: return unspent items/copy/work to Source stock, keep capacity and release bytes while retirement requires them, idempotent, only while the decoder is idle (no pending receiving, no pending work). The next receiving call tops the same row up from fresh stock through the existing plan.

### Changes
- `framework/modules/job/outcome/budget/stock/scope/rs`: `OriginalReturnBudget::narrow_scope` (cumulative `settle_stock(actual, unused + rest)`, delta-only witness so the Source observation is empty; refuses while running or a witness is pending).
- `framework/modules/job/context/owned/rs`: `StepContext::narrow_original_scope` (observes a pending scope witness, checks idle, narrows, observes the new zero-delta witness).
- `framework/modules/action-bus/rs`: `ErasedToolJob::close_step` calls `cx.narrow_original_scope()` right after `narrow_original_credit`, so every close turn of any tool job frees the owner scope hold before the inner close spends items.
- `framework/modules/job/outcome/budget/stock/rs`: test `idle_decoder_scope_returns_unspent_items_to_source_stock_while_retirement_keeps_its_bytes` (scope with 30 item quantum, capacity/release 300 held, 100 spent; spend Source remaining to 0 with held > 0, narrow, assert held_items 0, remaining items > 0, held capacity unchanged, second narrow is a no-op, `retire_scope` settles to zero held).

### Test results
- `-p semio-framework-job-return-budget --lib stock::`: 8 passed (new test red before: `narrow_scope` absent, items held with remaining 0).
- `-p semio-framework-job --features testkit --test original-core-budget`: 8 passed (compiles the new StepContext method).
- `-p semio-framework-action-bus --lib`: 35 passed, 1 failed: `admission::tests::settled_construction_admits_exactly_its_turn_quote_and_refuses_one_below_without_state_change` (construction admission quote; does not reach `ErasedToolJob::close_step`, so not attributable to this change, not investigated further).
- Not run: Puzzle close scenario end to end (no WASM build allowed); next run's `holds=[...]` text in `step:no-items` should show the `s2=1xN` decoder row shrunk after the first close turn.

## Action-bus admission test (triage)

The one failure in `--lib` (`settled_construction_admits_exactly_its_turn_quote_and_refuses_one_below_without_state_change`) does not reach any of the layer 2 or 2b code paths. Its quote includes a 9-item origin refresh that the fixture turn never spends, which is likely because of a peer's logical-clock change to the fixture caller. Details: [claude-action-bus-admission-test-dec07.md](claude-action-bus-admission-test-dec07.md). It is left to that change's owner.

## Layer 2b result in the component (14:27)

The diagnostic repro on the 14:26 build (`claude-diag-close3-dec07.log`) still shows 18 `step:no-items` turns, in two streaks of 9, before the editor retires (1,679 receipts, exit 0). At every stall, `source_stock=0` items and `holds=[... rows=s0=30x0,s1=0x0,s2=2x31417,s3=0x0]`, so two escrow rows in state 2 hold all 31,417 items. Layer 2b did not release them, and the next step is to identify these two rows.

## Layer 2c (reactor-owned decoder scope never runs close_step)

### Findings
- Escrow row states (`OriginalReturnEscrowTable.states`): 0 free, 1 staged (invisible until commit), 2 committed and live, 3 settled tombstone. `s2=2x31417` means two live claims hold 31,417 unredeemed items; `claims=2` matches.
- At every stall in `claude-diag-close3-dec07.log` the registry is already empty (`slots=[] close_cursor=0 resident=0s`), so no `ErasedToolJob` is left. `narrow_credit` and `narrow_scope` live only in `ErasedToolJob::close_step`, so they cannot run: there is no tool job to close. The two rows are therefore not tool credits (those are already settled) but long-lived owner scope rows of the reactor's own decoder owners (`OriginalActorContext.decoder` and a sibling owner), whose scope is held by the resident birth-service claim (`release_unused=false`) or by sticky `retirement_required`, and is only returned by `release_original_scope` when the owner itself retires.
- The stall is a gate, not a failure of narrowing: `try_step_on_original_caller` (worker-job-session) returns `step:no-items` before any owner can retire, because `retained_grant()` is `min(turn remaining, Source stock)` and Source stock is `raw - held` = 0. The owner needs a turn with items to start closing, and its own idle scope pins the items. `retained_grant` is dynamic (reads the live Source stock), so freeing the hold lifts the grant at once.
- I could not prove which two actors hold the rows from the log alone (no per-row identity in `hold_text`); the fix does not depend on it, it acts on whichever decoder owner is lent to the stalled context. Verify with the next run: `holds=[... s2=...]` must drop and `step:no-items` disappear.

### Change
- `framework/modules/job/context/owned/rs`: `StepContext::relieve_original_stock` (when the grant has no items, runs the idempotent `narrow_original_scope`, which returns idle unspent items/copy/work to Source stock and keeps capacity and release bytes while retirement needs them).
- `framework/modules/job/worker/worker-job-session/rs`: `try_step_on_original_caller` calls it before declaring `step:no-items`, then re-reads the grant.
- Test `framework/modules/job/context/tests/native-progress/stock-relief.rs` (`an_idle_scope_holding_the_last_source_items_is_freed_by_the_stalled_gate`, wired in native-progress/rs): resident scope holds >1000 items, Source stock spent to `source_stock=0/`, `relieve_original_stock` leaves `held_items == 0` and raw remaining > 0, second call a no-op, owner then closes cleanly. It cannot pass without the fix (method absent; held stays above 1000).
- Not covered: other gates that stall on zero items (`mounted-owner` admit-no-items, spr history) do not call the relief; add if the next run still stalls there.

### Test results
- `-p semio-framework-job-context --features testkit --test original-native-progress`: 17 passed (including the new test).
- Layer 2/2b regression results: see the list below (appended after the run).
- `-p semio-framework-job-return-budget --lib stock::`: 8 passed (Layer 2 and 2b tests).
- `-p semio-framework-job --features testkit --test original-core-budget`: 8 passed.
- `-p semio-framework-action-bus --lib`: 35 passed, 1 failed; the same admission test as in the Layer 2b triage (`settled_construction_admits_exactly_its_turn_quote...`), unrelated to this change.
- Not run: Puzzle close scenario in the component (no WASM rebuild by me). Next run: expect `step:no-items` gone or `holds=` rows `s2` shrinking at the first stall; if it still stalls, the holder is not the decoder lent to `try_step_on_original_caller` and the mounted-owner gate should get the same relief call.

## Layer 2c result in the component (22:36 build)

The diagnostic repro (`claude-diag-close4-dec07.log`, same flags) gives 1 `step:no-items` turn instead of 18. The editor retires after 1,605 receipts instead of 1,679.
- **Holds:** fall from `s2=2x31417` to `s2=2x2`, with held items going from 31,417 to 2.
- **The remaining no-items turn:** it is the per-turn policy limit. That turn has `policy=0` items after spending its 50, while `source_stock=31363` items are available. This is a normal yield, not a stock starvation.

The close stall is resolved.
