# Lost noteShellCommand completion: root cause and fix (2026-12-08)

## Symptom

`warning: input #58 noteShellCommand refused: completion-unconfirmed` about 30 s after the dock drag of journey step 3. Traces showed `await 2817` and no `settle 2817`.

## Cause

- Operation ids are `serial << 6 | slot` (`job % 64`, `ARTIFACT_LIVE_OUTPUT_SLOTS`). 2816 is serial 44 in slot 0. 2817 is serial 44 in slot 1, so it is a job admitted while slot 0 was still held by the typed operation 2816 (`live=2/64` in the trace). Every id that is a multiple of 64 is an operation admitted alone; the ids ending in 1 appear only when two operations overlap.
- `noteShellCommand` is a reserved host-only job. Its commit runs `validate_framework_reserved_commit`, which uses `CommitPolicy::for_verb(verb)`. Only `undo` and `redo` were `RebaseOnLive`; every other verb, `noteShellCommand` included, was `Strict`: it is refused as `interactive-job.stale` when the document revision or generation moved since its admission.
- The overlapping typed operation (2816) committed a document edit between the note's admission and its commit. The note was therefore refused as stale. A refused reserved commit publishes no completion witness (`typed_completion_outbox`) and its `AppFrame::Error` has `in_reply_to: None` and no operation id. The shell had nothing to settle 2817 with and ran into `OPERATION_SETTLE_WATCHDOG_MS` (30 s), hence the intermittence: it needs a typed operation in flight during a shell note.
- The TS side was not at fault: the completion subscription, the settle ring and the watchdog behave as designed. A temporary frame log showed one `OperationCompleted` per admitted operation in a passing run, and none for a refused one.

## Fix

`CommitPolicy::for_verb` (`🧰️framework/🔨️modules/🧵️job/🕰️clock-identity-and-budget/🦀️.rs`) rebases `noteShellCommand`, `setHistoryCommandFilter` and `recordTutorial` on the live root, like undo and redo. They only record shell history (HostOnly publication lane) and never read the document, so a staleness check was meaningless for them.

Rust change, so the office component needs a rebuild (done by the coordinator).

## Laws

- Language-agnostic fixture: `🧰️framework/🔨️modules/🧵️job/🧪️tests/🧫️fixtures/🔁️commit-policy-law.json` (moved-on revision and generation, the rebasing verbs, the strict verbs including near-miss spellings).
- Rust law over the fixture: `🕰️clock-identity-and-budget/🧪️tests/🔁️commit-policy/🦀️.rs`, now compiled through `mod commit_policy_tests` in `🧰️framework/🔨️modules/🧵️job/🦀️.rs` (the file was orphaned before and never ran).
- Native race law (admit the note, commit a document edit, then settle the reserved commit): `note_shell_command_commits_after_a_document_edit_landed_between_its_admission_and_its_commit` in `🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-4/↩️reserved-undo-and-note-shell-command/🦀️.rs`.

## Results

- `framework-cargo.sh test -p semio-framework-job --lib commit_policy`: `test result: ok. 2 passed; 0 failed`.
- `root-cargo.sh test -p semio-plugin-tests-14-2 --lib note_shell_command`: `test result: ok. 2 passed; 0 failed` (the new race law and the existing interception law). I did not run the race law against the old policy: a temporary revert would have changed a source tree the others rebuild from. The old behaviour is pinned at policy level by the fixture law (`Strict` answers `Stale` for the moved-on root, `RebaseOnLive` accepts).
- Journey on the rebuilt pane (office component with the fix, up at 16:55): en and de, 3 runs each. 5 of 6 runs passed steps 1 to 8 in full (de 1, 2, 3; en 2, 3), and the `completion-unconfirmed` warning appeared 0 times in all 6 console logs. The remaining run (en 1) stopped at step 2 with `Target page, context or browser has been closed` (a harness or pane interruption, not the warning). Two further en runs (4, 5) could not start because the pane no longer answered on 6272 (`ERR_CONNECTION_REFUSED`). Before the fix the warning appeared in 3 of about 5 runs.
- Caveat: the failure needs a typed operation in flight while the shell note is admitted, so 0 of 6 is supporting evidence, not proof.

## Remaining

- Every other `Strict` reserved verb (copy, cut, paste, import-media, interaction verbs) still produces a stale refusal without an operation id when it overlaps a document commit, and the `AppFrame::Error` with `in_reply_to: None` is not attributable to its operation. A wire-level fix (a terminal fault carrying the reserved operation id) would be a larger protocol change and is not done here.
