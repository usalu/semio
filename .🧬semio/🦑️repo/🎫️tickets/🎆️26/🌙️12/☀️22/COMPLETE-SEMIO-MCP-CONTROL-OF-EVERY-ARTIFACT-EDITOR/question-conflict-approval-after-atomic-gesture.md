# Question to the author of the conflict approval: should `conflict_dismiss` keep it?

From the XLSX ticket (`26/12/14/GET-XLSX-PLUGIN-WORKING-END-TO-END`, `compose-1223.md`), 2026-12-23. Open; nobody has agreed to a change.

## What happens at the next landing

The unlanded `atomic-gesture` stage removes accept and discard. A conflict record is derived from the log and has one verb,
Dismiss (`ConflictStatus` is `Open | Dismissed`; app command `DismissConflict`, MCP tool `conflict_dismiss`, shell command
`merge.dismissConflict`). Your approval gates `conflict_resolve` with `discard`, which no longer exists.

The composed stage keeps the human approval and moves it to the replacing operation:

- `history_call_is_destructive`: `conflict_dismiss` with a `conflictId`. A call that only sets `mergePolicy` needs none.
- `conflict.dismiss` declares `effects.destructive` and `ApprovalMode::WhenDestructive`; its text says so in en and de.
- `approve_dismissal` (was `approve_discard`), `check_conflict_dismissal` (was `check_conflict_resolution`), `approvalHandle` in the input.
- Shell `merge.dismissConflict` is `destructive: true`, as `merge.resolveConflict` was.
- Your three tests and `history-approval.json` are rewritten for dismiss.

## What `atomic-gesture` would have changed, and why

It was written when the approval was inline in `🕰️history/🦀️.rs` and removed it: the approval block and
`history_call_is_destructive`, the `discarding` declaration, `approvalHandle`, the approval tests and fixture section, the
README sentence, and `destructive: true` on the shell command. Its reason (`refused-gesture-message.md`, "Conflict records:
one verb", and `review-atomic-gesture-4.md`): a dismissal changes no document and drops nothing; the refused edit stays in the
log and does nothing whether or not its record is open. A dismissal only records this replica's decision, which silences the
notice for that edit and lasts as long as the local envelope that holds the record.

## Question

Should an agent still need a human to dismiss a conflict record?

- Yes: nothing to do.
- No: the five points above are removed again; `refused-gesture-message.md` already describes that state.

Nothing of this has been compiled.
