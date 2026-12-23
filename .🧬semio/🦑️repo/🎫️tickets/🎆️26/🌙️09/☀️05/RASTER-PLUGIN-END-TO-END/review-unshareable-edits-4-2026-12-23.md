# 🚫️ Review 4: the later fixes to the refusal of unshareable edits (2026-12-23)

Reviewed: `/private/tmp/r6` against `/private/tmp/r6-base`, later fixes (a) to (d) only. Read only: no source edits, no cargo, no TypeScript run.

**Verdict: do not apply yet.** 1 and 2 block, 3 should be fixed with them.

Paths are under `🧰️framework/🛍️products/💻️os/🔨️modules/`.

## 1. BLOCKER: (c) drops large edits of folder-only documents on reload (TypeScript)

`🏪️store/👷️worker/📮️hub-outbox/🔁️restore/🟦️.ts`, `withoutRefused`, calls `refusesUnshareable` without checking `hubBinding`. The live port does check it (`♻️artifact-lifecycle/🟦️.ts`: `hubBinding(state.config) !== null && …`).

1. A folder-only document takes an edit above 262,144 bytes, which is allowed.
2. `admitLocalMutations` calls `relayMutationsToHub` without a hub too, so `queueOutbox` stores the edit in the durable outbox.
3. The page reloads before the folder has acknowledged it.
4. `restoreFolderOutbox` → `adopt` → `withoutRefused` refuses it as "too large for a shared document".

The edit is never emitted to the program or written to the folder. `r6-base` restored it.

Fix: `if (hubBinding(state.config) === null) return records;` at the top of `withoutRefused`. Law: restore a large row on a folder-only binding.

## 2. BLOCKER: compile error in the MCP tests

`ArtifactSyncStatus.local_only` is removed, but four struct literals still set `local_only: None`:

- `🌉️mcp/🏠️workspace/🧪️tests/🔬️quick/📡️hub-relay-and-workspace-guards/🦀️.rs`, lines 23 and 78
- `🌉️mcp/🏠️workspace/🧪️tests/🔬️quick/🏁️child-heads-hub-commit-and-probe-pack/🦀️.rs`, lines 34 and 42

The patch touches no MCP file.

## 3. HIGH: (d) lets a held unsaved archive overwrite the bootstrapped pair

`install_artifact_bootstrap` now sets `folder_held_hash` to the written pair but leaves `unsaved` as it was.

1. One folder write fails (busy event log, full disk, blob not yet securable), so `unsaved` holds an archive built on the old log.
2. Before the retry is due, a reconnect bootstraps and writes the hub pair.
3. `retry_folder_write` probes, gets `Held`, and `commit_archive(unsaved)` writes the old log back.

The folder and `current_spr` lose the hub operations of the bootstrap. `known_op_ids` still lists them, so nothing writes them again, and no conflict is raised. `r6-base` answered `Foreign` here and reported divergence, so the silent overwrite is new.

## 4. MEDIUM: queued edits are not put back into the folder after a bootstrap

The hub pair replaces the folder log and `known_op_ids = op_ids`. `replay_local_outbox_after_bootstrap` only pushes the outbox to the store, so nothing appends those edits to the folder, not even after the hub accepts them. The status can read persisted while the folder lacks them.

The overwrite predates this change. Before (d), the next write reported divergence; now later edits are appended and nothing is reported.

Fix for 3 and 4, after a successful bootstrap write and after `known_op_ids` and `current_*` are set:

```rust
self.unsaved = None;
let queued = self.outbox.clone();
self.persist_operations(&queued).await;
```

This relies on every unsaved edit of a hub document being in the outbox at that point; confirm that for pending batches. Add a law with a queued edit and one failed folder write before the bootstrap. The current law covers an edit made after it only.

## 5. LOW

- `withoutRefused`: when a group already holds a kept row, `||` short-circuits and `refusesUnshareable` never runs, so the group's other ids are not remembered. A later single that depends on one of them is sent. Call `rememberRefused` for all members of a refused group.
- A folder marked `folder_unshared` raises `closeWithUnsavedState` at the close of every session with an edit, and edits made offline there are never persisted.
- Predates this change: if the first folder read fails, `keep_unshared_folder` never runs (the retry skips the read once `current_pack` is set) and bootstrap writes the folder anyway.

## Checked and found sound

- (a): both folder writers (`persist_write_archive`, bootstrap and its restore) and the reload path honour `folder_unshared`; a skipped write records no `last_written_hash`.
- (b): schema, TypeScript list and union, Rust count, both notice fixtures, React route, wgpu mapping and EN/DE texts all have the eleventh code.
- (d): the hash from `write_archive` matches what `read_archive` returns for both endpoints; a failed delivery restores the held hash.
- No other compile error found by reading.
