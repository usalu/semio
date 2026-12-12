# Lane CRF: refused commit_work must not leave an open action (12/12 01:xx, `date` 01:45 start)

## Done
- Root cause: `OriginalWorkLoan::commit` (work-action/🤝️loan) re-validates the recipient (`validate_context`) before the issuer commit. On refusal it returned the live reservation, `OriginalWork::commit_retained` restored it into state, and nothing closed it, so the issuer/scope/reservation drop asserts panicked unless the caller ran `cancel_work()`.
- Fix at the source (work-action in `semio-framework-value-control-contract`):
  - `OriginalWorkActionIssuer::abandon` (🎟️work-action/🦀️.rs): closes an owned reservation (reserved/open decremented, `live=false`), returns the dead reservation.
  - `OriginalWorkLoan::commit`: on recipient validation refusal it abandons the reservation, then returns the error.
  - `OriginalWork::commit_retained` (⚙️operation): restores the action only if still live, otherwise clears state. Issuer-level refusals (actual<paid, observed mismatch, occupied proof output) keep the designed retry contract (test `original_work_partial_turns_invoice_once...` asserts it).
- `NativeEncodeControl::has_live_work()` added (🌱️value/🛫️encode/🎟️action/🦀️.rs).
- Callers: every production `commit_work` user (cursors record/token/tree, io-control snapshot, encode scopes) goes through `OriginalWork::commit`, so all are covered; no per-caller cancel needed. Decode-side `commit_work` is a separate decode-work model, untouched.
- Tests: removed the three `cancel_work()` workarounds in cursor tests/{record,token,tree}.rs; they now assert `!control.has_live_work()` after the refusal.
- TS twin: only fixture-driven oracle tests exist under work-action/🧪️tests (*.test.ts); no commit-refusal model, nothing to sync.

## Verified-by
- `repo cargo test -p semio-framework-dsl-record-borrowed-cursor`: 34/34.
- `repo cargo test -p semio-framework-value-control-contract`: 44 + 3 + 9 pass (work-action laws, incl. loan/borrow).

## Not done / open
- `semio-framework-io-control-tests`: 6 failures (50 pass), all heap/allocation count asserts (e.g. 51 vs 747) in snapshot decoder/encoder tests. Not touched by this change (they do not refuse a commit); not verified against a pre-change baseline, likely pre-existing allocator-link/diagnostic issue as in SP3.
- No new law test for the loan-level abandon beyond the three cursor tests.
- INSTALL REQUEST: none (library crates only; native/daemon installs pick it up with the next flight).

## Addendum (io-control-tests 6/56, coordinator request)
- Proof the failures are not mine: with `abandon` reverted in `OriginalWorkLoan::commit`, the same 6 tests fail with identical values (51 vs 747, 75 vs 859, 91 vs 875). None of them refuses a commit. Linking `semio_framework_value_testing_allocator` into the tests crate changed nothing (51 vs 747 unchanged), so it is not the allocator; that edit was reverted (Cargo.toml and 🥣️companion.rs are back to original; verified no probe left).
- What fails: `assert_eq!(progress.copied_bytes, aggregateBytes)` (tests/🦀️.rs:23 and siblings). Fixture `encode-owner/🔣️.json` `retirementCopy.headers[0]`: payload 3 + intermediateRetirementBytes 720 + 1 header x 24 = 747 (cursor variant 808 -> 859). Actual now: 3 + 24 + 24 = 51.
- Mechanism: `retire_inputs` (io-control/🛫️snapshot/🦀️.rs:237-238) charges `frame.intermediate.next_demand(limit).copy_bytes + header`. Probe (temporary test, removed): for a pending `ControlledRetirement<Option<String>>` holding "abc", `next_demand` = copy_bytes 0, capacity 0, release_bytes 3, depth 1, while `size_of::<ControlledRetirement<Option<String>>>()` is now 960 (fixture's 720 is therefore not the current control size). So the retirement path no longer charges any copy for the intermediate, only the 24 byte header move.
- WHY it dropped (NOT established): the retirement crate had heavy churn 12/02-12/11 (ee3a328d0bc turn/result, c7d39e7de94 tickets/close/allocation-return, 4061a9d158a arc-custody, 2dab52f8517 + 0aa75758822 retirement core/work-oracle). I could not pin the commit that made `next_demand` copy-free without bisecting a shared tree (git mutations forbidden), and neither the Python oracle nor the TS twin reads `retirementCopy` (TS `snapshot/🧪️tests/🟦️.ts` only checks `publicationHeader` sqlite rows; cursor.json has no `retirementCopy`).
- Decision: fixture constants NOT changed. Updating 720/808 to the Rust actuals without an independent oracle is exactly what was ruled out, and it is unproven that "copies are no longer charged" is an improvement (a physical move that is no longer charged would weaken the original physical grant law).
- Needed from the coordinator/RET owner: confirm that `ControlledRetirement::next_demand` (value/♻️retirement/🎮️controlled) intentionally prices the intermediate with copy_bytes 0 (no physical copy of the control), then add an independent derivation (e.g. SQL/Python from sizes) into `retirementCopy` and update 720/808, 747/859, 875 in lock-step. 56/56 not reached.
