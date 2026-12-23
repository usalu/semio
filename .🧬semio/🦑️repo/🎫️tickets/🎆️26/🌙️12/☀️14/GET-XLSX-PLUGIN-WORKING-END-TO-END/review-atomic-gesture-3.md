# Atomic gesture stage, review 3: sync, worker, db submit, hub (2026-12-23)

Nothing was compiled. `M` = `🧰️framework/🛍️products/💻️os/🔨️modules`; line numbers are of the stage `tree` after the fixes.

## Fixed (stage only)

| File:line | Wrong | Fix |
|---|---|---|
| `M/🛢️db/🗿️artifact/⚙️engine/🚦️engine-submit-pipeline/🦀️.rs:59,146` (+ `⚙️config-index…:60`, `🌱️engine-lifecycle:312`, `🧾️wal-batch…:312`) | A failed state rollback set `unsound` and refused every write "until reopen". Nothing reopens while a socket holds the handle, so the document stayed blocked and authors resent forever | The engine keeps the checkpoint (`unrestored`) and restores it at the next write before anything else; `restore` borrows it |
| `M/🏪️store/🔄️sync/🖥️native/🎭️actor/📁️actor-folder-persistence-and-watcher/🦀️.rs:195` (+ `🔌️actor-socket-types…:228`, `🎬️actor-construction…:95`) | Held gesture members: two linear scans with id parsing per arriving member, quadratic for a large gesture | Map by `(gesture, count)` of members ordered by id |
| `M/🏪️store/🔄️sync/🔌️document-socket-link-and-echo-suppression/🦀️.rs:207` | `leading_batch` cloned and encoded the whole outbox for every batch sent | Only the first 8192 envelopes, extended to the end of the gesture there |

## Answers to the named checks

| Check | Result |
|---|---|
| Failed log write and rollback | Rollback is right: nothing is recorded as applied before the append succeeds. But see doubt 1 |
| What reopens the engine after a storage fault | **Nothing in the hub.** `db::Database` remounts only after the last `ArtifactHandle` drops |
| One batch in flight | No deadlock found: every `Commands` frame the hub reads gets an `Ack` or the socket closes (then `requeue_pending_batches`); a committed echo settles a lost Ack; a resend keeps order. Throughput is one batch per round trip, the outbox coalesces |
| Transient / definitive | `DbError::is_transient` → `hub.unavailable` → kept and resent (no give-up); everything else, including `hub.gesture-incomplete`, withdraws with dependents |
| Gesture held incomplete, author never returns | Hub path cannot produce one (batches are whole, admission refuses parts). Folder or peer path: the DAG and `held_members` wait for ever; nothing is applied or persisted; the UI names it (part C) |
| Existing tests expecting two frames without an Ack | None found (actor unit laws, mock hub, parity corpus, echo pins) |

## Doubts

| # | Doubt | What decides it |
|---|---|---|
| 1 | A failed append or sync poisons the WAL segment (`M/🛢️db/📝️wal/🦀️.rs`, `commit_and_flush` → `poison`, then `ensure_open` → `Closed`). `Closed` is transient, so every author resends for ever while any socket keeps the document mounted. The poisoning is older than the stage; the stage's law `a failed log write…` asserts exactly this and reopens by hand | Likely real; needs a design, not a patch: the database must retire a mount whose engine answers `Closed` (and the hub close that document's sockets), or the authority reopens from the log itself (a sync failure after a successful append may leave the transaction in the log, so state must be rematerialized) |
| 2 | While `unrestored`, queries, snapshots and compaction still read the uncommitted values until the next write | Fault-inject `restore`, then snapshot |
| 3 | `require_artifact_rebootstrap` clears `known_op_ids` (`🔗️actor-hub-link…:67`) but not `held_members`; a later sibling could append a gesture the new baseline already holds | Law: half a folder+hub gesture, rebootstrap, rest |
| 4 | TypeScript batches at most 16 envelopes, Rust fills to the byte cut (older than the stage) | Intent |
| 5 | A gesture above the backbone limits (8192 envelopes, payload bytes) is refused at the hub as `hub.batch-limit`; only the store's pre-check (`EditTooLarge`) avoids recording it first | The gesture-travel law, compiled |

## Actor `local` without a hub (read only)

- **Edits do not collide.** Edit and operation ids are `hash(clock.actor, sequence, content)`, and `clock.actor` is fresh entropy per store instance (`🏗️initialization/🏃️runtime/📥️lifted/🧾️document/🦀️.rs`, `fresh_replica_clock`; used also when a document is loaded, `🌱️runtime-seed-construction…:127`); `merge`/`tick` keep it. The actor string is not part of the identity. Exception not traced: a durable committer's stamped clock replaces the local one.
- **Own and foreign are indistinguishable.** `edit_is_local` compares only the actor string (`📒️store-log-operations/🦀️.rs:661`), so B's undo takes A's latest edit and B's redo can reinstate A's; the fold's foreign-`Revert` refusal cannot help. Nothing is destroyed (redo brings it back), but A is not asked. This is **older than the stage**: live `redo_position` already filters by `edit_is_local`; the stage only adds the has-effect filter.
- Separate from identity: if two writers overwrite the folder archive, the loser's replica reloads from the folder and drops its operations with the warning `externalHistoryReplaced` (`📁️actor-folder…:327`), also older than the stage.
- Not traced: who passes `local` in folder mode (taken from the coordinator).

## Read

All stage diffs under `🔄️sync`, `👷️worker`, `🛢️db` (engine, contract, laws), the MCP hub relay, the gesture-travel, transient-retry and sync unit laws; live hub `🔌️document-socket` (command path and `🧱️types`), `ensure_document`, the db mount/unmount path, `ArtifactWal`, parity corpus, sync test frame expectations.

Not read: wasm bootstrap paths untouched by the stage, `🧾️member-commit` and durable-group writers beyond their `submit` calls, hub tests, `🔙️refused-withdrawal` and store Rust gesture laws in full, TypeScript type check.

## Verified by running

- `rustfmt` parses copies of the 8 edited Rust files (0 errors).
- `python -I …/🧺️gesture-admission-oracle/🐍️.py` → ok.
- `bun test` in the stage: `🧺️transient-retry.test.ts` 2 pass, `🧺️gesture-travel.test.ts` 4 pass.

## Compile first

`semio-framework-replication` (`-edit`, `-causal`) → `semio-os-spr` → store engine crates → `semio-os-store-sync` → `-sync-native` and the wasm actor (wasm target) → `db` contract and artifact engine (with its unit tests) → `db` engine → hub → MCP gateway.

## Built afterwards (2026-12-23): log fault recovery and held members (stage only, not compiled)

Doubts 1 and 3 above are addressed by this; `M` as above.

| Part | Behaviour | Where |
|---|---|---|
| Log writer | Any failure after the first framed record poisons the segment (before, an admission refusal could leave a half transaction to leave with the next commit). A failed sync keeps the durable length. `is_faulted`, `discard_unflushed`, `take_durable_before_fault` | `M/🛢️db/📝️wal/🦀️.rs` |
| Engine | A refused batch is cut back off the log (only if nothing was pending before it); a batch already durable when rotation failed is committed and acknowledged; a faulted log raises `log_faulted` (also from the durable-group append, which keeps its uncertain outcome and is not cut) | `🚦️engine-submit-pipeline`, `⚙️config-index-backlog…`, `↩️engine-undo-durable-group…` |
| Database | The next `ensure_document`/`document` retires a faulted mount: slot → `Closing`, actor stopped, so the new mount does not wait for handles still held elsewhere. `ArtifactHandle::log_faulted` | `M/🛢️db/⚙️engine/{🔓️database-open-and-mount,🧱️catalog-codec,🎫️handle/🤝️artifact-handle}` |
| Hub | The committing socket gets its `Ack`, then `1013 document-log-unavailable`; every other socket of the document within one authorization tick (1 s). A transient mount failure closes the same way instead of sending a raw `storage` error frame | `🌎️hub/🏗️bootstrap/🔌️document-socket/🦀️.rs` |
| Clients | No change needed for the close: native, wasm and TS requeue the outbox in front and back off. The resend is paced by the transient retry (250 ms to 5 s), so a persisting fault does not spin | |
| Rebootstrap | Native forgets held gesture members and their echo suppression. wasm and the TS worker hold no members (checked: no such state), nothing to clear | `🔗️actor-hub-link-and-bootstrap` |

Laws: corpus `M/🛢️db/🧪️tests/🧫️fixtures/🩹️log-fault-recovery`, oracle `…/🩹️log-fault-recovery-oracle/🐍️.py` (ran: ok), Rust law
`M/🛢️db/⚙️engine/🧪️tests/🔬️unit/🩹️log-fault-recovery-laws` (faults at append, sync, rollback, twice in a row; two clients),
`a_rebootstrap_forgets_held_gesture_members` in the sync unit tests. `FaultScript` gained `fail_truncate`. The Rust laws have not
run; `rustfmt` parses the 12 touched Rust files. Extra targets: `semio-os-kernel-db-wal` (its fail-stop laws must stay as they
are), `-db-storage`, `-db-engine`, `-db-engine-handle`, hub.

### Limits, for the next reviewer

- If the cut itself fails (second fault), the refused batch stays in the log and is replayed at the next mount: unacknowledged yet
  committed. Nothing is applied twice; the author's resend is acknowledged, others receive it in their catch-up.
- A failed `fsync` followed by a successful cut relies on the backend honouring `truncate_tail` + `sync` after the failure.
- Hub parts that keep one handle for long (the inference committer's mounted document) are refused as transient until they open
  the document again; they were not changed. Check-in and MCP go through fresh handles or sockets (MCP is a socket client; the
  check-in job was not traced further).
- The hub law over a real socket (fault → `Ack` → 1013 → reconnect → resend) is not written; the database law covers the mount.
- No new UI text: the user sees the existing reconnecting/offline state with pending edits. Whether that state says "not saved" in
  both languages was not checked.
- Found on the way, older than the stage and not fixed: the native actor keeps `applied_op_ids` across a rebootstrap, so an
  operation of the catch-up tail that was applied before the rebuild is suppressed as an echo and never reaches the rebuilt store.

## Second follow-up (2026-12-23): echo set, long-lived handles, user text, socket law (stage only, not compiled)

### Echo suppression is rebuilt with the document state (closes the lost catch-up operations)

`rebuilt_echo_set(held by the new state, unacknowledged)`; native `describe_state` also sets `known_op_ids` and lets held
gesture members go. Called on rebootstrap, canonical install, checkpoint seed and external folder replacement (native);
rebootstrap and install (wasm); the TS worker already did it on rebootstrap (`forgetMountedDocument`) and now also in
`installArtifactBootstrap`, which a lagging client reaches without one. Laws: corpus `🧫️rebuilt-echo-set`, oracle (ran: ok),
`🪞️rebuilt-echo-set.test.ts` (ran: 1 pass), Rust law in the sync unit tests. The Rust law exercises the set, settle and admit
functions, not the actor over a socket. The local-save path (`persist_archive`) is left as is: its archive comes from the store.

### Long-lived handle holders

| Holder | Result |
|---|---|
| Document sockets | closed by the hub |
| Inference committer (`GisMapDocumentStoresV1.handle`) | Idle `Ready`/`Published` stores of a faulted mount are retired (`close_turn`) at the next preparation and the document is opened again; once per fault, close steps back off to 1 s; a failing open is the request's error, no loop |
| Committer states with an approval in flight (`Recovery`, `Assembly`, `Journal`, `Verification`, `Publishing`) | **not handled**: they keep their handle, and `Verification`/`Publishing` cannot be closed by `close_turn`. A fault exactly during an approval can leave that document's approvals refused until restart. Needs the committer's owner |
| Check-in job, publication request, member query | one handle per run; the next run opens a fresh one |

No law covers the committer: it needs the approval harness with a fault backend.

### "Not saved on the server yet, kept locally"

The React status line (`🧱️elements/🔄️ShellSync/🟦️.tsx`, `syncStatusLabelV1`) shows `reconnecting… · not saved · 3 pending` /
`verbinde erneut… · nicht gespeichert · 3 ausstehend` (normal level: `unsaved` / `ungespeichert`). It says **not saved**, but not
that the server is what lacks them, nor that they are kept here. Not edited (part C's open files). Proposed: a key
`ui.sync.heldHere` in `🖱️ui/🌐️i18n/🤝️collaboration/🟦️.ts` (and its schema in `📚️I18n`), shown in place of `pending` when
`status.remote.kind !== "live" && status.pendingMutations > 0 && status.writeFailure === undefined`:

| | normal | beginner |
|---|---|---|
| en | `{{count}} not on the server yet` | `{{count}} changes are not saved on the server yet. They are kept on this device and sent when the connection returns.` |
| de | `{{count}} noch nicht auf dem Server` | `{{count}} Änderungen sind noch nicht auf dem Server gespeichert. Sie bleiben auf diesem Gerät und werden gesendet, sobald die Verbindung wieder steht.` |

"Kept on this device" holds for the browser worker (durable outbox; its failure is `edit-not-stored`). The native actor's outbox
is in memory: without a folder binding the beginner sentence must not be used there. The wgpu status line was not checked.

### Hub law over a real socket

`🌎️hub/🧪️tests/🔬️bin-unit/🧭️open-plan/🔬️unit/🩹️log-fault-recovery-laws` (not run): two sockets, failed sync, transient `Ack`, `1013`
on both, reconnect, resend committed once and relayed. It needed `FaultStorage` in the `db` facade (new feature `testkit`) and two
dev-dependencies of `semio-hub-open-plan-laws` (`db`, `semio-hub-refusal`): `Cargo.lock` needs those two edges of that package.
