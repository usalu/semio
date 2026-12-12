# SP3 Settlement-Refusal Coverage Audit

Date: 2026-12-12 01:36 CET (`date`)
Scope: read-only audit of SP3's claim (see `result-sp3.md`, item 10) that dropping the settlement-refusal check in `scalar_record_preserves_source_and_settlement_refusals` is safe because the work-loan laws cover it.

Paths below are relative to `🧰️framework/🔨️modules/` unless absolute.

## Question

Does any existing test assert that a refused record/commit produces a settlement refusal (or equivalent)?

## Verdict

Partial. The work-action layer (`OriginalWork` partial settlement) is COVERED. The record-cursor layer that SP3 edited is a GAP: no test drives a `commit_work`/settle refusal through `BorrowedScalarRecordCursor` (or the token/tree cursors), and the one test that tried to do so never reaches the settle step.

## Evidence

### COVERED: work-action partial settlement refusal is preserved

- `🌱️value/🎟️control/🧬️contract/🎟️work-action/🧪️tests/🦀️.rs:59-70` `performed_receipt_preserves_real_source_refusal_across_unwind`: the recipient's `settle_partial` returns `Err(Canceled "actual partial Source refusal")`. The test asserts the partial receipt keeps it via `receipt.source_refusal()` with the same message pointer, `admitted() == false`, and `actual == 2`.
- `🌱️value/🎟️control/🧬️contract/🎟️work-action/🧪️tests/🦀️.rs:72-78` `performed_work_keeps_source_context_refusal_independent`: `settle_partial_for_action_into` returns `Err` when the source context is invalid, `partial_pending` stays true, and a retry after recovery succeeds with `source_refusal().is_none()`.
- `🌱️value/🎟️control/🧬️contract/🎟️work-action/🧪️tests/🦀️.rs:51-58` `original_work_partial_turns_invoice_once_and_keep_original_ceiling` (fixture `partial.json`) covers the non-refused partial path.

These are at the `OriginalWork` / `OriginalWorkLoan` layer. They do not go through any record, token or tree cursor.

### COVERED (different layer): settlement refusal in effect-outcome assembly

- `🚪️io/⏱️control/🧪️tests/effects.rs:8` `snapshot_effect_keeps_each_simultaneous_refusal_and_performed_work`: asserts `failure.settlement_refusal() == "local"` alongside operation, work, and receipt refusals. This is the io-control "settlement" slot, which is a local settlement, not the record cursor's `settlement` field.

### GAP: record cursor settlement refusal (the SP3-edited test)

- `🗣️dsl/🧬️schema/🫳️borrowed/🧵️cursor/🧪️tests/record.rs:131-142` `scalar_record_preserves_source_and_settlement_refusals`:
  - `RefusingSource::projection_view` (line 118) fails first with `InvalidValue`, so the settle path is never entered. `RefusingDriver::settle_partial` (line 128, which returns `OwnershipLimit`) is therefore never called.
  - The only assertion on the settlement field is `assert!(failure.settlement.is_none())` (line 139), which is trivially true because the failure is a source refusal.
  - The test name promises settlement coverage that it does not deliver, even before SP3's edit.
- The record cursor's settle path is `record.rs:69-70` and `record.rs:217-218` (`control.commit_work(1)` then `settlement.map_err(|error| Self::failure(error, …))`). Note that a settlement error here becomes the failure's `reason`, not the `settlement` field. Token and tree cursors follow the same pattern (`token.rs:76-77`, `tree.rs:91`). No test asserts this mapping.
- The io-control `⏱️control` tests and the `🎟️work-action` tests do not exercise `BorrowedScalarRecordCursor`, `BorrowedTextToken` or `BorrowedRecordTree` with a refusing `commit_work`.

Also: `git show HEAD:` on the record.rs path returned nothing, so the pre-SP3 assertion text could not be compared. The SP3 report's description is taken as given.

## Required test (GAP)

Location: `🗣️dsl/🧬️schema/🫳️borrowed/🧵️cursor/🧪️tests/record.rs`, a new test next to `scalar_record_preserves_source_and_settlement_refusals`, or a rewrite of that test.

- Use a source that succeeds (e.g. `ScalarSource`), and a `RefusingDriver` that refuses in `settle_partial` (OwnershipLimit).
- Call `cursor.advance(...)` and assert: `failure.reason.kind == OwnershipLimit` (settlement error surfaces as the reason per `record.rs:69-70`), `failure.written_bytes == 0`, and `control.actual_work()` reflects the committed work.
- Add the same shape for `BorrowedTextToken` (`token.rs:76-77`) and `BorrowedRecordTree` (`tree.rs:91`), or confirm via a shared helper that they map identically.
- Rewrite the existing test so its source is valid and its settlement path is actually entered, and keep the source-refusal assertion in a separate test. The current combined name is misleading.

Until that test exists, SP3's dropped check has no covering test at the record-cursor layer. The work-loan law tests cover only the layer beneath it.

## Files read (read-only)

- `result-sp3.md`
- `🌱️value/🎟️control/🧬️contract/🎟️work-action/🧪️tests/🦀️.rs`
- `🌱️value/🎟️control/🧬️contract/🎟️work-action/🫴️borrow/🧪️tests/🦀️.rs`
- `🌱️value/🎟️control/🧬️contract/🎟️work-action/🤝️loan/🦀️.rs` (no own test dir; law tests live in `🎟️work-action/🧪️tests`)
- `🚪️io/⏱️control/🧪️tests/effects.rs`
- `🗣️dsl/🧬️schema/🫳️borrowed/🧵️cursor/🧪️tests/record.rs`
- `🗣️dsl/🧬️schema/🫳️borrowed/🧵️cursor/{record,token,tree}.rs` (grep only)
