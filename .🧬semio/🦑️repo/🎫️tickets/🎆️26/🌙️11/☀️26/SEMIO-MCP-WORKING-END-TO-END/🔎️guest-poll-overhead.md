# Guest poll overhead: where the open spends its guest instructions

## Result in one paragraph

The guest component that every recorded probe (and `native-env2.json`) runs is NOT built from the current sources. `🗑️generated/note-root3/.../📦️component.wasm` is a byte copy of `.cache/b/p/m/browser/prototype/components/6d8a4f7ae2584b94ed7f1643/📦️component.wasm`, built on 2026-11-25 10:29. It predates the canonical empty-Poll input fast path (`📥️input/📡️wire/🌀️empty-poll.rs`, 2026-11-26), the O(1) `OriginalReturnBudget::remaining_fuel` behind `StepContext::fuel_remaining`/`should_yield` (2026-11-28 12:44) and the stride/budget changes after it. The string literal of the empty-Poll fast path (`{"Poll":{"events":[],"command_page":null,"cold_pair_page":null,"limits":[`) is absent from the shipped guest (`grep -c` = 0), so the 8.1 G fuel of the 212 s probe is the cost of the OLD guest. The remaining waste in the old guest is exactly the two things the current sources already fixed; a guest rebuilt from the current sources is expected to execute about 4x fewer instructions (estimate below), so the guest must be rebuilt before any further guest change is judged.

## Method (reproducible, no names section needed)

The component carries no `name` section (`strip = symbols` for role component). Function-level attribution therefore uses call counts, not samples:

- `🐍️wasm-count.py in.wasm out.wasm` adds a second linear memory `counts` (multi-memory, supported by V8) and a 20-byte prologue to every function that increments a u32 per function (246 460 functions). Indices are the full function index space minus 72 imports, exports keep their indices, so the recorded host-call log (`🗑️generated/export.log`, 1.39 M lines) replays unchanged: `🟨️core-replay-count.mjs note-count.wasm note-exports.json export.log` (9 s, no divergence).
- `🟨️core-replay-rows.mjs` and `🟨️core-replay-dump.mjs` read the counters per export crossing and dump the guest's own output buffer.
- `🐍️wasm-strings.py`, `🐍️wasm-find.py`, `🐍️wasm-callers.py` name a stripped function through the string literals it references (error messages are unique per function) and through `call` sites (wasm-ld keeps padded 5-byte LEB call targets).
- `🐍️count-report.py` totals entries per export; `🟨️profile-incl.mjs`, `🟨️under.mjs`, `🟨️profile-tree.mjs` summarise `node --cpu-prof` profiles (V8 samples are dominated by the replay harness: 59 % of the samples are imports, JSON parsing and GC of the harness, so counts are the reliable measure).

## Where the guest instructions go (old guest, whole open, 233.1 M function entries, ~78.5 G size-weighted bytes)

| export | calls | function entries | share |
|---|---|---|---|
| `admit_actor_input` | 89 | 113.6 M | 49 % |
| `poll` | 18 436 | 74.7 M | 32 % |
| `close_actor_output` | 6 828 | 26.3 M | 11 % |
| `close_actor_context` | 2 455 | 9.1 M | 4 % |
| everything else | | < 0.1 M | 0 % |

The whole recorded session is 44 identical idle turns plus the final close. Per turn the host sends: `admit_actor_input` x2, `poll` x412, `close_actor_output` x153. The application work itself (the kernel poll) is the 44 polls of 16 k to 700 k entries each: 1.4 M entries, 0.6 % of the total. Everything else is protocol overhead. The turn output being encoded is 755 bytes (`{"Ok":{"retainedReceipt":...,"uiPatches":[],"effects":[],"status":"moreWork","fuelUsed":74,...}}`), a pure idle `moreWork` receipt.

### 1. `admit_actor_input`: 2 079 912 function entries per empty Poll (49 % of everything)

Every one of the 40 idle turns sends the same 162-byte wire `{"Poll":{"events":[],"command_page":null,"cold_pair_page":null,"limits":[...]}}`. In the old guest the first call costs exactly 2 079 912 entries (identical in all 40 turns, the second call 13 614), and it goes through the generic native JSON receiving decoder (468 steps of `OriginalJsonOutputSource` per admission, about 4.4 k entries per step). The current sources decode this wire in one paid step with `empty_poll::advance` (work = wire length + 1). The first Poll (`instanceOpen`, 513 bytes, 15.7 M entries) has `ordinary_open`, and the lifecycle ack has `lifecycle_ack`; none of the three is in the shipped guest.

### 2. Fixed cost per crossing: 3.7 k to 4.0 k function entries (about 100 k instructions)

A light poll costs 3 783 to 4 114 entries (median 4 019, 18 392 of 18 436 polls), a `close_actor_context` crossing 3 694, a `close_actor_output` crossing 3 854 on average. The work in such a crossing is one JSON encoder phase or one retirement step (`161176` = `OriginalTurnOutput::encode_step` is entered exactly once per light poll). Of the entries, about 210 are calls of `OriginalReturnBudgetSnapshot::remaining` (`10667`, 645 bytes, plus `10664`, `9925`, `9939`, `10000`, `10001`, `9994`, `9967`, `9995`: roughly ten function entries per call): `StepContext::should_yield`/`fuel_remaining` built a full ledger snapshot and re-validated every conservation law on each of the 200 to 360 yield checks a crossing makes (the `prepare_step` loop of the header receipt alone makes up to `items` = 93 checks). That is what `🔎️guest-wire-reserve-grant.md` called "per-instruction budget bookkeeping" and what the O(1) `remaining_fuel()` replaced in the sources on 2026-11-28 12:44, after the shipped guest was built. Expected effect on the light crossing: 4.0 k to about 1.5 k entries.

### 3. One paid effect per crossing

`encode_batch_step` and `close_batch_step` are written to run up to 32 paid phases per crossing, but in the production guest the loop ends after the first phase: `OriginalTurnOutput::encode_step` is entered once per poll (18 348 of 18 436 polls), because a second quoted effect in the same crossing is not admitted (`with_original_effect` answers `None`, the no-progress guard returns). The turn therefore takes 412 polls for 755 bytes, 153 closes for the retirement and, at the end of the session, 2 455 `close_actor_context` crossings for the guest UI arena (`close_lifecycle_parts` retires `ui.close_step` one transition per crossing). That structure (one escrow-return row per crossing) is the real multiplier of the fixed crossing cost and belongs to the return-escrow owner; it was not changed here.

## Changes (this ticket)

- `📤️turn-output/🦀️.rs`: the 32-phase caps of `encode_batch_step` and `close_batch_step` are gone; both loop until the work is done, makes no progress (the existing guard) or the poll has no time or fuel left. A crossing that can pay for more than 32 phases no longer returns early.
- `🎭️exports/🦀️.rs` `close_actor_input_step`: retires the captured input in a loop (same no-progress and yield guards) instead of one transition per crossing.
- `📤️receipt/🦀️.rs` `close_lifecycle_parts`: the guest UI arena is retired in a loop (same guards) instead of one `ui.close_step` per crossing (the 2 455 final `close_actor_context` crossings).
- Considered and rejected: more than one cursor unit per encoder effect (`step_with_demand(view, N, ..)` in `🎟️source/🦀️.rs`). It would cut the 412 polls per idle turn by N, but a deadline or fuel yield that lands inside a multi-unit effect surfaces as `Canceled` from `NativeEncodeControl::checkpoint` and fails the turn instead of yielding; it needs a clean between-units yield in the cursor first.
- Tests: `batched_original_turn_encoding_preserves_wire_and_paid_work` and `batched_original_turn_retirement_releases_the_same_owner_in_fewer_turns` now also pin `maximumBatchedTurns` / `maximumBatchedTurns` of the language-neutral fixture `🧪️tests/🧫️fixtures/🔣️.json` (an affordable output is encoded in at most 3 crossings, retired in 1).

## Not done and next

1. Rebuild the note component model from the current sources and re-probe (`🧪️flow-note-create-build.jsonl` through the real launcher builds the model on the first refusal). Re-run `🐍️wasm-count.py` on the new core module to repeat the table above; the exports and host log layout are unchanged, but the call sequence of the new guest differs, so replay needs a fresh recording (the host recorder was removed).
2. If the open still misses 210 s with the fresh guest, the next lever is the one-effect-per-crossing admission (section 3): 1 crossing for 1 encoder phase of a 755-byte output is 412 polls and 153 closes per idle turn.

## Status at hand-over (not yet verified)

- No fresh guest was built or probed: every cargo request of this session waited in the machine-wide capacity queue (`door.capacity`, 1 536 MB each, 20+ minutes) behind other agents. Two requests are still queued and write their results to files:
  - `repo cargo ... test --manifest-path ...⚛️reactor/🎟️context/📦️packages/🦀️rust/Cargo.toml -- batched_original_turn --nocapture` -> `🗑️generated/gp-test-turn-output.txt`. The two new fixture bounds (`maximumBatchedTurns` 3 for encoding, 1 for retirement) are my expectation from the test structure (crossings 0 and 1 run under a denied/tiny grant, crossing 2 completes) and have NOT been executed; adjust them to the printed `[DEBUG] owned turn encoding single=..., batched=...` numbers if they differ.
  - `python3 🐍️probe-flow.py 🧪️flow-note-create-build.jsonl` through the real launcher (`repo dev mcp stdio os`), which runs `dev:mcp:build` and then builds the note component model from the current sources on the first refusal -> `🗑️generated/gp-launcher-stderr2.txt`, `gp-launcher-out2.txt` (the reply carries the wall time and, on `BUDGET_EXCEEDED`, the fuel). A first run died on another agent's half-edit (`⏳️async/🛑️cancel/♻️retirement/🦀️.rs`, unclosed delimiter) and was restarted.
- Before: 212.17 s, 20 completed turns, 8 135 303 334 fuel, `BUDGET_EXCEEDED` (`🗑️generated/probe-tp3.txt`, guest = 2026-11-25 component). After: pending the two jobs above.
- Estimate for a fresh guest from the call counts (entries, old -> new): `admit_actor_input` 113.6 M -> about 15 M (empty-Poll fast path: 40 x 2.08 M -> 40 x about 0.05 M, plus the 15.7 M first Poll), crossings 110 M -> about 45 M (about 1.5 k instead of 4.0 k entries each); total 233 M -> about 60 M entries, i.e. 8.1 G fuel -> about 2 G for the whole 44-turn open, 53 s of interpretation at 38 M fuel/s plus host overhead. This is an estimate, not a measurement.
