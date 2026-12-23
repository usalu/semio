# Batch submit: judging every operation by its own id

Paths below `D` = `🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db`.

## Findings (from reading the source, before the change)

Submit paths: document socket `handle_client_frame` -> `commit_admitted_commands` -> `submit_commands` -> `submit_admitted_batch`
-> `ArtifactHandle::submit` -> runner -> `ArtifactEngine::submit`. The atomic-group path joins at `submit_admitted_batch`.
Undo submits its compensating batch to the same `ArtifactEngine::submit`.

1. Data loss: confirmed. `submit` returned the cached receipt of the batch's last id before looking at the other ids, so
   `[new, known-last]` was answered Accepted and the new operation was dropped. It needs the receipt in the live cache
   (same engine lifetime, last 1024), for example a resend over a new socket.
2. Same socket: the hub recorded committed ids in the socket's replay guard, which refused a whole resent batch (new
   operations included) as `replayed operation`, a permanent refusal.
3. After compaction: retained compaction deleted sealed WAL segments under the snapshot floor. The applied ids are rebuilt
   only from the WAL, so after a reopen a repeat would be applied again. The same deletion also made the reopen count
   commands from the start of the remaining log and take newer commands for snapshot content. Reachable through
   `Database::compact_document` and the db CLI; the hub calls neither today.

## Changes

- `D/🗿️artifact/⚙️engine/🚦️engine-submit-pipeline`: the cached receipt answers only when every id is committed and that
  receipt names all of them. A committed id is refused if diff, inverse, dependencies, line or a named target differ
  (actor and clock are re-stamped by a resend). An id twice in a batch is refused before anything else. The head edit is the
  last newly applied operation. A receipt is remembered only when this submit committed its `command_id`.
- `CommandReceipt.operations` (`Applied` / `AlreadyApplied` per id, batch order): contract, engine facade, `db::document`.
- Hub: relays and names as head only the newly applied operations; no longer records committed ids in the replay guard
  (the engine's per-id dedupe replaces it; budget and authorization are unchanged). `submit_commands` and
  `submit_admitted_batch` lost their `gate` / `committed_before` parameters.
- `D/🗜️compact`: retained compaction never deletes a segment at or after the first one holding history.
- Tests: fixture `D/🗿️artifact/🧪️tests/🧫️fixtures/📬️batch-resubmit`, Rust law
  `D/🗿️artifact/⚙️engine/🧪️tests/🔬️unit/📬️batch-resubmit-laws`, SQLite oracle `D/🗿️artifact/🧪️tests/📬️batch-resubmit-oracle`;
  compaction law in `D/⚙️engine/🧪️tests` now expects no deleted segment and repeats an operation after a reopen; two receipt
  laws compare all fields but `operations`; the hub budget law no longer asserts a replay refusal.

## Proven and not proven

- Run: `bun test ./D/🗿️artifact/🧪️tests/📬️batch-resubmit-oracle/🟦️.ts`, 8 pass, 0 fail. This proves the fixture is
  self-consistent against SQLite, nothing about the Rust.
- Not compiled, not run: all Rust above.
- No test: the hub relay filter over a socket; atomic groups in the new fixture (their rules are unchanged apart from the
  earlier duplicate-id check).

## Not met, needs the replication crate (not edited)

The wire has one outcome per batch (`ServerFrame::Ack` -> `ApplyOutcome`). Accepted is correct for applied and known
operations alike, but the per-operation statement stops at the engine receipt. A refused batch (a new operation with an
unseen dependency, a changed content, a policy refusal) commits nothing and cannot say which of its operations the hub
already holds, so the client rolls those back too. Proposed: `AckStage::Applied` carries
`operations: Vec<{ mutationId, outcome: applied | alreadyApplied | refused }>`, filled on acceptance and refusal; the client
rolls back only `refused` ones. This also needs `DbError` refusals to name the offending id.

## Left open

- A known operation in a mixed batch does not get its original commit's conflicts and messages again.
- The WAL now grows without bound. Truncating it needs snapshots that carry the applied ids with content digests and an
  engine open that restores state from the snapshot.
- `🏪️store/🔄️sync/🔌️document-socket-link-and-echo-suppression` still says in a comment that the hub refuses a resend as a
  replayed operation (other agents' area).

## Build safety

`D` is not in the raster workspace's lock file, so the running compile does not see these edits. To verify: build and test
`semio-os-kernel-db-artifact-engine`, `-db-artifact-contract`, `-db-artifact`, `-db-engine`, `-db-compact`, the `db` facade and the hub crates.
