# Second replacement's refused-worker admission makes zero progress (Demo -> Blank), 2026-11-27

Status: NOT root-caused, NOT fixed. The native law is written but has not run yet (host capacity and peer build breakage; see "Blockers").

## What the guest log proves
- `session_rejected` is not a refusal. `RefusedWorkerSource::pending(job, op)` is the normal birth state of every store-replacement initializer (`store-replacement-admission-and-member-drive` line 33). `admission_pending()` is true until the session is admitted, so "starts from a refused worker session" is the wrong frame: the replacement is stuck in its ordinary first admission.
- Phases `("authority","source")` mean: `mounted` is at stage 1 (`authority`), `batch` is untouched (`source`, stage 0). Stage 1 calls `OriginalWorkerJobAdmission::advance`, which is the only place that can return zero progress here once `prepare_pending_params` passed (binding, cancel alias, params all post progress).
- The grant is NOT the problem: capacity 16777204, copy about 1 MiB, items 13 to 61, depth 64, fuel about 50M, `should_yield=false`, not cancelled. `admission_demands()` (birth capacity only) is satisfied. This is not the clamp fixed by the FEM peer (`quote_floor`); the grant is fully funded.
- The ladder quote is zero (`step_demand=RetirementDemand{0}`) because the initializer has no session yet; that is expected.

## Where a funded turn can still return zero (static)
Inside `OriginalWorkerJobAdmission::advance` -> `prepared.admit_step` -> `OriginalJobReturnOrigin::admit` -> `OriginalJobReturnReceiver::prepare` (`🧵️job/📬️outcome/⏸️continuation/🎟️origin`):
1. `cx.admit_original_return_origin()` returns false, with no progress posted, when the Source's return budget has a table but `admit_return_origin` finds `origin().source_turn != cx.original_source_turn_identity()` (`🧵️job/⏱️context/🎟️source` line 73), or when the table is absent and only `birth_requested` was set (needs `OriginalJobReturnBirth::service` before the business turn).
2. `claim_original_sized_return` answers false via `claim_why` (`table_full_nothing_reclaimable`, `table_reserve_none`, `stock_*_below`, ...). The 32-row escrow table is per Source; the first replacement's displaced-store retirement may still hold rows (`table_full_nothing_reclaimable` would be permanent while it retires).
3. `RetainedPayloadBuilder` page admission for the fault payload (`JOB_PAYLOAD_PROCESS_OWNED_BYTES` ceiling 64 MiB; unlikely).

Hypotheses 1 and 2 both fit "first replacement fine, second never". Hypothesis 1 is the same class as the 01:13 FEM fix (`PostProducer::validate_context` comparing a per-turn dispatch counter instead of the issuer): a resident owner compares a per-turn `OriginalSourceTurnIdentity` and never matches after the first turn changes. Neither is proven.

## Temporary instrumentation (kept, `[DEBUG]` prefixed, remove with the peers' lines)
`store-replacement-initializer-and-retirement/🦀️.rs` `drive_initializer`: the peers' `[DEBUG] store initializer admission zero` line now also prints `claim={cx.last_claim_reason()}` (the existing `claim_why` thread-local), which names hypothesis 2 directly. The peers' `dbg_prepare` in the origin file already prints the `admit_origin` flag (hypothesis 1).

## Native law added
`✏️s/🔌️plugins/🖍️draw/.../✏️editor/🧪️tests/🔬️archive-load/🦀️.rs`: `demo_then_blank_example_load_settles_two_consecutive_replacements` (Demo, settle, Blank, settle; asserts `Ready` twice, snapshot id `blank`, no layers, terminal close). It reuses `published_load` / `settle_archive` (20 000 rounds bound) so a stalled second admission fails with "archive load reaches a terminal state" instead of hanging. NOT yet executed.

## Unrelated build break repaired on the way (peer-introduced)
A peer added `impl Drop for SnapshotReadLease` (23:49), which made `store/read/retirement/🦀️.rs` line 49 fail with E0509 (move out of a Drop type). Fixed with the exact existing owner API: `read.return_original_lease()` instead of `lease.registry` moved out of the lease. File: `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔗️read/♻️retirement/🦀️.rs`. Re-read before touching; if the peer already fixed it differently, keep theirs.

## Blockers hit (for the coordinator)
- Capacity: `repo capacity run --memory=3500` waited 10 to 25 minutes per attempt behind peer `graph-plan` (3 to 6 GB), build (5.3 GB) and 2600 MB commands; compressor occupancy about 70k to 219k pages (1.1 to 3.4 GB), swap 0.9 to 1.1 GB, pressure normal.
- Disk: one attempt failed with `No space left on device` (rlib archive); 45 GiB free afterwards.
- Warden: two attempts cancelled (SIGTERM from `repository:command`); one run failed because the final link of `semio_s_artifact_draw_drawing_editor_tests` peaked at 4136 MB, above the 4096 MB ceiling, "not on the carving list". This test crate sits at the ceiling on its own; the coordinator should carve it or rerun when calm.
- Peer breakage: the `host-capacity/gate` schema rejected `/format` for one attempt (a peer mid-edit); transient.
- Logs: `🗑️generated/sr-native-1..7.log`, `sr-run.sh` (delete when done).

## Next step once a native run completes
1. If the new law hangs: read the `claim=` and `admit_origin` fields of the `[DEBUG]` line; fix the named owner (hypothesis 1: compare the issuer, not the dispatch; hypothesis 2: reclaim or lend rows to the second operation before its admission, or retire the displaced store's rows first).
2. If the law passes natively, the stall is wasm- or host-specific (clock or turn identity under jco): then add the same law at the framework level (`🎟️scope-quote` style) with a second Source turn.

## Files changed
- `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️archive-load/🦀️.rs` (new law)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/🧰️store-replacement-initializer-and-retirement/🦀️.rs` (`[DEBUG]` claim reason)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔗️read/♻️retirement/🦀️.rs` (E0509 repair)


## Follow-up (static analysis, browser roster, small law) - 2026-11-28

### New evidence
1. Browser roster (probe `PROBE_DIAG=1`, `m-sr-diag-1.log`, one panel): at the stall exactly ONE archive load (op 206, `AwaitingMembers`) and ONE replacement (op 448, `Initializing`, `worker=None`, `store_close=none`) are live. The first replacement is gone from `store_replacement_jobs`. So there is no replacement-level circular wait with the displaced store (retirement waiting on the replacement waiting on the table): the displaced store is not an entry the replacement orders against.
2. The stall reproduces with NO panels (`m-sr-none-1.log`), so it is not panel or mounted-job row pressure.
3. The ladder quote is funded (`demand.capacity_bytes=25376`, `funded=true`, grant capacity 16 MB): the grant is not short.

### Code-path trace
- Origin (candidate 1): `OriginalJobReturnReceiver::prepare` -> `admit_original_return_origin` is `table.is_some() && admit_return_origin`, i.e. `budget.origin().source_turn() == cx.original_source_turn_identity()`. The origin is re-published every turn by `OriginalJobReturnBirth::service`, called in `OriginalActorContext::borrow_context_with_delivery` for every turn while `return_birth_requested()` (never cleared) and paid from the turn's grant (`original_return_refresh_turn_quote`). `advance_inner` answers `Narrow`/`Unaffordable`/`Admitting` silently when the grant cannot pay the refresh. A stale origin therefore persists only while refresh keeps being unaffordable; `OriginalReturnBudget::succeed` resets `spent` on every succession, so the lifetime stock does not drain. The first replacement runs through the identical refresh, so nothing in the code distinguishes the second.
- Rows (candidate 2): table = 32 rows (`ORIGINAL_RETURN_ESCROW_CELLS`), one table per Source, rows free only after redeem (state 3) AND acknowledgement AND no header guard (`reclaim_one`). Core-wire delivery acknowledges through `hand_back_snapshot` (host) unless `local_acknowledgement`. One admission claims ONE row (the worker page reservation's receiver credit); each claim holds 2 items. Owners are worker sessions and their receivers (decode ingress, initializer, reserved tool jobs), not the displaced store: store close and retirement use `plugin_effect_close` without claiming rows, so no row-based cycle with the displaced store exists in code.
- Neither candidate can be confirmed or ruled out from code alone; both are inside the one function `receiver.prepare`, behind a bool with no progress posted.

### Tiny law (passes, so the defect is not generic sequential admission)
`👷️job/🚪️session/🫴️refusal/🧪️tests/🦀️.rs` `a_second_pending_worker_is_admitted_on_the_same_source_while_the_first_is_live_or_closed`: two `RefusedWorkerSource::pending` admissions on one `OriginalJobFixtureCaller` Source (op 17), with the first session left live and with it closed first; asserts the second reaches its session within 2000 turns and everything retires. Native, package `semio-plugin-ownership`, memory 2600: `1 passed` (370 units, about 16 min cold, `sr-small-2.log`). The fixture delivers locally (`LocalWitness`), so the production-only conditions remain: Core-wire row acknowledgement and the per-turn grant-paid origin refresh.

### Decision and next step
No source fix is made: a fix chosen without knowing which bool fails would be a guess at framework custody code. The next single wasm rebuild decides it. The existing `[DEBUG] store initializer admission zero` line now prints, in addition to `claim=`, `return=` = `origin_current`, budget `debug_summary` (claims, held items/copy/fuel, serial, renewable) and the escrow table `debug_summary` (row states, acknowledged and guard bitmaps, free rows, stage, borrowed). Reading it:
- `origin_current=Some(false)` -> candidate 1: fix the refresh (pay it before business, or compare the issuer like `PostProducer`), law = fixture with `refreshed_turn` and a business grant just below the refresh quote.
- `claim=table_full_nothing_reclaimable` or `free 0` with `acknowledged` bits unset -> candidate 2 in its Core-wire form: rows await host hand-back; fix = acknowledge settled rows locally for hosts that never hand headers back (`acknowledge_return_rows_locally` is not called for the plugin Source), law = fixture with Core-wire delivery and 32 settled-unacknowledged rows.
- `claim=stock_*_below*` -> the held-stock plan; quote the claim's stock in `admission_demands`.

### Files changed (this round)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/👷️job/🚪️session/🫴️refusal/🧪️tests/🦀️.rs` (new law)
- `🧰️framework/🔨️modules/🧵️job/⏱️context/🦀️.rs` (`last_return_summary`, `[DEBUG]` support; compile not yet verified natively)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/🧰️store-replacement-initializer-and-retirement/🦀️.rs` (`[DEBUG]` line prints the return summary)
- Ticket scratch: `🗑️generated/sr-small.sh`, `sr-small-*.log`, `m-sr-*.log` (delete when done).

## Decisive browser evidence (2026-11-28 03:2x, component 766b2be5, run m-fin28a)
`claim=should_yield return=origin_current=Some(true) … table[states [2,2,2,0…] acknowledged 0 guard 0 free 29 …] fuel=49999844 deadline_us=31536003007500 now_us=Some(4236900)`. Origin is current and the table has 29 free rows: both candidates ruled out. The claim stops in `claim_stop_reason` on `cx.should_yield()` although the outer initializer turn is not yielding: the context the claim receives has an exceeded deadline (zero step budget, retirement/child context, or stale clock).

## Follow-up 2 (fin28a result: `claim=should_yield`, origin current, 29 free rows) - 2026-11-28
Candidates 1 and 2 are ruled out by the diagnostic. Findings on the `should_yield` lead:
- `claim=` is NOT attributable to this admission. `CLAIM_REASON` is a process-global thread-local written by every false claim and never cleared; the maintenance turn ends by yielding, so the last false claim of the previous turn is nearly always `should_yield`. `prepare` itself returns before the claim on `cx.should_yield()` without writing it, and the outer context (fuel 50M, deadline a year away, `should_yield=false`) is the same `cx` the claim sees (`admit_pending` -> `admit_step` -> `origin.admit` -> `prepare` -> `claim_original_sized_return` all take the one `&mut StepContext`). A claim would also post progress on success, and the table shows no new claim (claims 3, serial 103).
- `step_budget_us: 0` / `fuel_per_step` only go into `BatchJobParams.config`, i.e. the worker's own step contexts after the session exists; admission never reads them. The convention is "no per-step deadline slice" for those, and it is not involved in this stall (session=false).
- Silent no-progress exits inside one admission turn that do not touch the claim: `origin.admit` (`source.returning`, `admit_loan` returning false, `retained_work_can_enter`), `admit_loan` (`should_yield`, grant, `with_original_effect` answering `None` because its `ready` closure reads the RAW clock `self.now_us()` while `should_yield` reads the cached `ClockStride`; `ClockStride::read` returns `None` on a regressing clock, which also makes `deadline_exceeded` true), `prepare` frame `retained_work_can_enter`, `admit_step` page builder, worker admission `enter`. The fin28a line cannot tell these apart.

Therefore no root fix yet. The next component carries a per-site zero tracer (all `[DEBUG]`/`Temporary`): `StepContext::zero_why` / `take_zero_reason` and a `zero=` field on the `admission zero` line that is cleared before and read after each `admit_pending`, so it names the exact silent exit of THIS call (and `claim_why` now also feeds it). Sites: `origin.admit` (4), `prepare` (3), `admit_loan` (2), `admit_step` (4), `authority.admission` (2), `session.admission` (1). Checked natively: `repo cargo check -p semio-plugin-ownership` (memory 2600) passes; the plugin initializer line itself is not compiled yet.

To remove after the diagnostic: every `zero_why(`, `take_zero_reason`, `last_claim_reason`, `last_return_summary` use, the `claim=`/`zero=`/`return=` fields of the `admission zero` line, and the `[DEBUG]` comments' functions in `🧵️job/⏱️context/🦀️.rs` and `🎟️source/🦀️.rs`.

Files changed (this round): `🧵️job/⏱️context/🦀️.rs`, `🧵️job/⏱️context/🎟️source/🦀️.rs`, `🧵️job/📬️outcome/⏸️continuation/🎟️origin/🦀️.rs`, `🧵️job/📬️outcome/⏸️continuation/🎟️source/🦀️.rs`, `🧵️job/📬️outcome/👷️worker/🦀️.rs`, `🧵️job/👷️worker/🎟️authority/🚪️admission/🦀️.rs`, `🧵️job/👷️worker/🚪️session-admission/🦀️.rs`, and the plugin `🧰️store-replacement-initializer-and-retirement/🦀️.rs`.

## Diagnostic build 2 (2026-11-28 04:3x, run m-fin28b) and handover
- All 177 `admission zero` lines carry an empty `zero=`: none of the 16 instrumented silent exits fired, so `RefusedWorkerSource::admit_pending` returns a zero delta through an uninstrumented path (candidates: phase dispatch skipping authority, equal copy/release netting to a zero `original_lifecycle_delta`, or the reason being cleared before it is read).
- Next step: instrument every return of `admit_pending` and its callees down to the claim, with the before/after progress tuple, then one more component rebuild and probe run.
- The investigating agent was stopped by an API safeguard flag (request req_011ChUbzF8H7jKWVj69VrE7f) before finishing. Temporary diagnostics (`claim=`, `zero=`, `return=`, `zero_why`, `take_zero_reason`, `last_claim_reason`, `last_return_summary`) are still in the tree and must be removed once the cause is fixed.
