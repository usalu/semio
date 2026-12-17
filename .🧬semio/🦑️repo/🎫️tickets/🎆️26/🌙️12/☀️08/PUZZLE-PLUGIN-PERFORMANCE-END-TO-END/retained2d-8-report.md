# retained2d-8 report

## Result: phase 3 built and green. Phase 4 and Step C are NOT built; nothing half-funded is left. No 2D or 5D file changed.

## Phase 3 (done)
- `🪜️list-editor/🦀️.rs`
  - `RetainedListEditor` now holds a `Flight`.
  - `advance(store, plan, body, original: Option<&mut OriginalRetirementCloseLoan>, effect, reply, recover)` is reply-routed and may pend.
  - `Action::Step` uses `retained_routed!` with route 200 (`step_into` / `recover_step_into`) or route 201 (`step_original_into` / `recover_step_original_into`). The route is chosen by `retirement.requires_original_control()`. The turn concludes through `conclude`, so a pending turn is recovered by `recover=true`.
  - A pending Birth is refused before the effect.
  - New accessors: `original_birth_step`, `settled`. `requires_original_birth` and `requires_original_control` honour the flight. `terminal_is_empty` requires an idle flight.
- `🪡️field/🧪️tests/harness.rs`: test-only `Harness::with_original_close(grant, |h, loan| ..)`. It builds a `NativeDecodeControl` with an installed retirement recipient and lends a real `OriginalRetirementCloseLoan` around any turns run on the harness. Also `Harness::stock()`.
- Tests (`🪜️list-editor/🧪️tests/🦀️.rs`): the existing laws pass `None` for the loan. New law `alias_rows_retire_under_the_original_close_loan_and_cancel_cleanly_at_every_turn`.
  - Rows hold an original `RetainedCloneSource` alias.
  - Frozen `list-plan` cases run on `Vec` and `PagedList` with a loan around every turn.
  - Every turn runs on its exact grant. Denied grants change nothing. No turn leaves an original action behind. Cancellation before every turn retires every held alias.

### Limit of the evidence
The alias row never reports `requires_original_control()` on this harness (the test printed 0 controlled turns), so route 201 and the recovery path are compiled and plumbed but not exercised by any test. A row that needs the controller needs a decode-pending original, which the fake decoder does not produce. Birth turns cannot be driven either, because `step_original_birth` runs its own work turn through the decoder's work recipient, which the harness does not install.

## Phase 4 and Step C (not built)
Scope found too large for complete, tested delivery in this lane:
- A generic list `RetainedDiffApply` needs funded cold-apply key and ordering checks. They compare keys one quoted byte per turn (`PagedUtf8` regions, `Puzzle2dKindCompatibilityKey` pairs).
- It needs a delta accessor trait over the generated `list_delta!` types, the inserted-row clone child's source projection, and the modify turns at `final_index`.
- It needs the child-first close ladder and `Puzzle2dMetaApply` owning two sub-owners.
- That is also about ten 15-35 minute builds. The refusal at line 34 of `S2/🧬️schema/🔺️diff/🧳️retained/🦀️.rs` stays, so deltas are not silently dropped.

## Gates
| Gate | Result |
|---|---|
| Framework retained `--lib`, `list_editor` filter | 10 passed (`p3.log`) |
| Framework retained `--lib`, all | 28 passed, 0 failed (`a1.log`) |
| 2D `retained-diff`, 2D unit lib, 2D and 5D `apply_sharing` | not rerun: no 2D or 5D file changed, and nothing outside the retained crate calls `RetainedListEditor::advance` |

Logs in `T/🗑️generated/retained2d-8/` to delete at ticket close.
