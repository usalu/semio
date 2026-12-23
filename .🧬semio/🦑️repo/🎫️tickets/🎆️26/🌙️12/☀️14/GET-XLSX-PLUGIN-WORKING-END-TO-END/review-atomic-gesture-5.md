# Review 5 of the atomic-gesture stage: what reviewers 1–4 built, and whole-stage consistency (2026-12-23)

Nothing was compiled (no Cargo, no tsc). Run: `rustfmt` parses copies of the nine Rust files I edited (all exit 0);
`P/dups.py` (one hit, a false positive: trait plus two impls in `🔁️replay/🧮️effective-operations-and-folds`);
`P/lost.py`; `P/carry.py` without `--write`; a base, listing and duplicate-key JSON check of the stage. No Bun or Python
law was re-run, I changed no TypeScript and no corpus. No `repo land` command was run.

`M` = `🧰️framework/🛍️products/💻️os/🔨️modules`, `S` = `M/🏪️store`, `E` = `S/⚙️engine`; all in `Z/atomic-gesture/tree`.

## Fixed

| file | wrong | fix |
|---|---|---|
| `E/🧱️store-components/…/🏗️store-owners-retained-reads-and-retirements`, `…/📒️store-log-operations`, `E/🎞️live/…/🛰️history-lane-commands-and-outbound`, `E/📥️lifted/…/🪞️delegating-accessors-and-reads` | after 512 records a dismissed one was pruned; the next load (`settle_loaded_conflicts`) or rejudging fold raised it again as **open** | pruning, `RESOLVED_CONFLICT_CAP` and the delegate removed. Records are at most one per message-bearing edit, which is uncapped already |
| same, `settle_conflicts` | without the cap, every rejudged edit would scan every record | named operations and edits are collected once; only a recorded edit scans |
| `S/🧪️tests/🌈️bin-03/🔬️unit/🛡️conflict-robustness-and-composition-pin-laws` | asserted the pruning | law `dismissed_conflicts_are_all_kept_so_none_reopens_on_load` (520 real refused edits) |
| `E/🧳️bundle/🦀️.rs`, `E/🧳️bundle/🧩️atomic-ingest.rs` | the known gap was likely, not rare: the displaced queue has 1,024 slots and a gesture up to 8,192 envelopes, so `reserve(1)?` failed after the graph had taken the edit (no rollback) | retiring an envelope is infallible (`retire_causal_envelope`): queued, or dropped like a drained one once the queue is full |
| `🌎️hub/💡️inference/🏃️runtime/🔁️commit-turns` (newly staged) | a faulted mount left a committed, unpublished approval (`Verification`/`Publishing`) retried for ever on the dead handle | `surrender_faulted_publication`: the abandoned-request driver closes the Stores **without** abandoning the ledger record; the next preparation recovers as after a restart |
| `S/🧪️tests/🧪️gesture-travel/🦀️.rs` | no store law for `blocked_gestures` | `a_whole_gesture_behind_a_missing_change_is_reported_as_blocked` |
| `G/registration.md` | named one `Cargo.lock` | 182 lock files hold the two store packages; the hub law package is locked only in `🌎️hub/Cargo.lock` |

## Doubts (not changed)

| doubt | what would decide it |
|---|---|
| **Approvals still refused after a fault** in `Recovery`, `Assembly`, `Journal`. The likeliest case is `Journal` (the approval's own append faults the log): the sink is bound to the dead authority. Proposed: the same surrender once the journal owner and recovery owner can be cancelled to terminal without their authority, with nothing acknowledged | how `GisMapJournalOwnerV1` and the recovery owner retire after `Closed`; needs the committer's owner and an approval harness with a fault backend |
| The surrender has no law (same harness). It only acts once the abandoned driver holds the request; a different approval arriving after a restart meets `drive_turn`'s `Recovered` arm, which verifies the recovered receipt under the **new** request's identity (older than the stage) | that harness |
| `durability: Memory` (the `SubmitOptions` default) acknowledges group-commit records before they are flushed; a later fault loses them. The hub socket submits with `Fsync`, so no hub author is exposed. Older than the stage | list the other submitters |
| Double fault (append or sync fails, then the cut fails): the refused batch is replayed at the next mount, unacknowledged but committed; the resend is acknowledged. The `db.log-tail-retained` warning is pushed to a list the error path then drops, so nothing reports it | emit it through `config.emit` |
| The journal assumes only it changes the pending set. `seed_applied` and `forget_applied` run during transition admission between insert and rollback; they touch local identities only (never pending, by reading). If that broke, `restore_slot` asserts | a law: refused transition batch with a pending gesture |
| Vacant applied rows are bounded by the number of withdrawals in the session (each `forget_applied` of a non-tail row), so by the history, not by the document; about 24 bytes a row, released at close | none needed unless hub refusals repeat endlessly |
| `close_durable_publication` (testing double) 4,096 → 1,048,576 steps: loop fuel for the 2,000-operation law, every step's accounting is still asserted. Kept | — |
| Live `M/📡️spr/🦀️.rs` moved after the stage copied it (one added re-export, `DOCUMENT_BACKBONE_OPERATION_MAXIMUM_PAYLOAD_BYTES`); `carry.py` merges it without conflict, not written | run `carry.py --write` before landing |

## Checked, no finding

- Database fault retirement: one flag per mount, leases of the retired mount cannot close its successor (`Arc::ptr_eq`), one
  `shutdown_step` suffices (`cancel` schedules the runner), all literals of the changed structs are covered.
- Two documents: separate engines, logs and flags.
- Submit pipeline: nothing is remembered as applied before the append succeeds; a durable batch with a failed rotation is acknowledged.
- Test features: `db/testkit` → `db-storage/testkit` gates `FaultStorage` and `DbBackend::Fault`; no exhaustive match on
  `DbBackend` outside the storage crate; the hub law's dev-dependencies resolve in the hub workspace.
- Stage: 354 entries, every base matches its hash, new files absent from live, the 7 missing tree files are the `deletes`,
  no generated or backup files, JSON parses without duplicate keys, no CRLF change. Lost items are the intended removals.
- `blocked_gestures`: causal split, store delegates, `history-view`, kernel clock and wording.

Read: the diffs of WAL, database engine and mount, hub socket, inference preparation and close, causal journal, applied log,
bundle and atomic ingest, the fault laws' imports against the hub testkit. Not read: TypeScript and shells (reviewer 4's last
section taken as reported), the sync actors and workers of review 3, plugin crates beyond `history-view`, the `db` Rust fault
laws line by line.

## Compile list for the coordinator, in order

Refresh locks first. "Likely" marks where I expect the first errors.

1. `semio-framework-replication-edit`, `-mutation`, `-conflict`, `-causal` (**likely**: fixed slots, journal borrows; run its unit
   tests first), `-history`, `semio-framework-replication`, `semio-framework-kernel-history` (tests: multiuser-notices)
2. `semio-os-spr`, `semio-os-vcs`, store `ledger`, `replay`, `text-io`, `command`, `one-item`, `paged-one-item`
3. `semio-os-store-engine-core`, `-engine-live`, `-engine-bundle` (**likely**: `retire_causal_envelope`, `refuse_insertion`),
   `-engine-derived`, `-engine-checkpoint-graph`, `-engine` (**likely**: `settle_conflicts` set types, restored delegates),
   then initialization and config
4. testing doubles and prelude; `semio-os-store-sync-tests-2`, then `os-store-tests-03` (bin-03, the new dismissed law), `-05`
5. `semio-os-store-sync` (tests), `-sync-native`, wasm32 actor
6. `db` artifact contract, `semio-os-kernel-db-wal` (fail-stop laws unchanged), `-db-storage`, `-db-artifact-engine`
   (tests), `-db-engine` and `-engine-handle` (**likely**: fault laws)
7. hub: document socket, `semio-hub-open-plan-laws` (**likely**: new feature edge, `db::storage` paths, `SinkExt`), inference
   runtime (**likely**: `commit-turns` and `retire_faulted_document` must stay `Send` in the spawned task)
8. plugin crates (reactor app, runtime instances, exchange, instance), MCP (schema, port, workspace, dispatch, capabilities,
   gateway, with tests), wgpu (shell-vocab, shell-history, shell-prefs, shell-session, shell-sync, shell-actions,
   program-bridge), native then wasm32

Run first: causal unit → `os-store-sync-tests-2` → store gesture-travel and bin-03 → `db` artifact engine and engine laws →
hub open-plan laws.
