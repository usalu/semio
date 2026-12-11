# Lane DG: replica mass-delete protection, end to end (2026-12-10)

Code root: `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧯️delete-breaker/` (schema-first in `🧬️schema/🔣️.json`, TS twin + Rust twin, shared fixture `🧪️tests/🔣️.json`).

## What DB had already landed (verified by running, not by reading)

| Requirement | State before DG | Verified |
| --- | --- | --- |
| (1) breaker: more than N deletes / 60 s, root manifest, more than 30 % of a directory; pause own publish, quarantine peer deletes, confirm via `repo replica confirm` | present in TS and Rust | TS breaker fixture 9/9, TS replica 9/9, Rust breaker 10/10, engine 20/20 |
| (2) missing root or 99 % wipe of >= 50 tracked never published | present, but a small tree emptied to the daemon directories (< 50 tracked) was still published as deletes | gap, closed below |
| (3) 24 h content-addressed trash and `repo replica restore` | present (ledger rows keep the blob, reclaim/compaction honour it, restore verb TS + Rust) | undo 5/5, command test |
| (4) audit of every delete with process, machine, reason | batch header had origin, time, count, agent, intent; no machine, no reason, no record of refused/quarantined/confirmed decisions | gap, closed below |

Pre-existing failures found by the baseline run (DB's result did not mention them):
- `🧪️tests/🗑️ledger.ts` failed 2 of 4 before my edits: the TS ledger validated rows more loosely than the Rust ledger and the shared `ledger-parity.json` (dotdot, absolute path, hash on a link, missing `executable`), and the "damaged row" test expected a throw that `readDeleteBatchV1` swallowed (it ended the batch silently, so reclaim could drop blobs it could not read).
- `repo test-file` was unusable for ~10 minutes at 03:40-03:55 because of a peer's half-edited `playground-request` export; it recovered by itself.

## Done

Schema (`Vacant`, `Batch`, new `Decision` and `AuditLog`, `VacantCase.rootEmpty`):
- `Vacant` gains `minimumEmptyTracked` (2) and `daemonEntries` (`.cache`, `.git`): a root holding nothing but the daemon's own entries, with >= 2 tracked files all being deleted, is vacant regardless of the 50-file floor. Same rule in TS `deleteVacantV1` and Rust `vacant(root_present, root_empty, tracked, deleting)`; both gates read the root listing. Vacant stays unreleasable (no confirm, no intent).
- `Batch` (the audit record written to the store before the delete events) now requires `machine` (host name), `pid` (publishing daemon), `reason` (`within-limits` / `intent` / `confirmed`) and carries optional `note` (the intent's stated reason) next to `process` (intent agent) and `intent`.
- New local audit log `.cache/f/delete-audit.jsonl` (schema `Decision`, rotated to `.1` at 4 MiB): one line per decision the daemon takes about a batch it does not simply publish: `paused`, `vacant`, `quarantined`, `released` (auto-release), `confirmed`, `discarded`, each with origin, machine, pid, count, reason (breaker reason, `vacant`, `operator`, `auto-release`) and up to 5 sample paths. Written once per latch transition (not per retry), never able to fail a publish.
- TS: `🗑️ledger/🟦️.ts` (`appendDeleteDecisionV1`, `readDeleteDecisionsV1`, `deleteAuditPathV1`, `deleteMachineV1`, strict `checkRow`, strict trash read), `🔗️replica/🟦️.ts` (decision hooks, audit fields, empty-root rule). Rust: `🗑️ledger/🦀️.rs` (`Decision`, `append_decision`, `read_decisions`, `machine`, strict `trash_hashes` returning `io::Result`), engine gate `⚙️engine/🧯️gate/🦀️.rs`, callers in `🧮️operations/🦀️.rs` and `🗜️compaction/🦀️.rs` now propagate a damaged trash as an error instead of reclaiming blobs.
- Operator surface: `repo replica restore` lists batches with machine, daemon pid, reason, process, intent (en/de); new `repo replica restore --audit [--json]` prints the decision log (TS command `⌨️command/🟦️.ts`, Rust verb `🗑️restore/🦀️.rs`, verb schema flag, texts `restore.row`, `restore.audit.row`, `restore.audit.none`).
- Strict ledger: TS rows are validated exactly like Rust; reclaim/compaction (`trashHashesV1`) and Rust `trash_hashes` fail on a damaged batch, so a damaged ledger can never silently unprotect a blob. Undo/restore reads stay lenient.
- Tests added: shared vacant fixture 4 cases (`rootEmpty`), TS replica test (empty tiny root never published, confirm cannot release it, one `vacant` decision, no batch), TS assertions on batch `machine/pid/reason` and the decision sequence `paused -> confirmed`, TS ledger audit-log test (append, rotate, skip damaged line), TS command test (`reason/process/note/pid`, `--audit`), Rust ledger audit-log test, Rust strict-trash test, Rust engine tests (decision sequence + batch fields, emptied tiny worktree).

## Verified by running

RESULTS_PLACEHOLDER

## Follow-up after INSTALL LANDED 05:57 (generation 80beca077db0); supersedes every "not compiled / not confirmed" remark above

- Rust compiled and tested via `repo cargo` (strict `trash_hashes`, operations/compaction `?`, restore verb): breaker 11/11, engine 31/31, compaction 14/14, operations 4/4, undo 5/5, exit 0. `check -p semio-framework-repo-cli` exit 0 (the `restore --audit` verb compiles; the earlier `repo-mcp` build-script failure is gone).
- Undo command test (`↩️undo/🧪️tests/⌨️command.ts`) 3/3 pass with the survivor file. TS delete-breaker 9/9, replica 10/10, ledger 4/4 pass again.
- `vanished.ts` (518 decodes vs < 100): probed with a stack-counting spy. 506 decodes came from the module hold's `moduleWarmV1` (`🧵️module-hold/🔗️replica/🟦️.ts`: rebuilds its importer order by decoding every known put once a delete changed the tree), not from the share rule (that closure only runs when a directory reaches 200 deletes, never here). Fixes landed:
  1. Share-rule tracked count is O(1) and decodes no names: `trackedOf` = `replica.folds.below(prefix)` (incremental per-directory live counter) instead of a lazily built decode-every-live-file map (`deleteAncestorsV1` import dropped).
  2. Module hold: order reused (cursor reset) when the folds revision is unchanged; a rebuild after the first is spread over turns (`MODULE_RESCAN_SLICE` = 64 names per turn); the first build still decodes everything in one turn.
  Result: `vanished.ts` 1/1 pass.
- Module-hold's own tests now fail 3 (`event.module-held.syntax-error` missing from its texts catalogue, fixture/schema closure); they passed 10/10 + 4/4 earlier. The error is a missing catalogue key of a peer's in-progress module-hold edit, not the order change; flagged, not fixed by me.
- Not rerun after the follow-up: the 33-file wide TS regression (its other failures were unrelated: settings topology, rename EPERM, watchdog/churn waits, git-object-dir probe, far-behind backlog).

## Not done / limits

- `process` cannot be the OS process that removed the file: the daemon only sees the filesystem result. It is the agent of a declared intent, otherwise absent; `pid` is the publishing daemon, `machine` its host. Attributing the deleting process would need an OS audit hook (fsevents/auditd/ETW), out of scope.
- Applied peer deletes are audited on the origin's own machine (store batch) and, when held back, on the applying machine (decision log); an applied peer delete itself is not logged a second time on each of the 11 workers (the store batch already names it).
- The decision log is per machine (local), not replicated; the batch records are replicated through the store.
- Workers adopt the daemon closure after the quiet period; every edit of this lane landed in two atomic script runs (`🗑️generated/dg/land.py`, one all-or-nothing replace; a second smaller one for the strict ledger) and was followed immediately by the tests above.
