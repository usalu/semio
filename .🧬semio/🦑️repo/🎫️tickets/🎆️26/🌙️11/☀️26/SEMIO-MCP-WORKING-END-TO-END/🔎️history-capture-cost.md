# History capture cost per turn

## Finding

`GuestFrozenHistoryCapture::advance` (`🖥️host/🔀️post-turn-relay/🏠️native/🌱️projection.rs`) is a funded state machine over one frozen receipt (`rows` = 32 claims per turn, 7 stages per claim, about 230 stages per turn). The work inside each stage is small (the `GuestIssuedHistoryHome::*_step` frames hold about 25 % of the capture samples). The rest is the entry cost paid per stage and per dispatch:

- every stage re-entered `with_frozen_history_parts`: native pair borrow, `resolve_native_instance_origin` (SipHash lookup of the 32 byte package key), `with_original_frozen_escrow_parts`, `borrowed_scalar_escrow`, context validation, and large closure moves (`_platform_memmove`, 14 % of the capture);
- the search stages `ReceiptOrigin` and `ClaimOrigin` (one binary-search probe per call) were limited to one attempt per dispatch, so every probe was a whole `dispatch_operation_step` round trip (`borrow_key` / `borrow_scope` / `dispatch_original_with_guest_step`);
- one dispatch was capped at 32 stage transitions, so 32 rows needed at least 8 dispatches.

Profile of the baseline binary (`sample`, 8 s, worker thread of the open): capture 1 889 of 3 967 samples (48 % of the thread in that window), with `resolve_native_instance_origin` alone about 60 % of it and only about 300 samples in the history steps themselves.

## Change

- `with_frozen_history_parts` is entered once per dispatch; the stage loop (`advance_local_stages`) runs inside it, and each step takes `history.reborrow()` and the copyable `GuestFrozenEscrowBorrow`. Each stage still pays exactly the same fuel and applies the same `paid && !stopped` test, so the stage sequence, the charges and the yield boundaries are unchanged; only the entry cost is paid once.
- `ReceiptOrigin` and `ClaimOrigin` join the multi-attempt stages (probes stay individually paid), the attempt cap is 64 (one full 32 slot sweep per dispatch, was 32 with a stage left over) and one dispatch may cover 1 024 stage transitions (was 32).
- Files: `🌱️projection.rs`, `escrow-capture.json` (post-turn-relay, native), `🎭️guest-runtime/🪙️escrow/🦀️.rs` (`GuestFrozenEscrowBorrow` is `Copy`), `🧵️job/🛬️receiving/🎟️source/🏠️native/🦀️.rs` (`OriginalNativeBorrowed::reborrow`).

## Tests

Language-agnostic fixture `🏠️native/escrow-capture.json`:

- `sharedEntryTraces`: the exact stage sequences one native entry visits for given row counts and funding (equal to the sequence the per-stage entry visited).
- `batches`: attempts per stage including the new `ClaimOrigin` and `ReceiptOrigin` rows and the 64 attempt sweep; `localPasses`: a 32 row receipt completes its 200 stages in one entry.
- Rust: `repo cargo ... test --manifest-path 🔀️post-turn-relay/📦️packages/🦀️rust/Cargo.toml -- capture_tests`: 4 passed, 0 failed.

## Measurements

See the end of this file.

### Probe `artifact_create kind=s.note.note` (native `semio-os-mcp`, shared and loaded host, other agents compiling)

| binary | outcome | wall | completed turns | fuel | wall per turn |
|---|---|---|---|---|---|
| baseline (previous agent) | BUDGET_EXCEEDED | 212 s | 20 | 8.14 G | 10.5 s |
| entry sharing only | BUDGET_EXCEEDED | 230 s | 31 | 12.38 G | 7.4 s |
| entry sharing + wider search/turn caps (also contains the other agents' guest and interpreter edits) | BUDGET_EXCEEDED | 360 s (host heavily loaded by concurrent builds) | 39 | 15.11 G | 9.2 s (not comparable) |

`INSTANCE_OPEN_WALL_BUDGET` is unchanged (210 s). The note create still does not finish inside it.

### Capture share of the activation thread (`sample`, worker thread of the open, same call graph)

| binary | capture / thread | interpreter (`advance_scalar`) / thread | history step bodies / capture |
|---|---|---|---|
| baseline | 1 889 / 3 967 (48 %) | 1 238 | about 16 % |
| entry sharing | 1 096 / 3 814 (28 %) | 1 933 | 26 % |
| entry sharing + caps | 1 157 / 4 513 (26 %) | 1 467 | 30 % |

Per turn this is roughly 4.5 s before and about 1.4 to 1.8 s after (2.5x to 3x cheaper). The target of 0.5 s per turn is NOT reached.

### What remains in the capture (after the change)

About 30 % is the stage bodies themselves; the rest is per stage overhead that is part of the metering law and was left untouched: three context validations at the top of every `GuestIssuedHistoryHome::*_step` (`validate_context`, `frozen.validate_context`, `home.validate`, about 35 %, `OriginalSourceBinding::matches` alone 6 %), a deadline clock read per stage (`mach_absolute_time`), `fuel_remaining`, and about 24 % dispatch wrapper (`dispatch_operation_step` / `borrow_key`, closure `memmove`) per dispatch. A stage is one paid word, slot or axis (32 claim rows x 23 words, 32 slot sweep per row, 5 axes x 3 words), so a turn is on the order of 10^4 stages. Next steps, each changes the paid stage granularity or the metering law and needs its own owner:

1. Validate once per native entry: a proof token from `with_frozen_history_parts` that the `*_step` functions accept instead of re-validating (about 35 % of capture).
2. Delta capture of unchanged claim rows (the 32 row table is republished every turn): skip stages of rows whose 23 words equal the committed slot (needs the ledger law for zero deltas).
3. Pay in spans: let `find_claim_slot_step`, `aggregate_origin_delta_step` and `validate_origin_scope_step` consume as many words as the grant allows per call, like `capture_frozen_step` already does.
4. Replace the SipHash lookup in `resolve_native_instance_origin` (`compiled_components`) by a cheap one (about 12 % of capture before the sharing).

The last binary build attempt after the cap change ended in a foreign compile error (`semio-framework-dsl-record-ownership`, another agent's edit), so the capture time was not measured more precisely than with the sampled binary above.

## Round 2 (coordinator levers)

1. Validate once per native entry: `OriginalNativeBorrowed` carries a `checked` flag (`checked`, `is_checked`, `unchecked`, kept by `reborrow`); `GuestIssuedHistoryHome::admit_entry` validates the frozen header, the history identity and the Source once and verifies the frozen identity equals the captured one. The 22 `*_step`/lender functions in `🔔️wake/.../🪙️guest/🌱️history.rs` skip `validate_context`, `home.validate` and the `GuestFrozenEscrowIdentity` equality when the flag is set (a mismatching identity leaves the flag off so every step still fails with its own error). `projection.rs` calls `admit_entry` once per dispatch. Measured by `sample` (same call graph): the validation frames fell to 25 samples of 1 048 capture samples; capture 1 048 of 4 530 thread samples (23 %), interpreter 2 558 (56 %), capture:interpreter 0.41 (was 1.5 baseline, 0.56 entry sharing). That sample was taken before the identity-equality skip; the equality (`GuestFrozenEscrowIdentity::eq`, 13 % of capture) is skipped in the final build, which compiled but could not be sampled: the next probe ended at 95 s with `guest poll: original unit reached its deadline` after 9 turns (the tree changed under it: other agents are replacing the guest and interpreter), so no clean after-number exists.
2. Delta capture of unchanged claim rows: NOT done. Every stage (`find_claim_slot_step`, `verify_claim_step`, `calculate_claim_delta_step`, `stage_verified_claim_step`, `aggregate_origin_delta_step`, `validate_origin_scope_step`) is paid per word, slot or axis and feeds the cumulative ledger (`pending_claims`, `origin_deltas`, `purpose_aggregation.totals`); skipping a row would change the paid work and the aggregates, and equality with the full capture cannot be proven without a ledger law for zero deltas. Needs its own design ticket.
3. Dispatch wrapper: the per-dispatch overhead is `dispatch_operation_step` / `borrow_key` and closure moves (about 14 % `memmove`). After round 1 the transitions and attempts per dispatch are bounded only by fuel and the yield test, so the remaining dispatch count is set by the turn fuel grant, not by the capture; not reducible without changing that grant.

Remaining capture self time after the validation hoist: `_platform_memmove` 14 %, identity equality 13 % (now skipped), `OriginalReturnBudgetSnapshot::remaining` 10 % (via `fuel_remaining`, two reads per stage in `projection.rs`), `retained_min`, `retained_grant_at`, `checked_add`, clock reads.

Build/size notes: `semio-plugin-host-guest-runtime` sits 38 bytes under its 262 144 byte boundary only because the frozen borrow carries no flag (the flag lives on the history borrow); `semio-framework-dsl-record-ownership` compiles again.

Tests: the stage fixtures (`escrow-capture.json`, 4 Rust tests) pass as in round 1; `admit_entry` is exercised by the end-to-end probe only (no unit harness builds an `OriginalNativeBorrowed` pair); the verification run of the relay crate tests after this round was queued behind another agent's build and did not finish.
