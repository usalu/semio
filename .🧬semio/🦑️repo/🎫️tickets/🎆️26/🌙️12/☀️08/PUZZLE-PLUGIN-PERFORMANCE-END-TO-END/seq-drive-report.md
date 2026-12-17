# seq-drive report

## Result: fixed. `ordered_retained_sequence_preserves_stable_outputs_and_closes_every_prefix` passes (framework retained `--lib`: 27 passed, 0 failed); `retained_diff_sequence`: 4 passed.

## Findings
- Theory held, plus a second defect. `harness-src` had not run the sequence target (it was queued, and the target did not compile: E0753 `//!` after `use`, E0252 duplicate `Severity`).
- Defect 1 (as diagnosed): `RetainedDiffSequence` called `prepare_into` on its `OriginalPostRead` fields (routes 10, 20, 21, 38-41) and never drove the projection frame. After this fix the diff test passed all preflight turns.
- Defect 2 (new, found by the next failure `source owner return places changed`): the close ladder returned `previous` and then `candidate_read` into the single `candidate` slot while `candidate` was still occupied. Cancelling with both post reads live (ordinal >= 1, phases 6-9) therefore failed.

## Changes
- `🔺️diff/🪢️sequence/🦀️.rs`
  - New `drive_post`: drives the original projection frame inside the caller's effect turn (frame context, authority drive, transfer reply, finish), as `source-hold` does. Resident `drive:Option<OriginalEffectAction>` slot on the sequence; the reply slot is turn-local because it is filled and consumed within one callback.
  - New `prepare_post` dispatches every post-read prepare (routes 10, 20, 21, 38-41, fresh, recover, with or without close loan) to `drive_post` when `projection_drive_required(mode)` or an action is pending, else to the previous `prepare_*` call. The turn's grant is the nested child grant, so quotes (`demand`, `work_demand`) stay exact.
  - `empty()`/`terminal_is_empty()` require `drive.is_none()`; pending drive is covered by the flight route (recover must settle it before close).
  - Close ladder reordered in all six places (`close_demand`, `close_work_demand`, `requires_original_birth`, `requires_original_control`, `close_original_birth_step`, `close_reply`): an occupied candidate (or its retirement) retires before `previous` or `candidate_read` return into the candidate slot.
- `🔺️diff/🪢️sequence/🧪️tests/🦀️.rs`
  - Compile fixes: removed the duplicate `Severity` import and moved the `//!` doc to the top. No other stale API was found (the target compiled afterwards).
  - New law `retained_diff_sequence_every_cut_through_the_original_projection_drive_leaks_nothing_and_funds_exactly`: every cancel cut 0..96 (body 1 and 4096) over all multi-edit fixture rows, preflight cuts and commit cuts; each turn runs on its exact grant (`drive_reply` asserts the receipt fits and equals the heap), denied grants change nothing, and close ends with zero heap and terminal-empty sequence.

## Gates (logs in `T/🗑️generated/seq-drive/`)
- framework retained `--lib`: 27 passed (`lib2.log`).
- `retained_diff_sequence`: 4 passed (`seq2.log`).
- 2D `retained-diff` crate, 2D and 5D `apply_sharing`: see the end of this file.

### Pending at handback (23:50)
The 2D `retained-diff` crate (`d2.log`), 2D `apply_sharing` (`a2.log`) and 5D `apply_sharing` (`a5.log`) are queued in one background chain behind the build lock (still waiting for the lock after 30 minutes). Read those three logs in `T/🗑️generated/seq-drive/` for `test result`. No 2D or 5D source changed; only the retained crate they depend on did. Delete `T/🗑️generated/seq-drive/` at ticket close.
