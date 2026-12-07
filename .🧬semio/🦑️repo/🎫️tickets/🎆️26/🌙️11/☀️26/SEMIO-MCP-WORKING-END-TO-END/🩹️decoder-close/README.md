# 🩹️ History Decoder Close and Final Ready (One Patch Set)

Apply from the repo root: `patch -p0 < history-decode.patch` and `patch -p0 < history-decode-test.patch` (both are ALREADY applied to the live tree, confined to `📡️spr/📜️history/🦀️.rs` and its unit test file; the patches are against the pre-change files and were dry-run verified against copies of them).

## Root Cause (static)

The fault state (owner taken, admitted, recipient empty, `closing=false`, `closed=false`, `last_step=progress`) is the end of the close sequence, not a missing transition. While the decoder lives, its recipient accumulates failure storage (`refill_failure_storage`); once the owner is taken, `finish_storage` closes that storage through `close_recipient` one release per step. Such a step returns `Progress` with `issued = Some(..)`, and the Ready branch (`step_traced`, `self.admitted && self.decoder.is_none() && self.recipient.terminal_is_empty() && issued.is_none()`) required `issued.is_none()`, so the step that empties the recipient could never also answer Ready. Ready then waits for one more step, and that step is only taken when the ladder funds unit 24 again after an empty receipt (`24e`); the fault shows that it never does. Nothing re-reports copied items: the empty `24e` receipt is real, and `receipt=true` is the forwarded-control continuation (`self.receipt`), not a stuck decode receipt. Static reading only: the native frontier test below was written but could not be run (see Status).

## Changes

- `step_traced`: the Ready branch no longer requires `issued.is_none()`. A step that empties the recipient answers Ready itself, and its receipt is the close progress plus the one counted item, so the decoder answers Ready (or Blocked with a reason) in the same step instead of after an extra, possibly unscheduled step. A step without real work still reports no copied item.
- Earlier close-blocked change, kept and compatible: `close_recipient` returns `Option`; an unfunded close (`Ok(None)` or a zero-work idle poll) maps to `Blocked` with `last_block = "close-blocked"`, no receipt and `last_quote` set. It handles a started but unfunded close; the Ready change handles the finished close. They touch different branches and do not conflict. The dead `self.demand` refresh was removed.

## Tests (crate `semio-os-history`, `tests::`)

- `a_decoder_with_its_owner_taken_and_its_recipient_empty_answers_ready_on_its_next_step`: replays ladder passes (64 item loan, pass ends at the first empty receipt), detects the frontier from `diagnostic` (`admitted=true owner=taken closed=false recipient_empty=true pending_close=false`) and asserts that the step taken there answers Ready with `copied_items == 1`, and that the frontier was reached at all.
- `a_recipient_close_the_pass_cannot_fund_ends_blocked_and_settles_on_a_later_pass`: zero work for up to 3 close steps, asserts Blocked, `blocked_by=close-blocked` and an unchanged quote.

## Status

`repo test-rust semio_os_history::tests::<name>` failed before any test ran, twice: `Export named 'readDependencyBindingFactsV1' not found in module .../📦️dependencies/♻️collection/🟦️.ts` (imported by `💾️storage/🟦️.ts:12`). That is another agent's in-flight edit in the repo tooling; I did not touch it. Run both tests when it is fixed.

## Diagnostics Interaction

`last_step` shows `blocked` on an unfunded close and `ready` on the merged final step; `last_block` gains `close-blocked`; `last_quote` is also set for `close-blocked`. A stall that still shows `last_step=progress blocked_by=none` with owner taken and recipient empty after this change would mean the ladder is not stepping the unit, not the decoder.

## Close-Blocked Fix (`close-blocked-fix.patch`, applies on top of the two patches above)

Test run result: `a_recipient_close_the_pass_cannot_fund_ends_blocked_and_settles_on_a_later_pass` failed with `last_step=progress blocked_by=none ... r400 ... recipient_empty=false`. A zero turn budget does not starve the close: the test work driver admits a quote when `observed + additional <= budget`, and a close step's additional work is quoted as 0, so the close runs and answers an empty-receipt Progress through a poll shape the first idle check did not match. The test premise ("a zero budget yields `Ok(None)`/`Pending`") was wrong, and the poll-shape check was too narrow.

- `step_traced`: the close branch is now blocked by its receipt, not by the poll shape: `Ok(None)` or `Ok(Some(Progress(progress)))` with a default `progress` ends the step as `Blocked` with `last_block = "close-blocked"` and `last_quote`. A close step with a real receipt (release bytes, copied items) is untouched. `close_recipient` therefore loses its poll-shape `idle` test.
- Test: assertions apply to starved steps that return an empty receipt (Blocked, `blocked_by=close-blocked`, unchanged quote); starved steps that do real work are not asserted against, and the test requires at least one idle step, so it fails if no close was ever starved.
- Not run: rebuilds are compiling the tree. Run `repo test-rust semio_os_history::tests::a_recipient_close_the_pass_cannot_fund_ends_blocked_and_settles_on_a_later_pass` afterwards.
