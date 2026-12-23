# 🔎️ Review: oversized (unshareable) edits — 2026-12-23

Independent read-only review of the source. No source edits, no cargo, no git mutations.

Paths are relative to `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store` unless they start with `🧰️`. `W` = `👷️worker`, `N` = `🔄️sync/🖥️native/🎭️actor`.

**Verdict:** not safe to ship. The send filter works. Keeping, replaying, undoing and clearing the kept-back edits does not.

Evidence level: the TS local-only test passes (2/2) only with the missing module of F0 stubbed from the scratchpad. Everything else is from reading the code. No scenario below was reproduced by a run, and the Rust was not compiled.

## F0 — Blocker: the browser worker does not load

`W/🫥️payload-transfer/🚚️document/🟦️.ts:13` imports `../🟦️.ts`. `W/🫥️payload-transfer/` contains only `🚚️document/`.

`bun test ./…/📮️hub-outbox/🧪️tests/🏠️local-only/🟦️.test.ts` fails with `Cannot find module '../🟦️.ts'`: 0 pass, 1 fail. `📮️hub-outbox/🟦️.ts:13` imports this file, so the whole worker graph is affected. It may be another worker's unfinished change. It was still missing about two hours after the folder's timestamp.

## F1 — Critical: 64 kept-back operations make the browser hub document unopenable (Q2)

- `W/🌉️wire-bridge/🟦️.ts:164-165`: `localOnlyBackbone` builds one message per kept-back operation.
- `W/🚀️artifact-bootstrap/🟦️.ts:308-309`: all of them, plus the outbox and atomic messages, go into `installColdPair`.
- `W/🧷️actor-reservation/🧊️cold-pair-transfer/🟦️.ts:24` and `📬️document-backbone/🟦️.ts:135-137`: each is retained before binding. It throws `actor-document-port.capacity` at 64 messages (`🧰️framework/🔨️modules/📡️replication/🟦️.ts:260-263`) or 128 MiB.
- Kept-back entries are never removed (F5), and every reload restores them (`📮️hub-outbox/🔁️restore/🟦️.ts:78-80`).

Scenario: a user pastes large images over a few sessions, undoing some. Each undo and each dependent checkpoint adds an entry. At entry 64, or at three images of about 45 MiB, every bootstrap throws. It throws again after each reload, because IndexedDB holds the entries. The only way out is deleting the outbox, which destroys the only copy.

## F2 — Critical: restart or rebuild loses the edit, or hides it from its author (Q1, Q6)

a. **Browser-wasm Rust actor:** `local_only` is a `Vec` in memory only (`🔄️sync/🌐️wasm/🎭️actor/🎛️wasm-actor-state-status-and-connect/🦀️.rs:115`). A reload loses the edit. `reseed_hub_document` (`…/🚇️wasm-actor-relay-and-bootstrap/🦀️.rs:184-192`) re-emits only the outbox, so a rebuild also drops it from the document. I did not check whether any product still ships this actor.

b. **Native, hub binding without a data dir:** `persist_operations` returns early (`N/📁️actor-folder-persistence-and-watcher/🦀️.rs:204-206`). `HubOutbox` (`🔄️sync/📤️hub-outbox`) has no user in the actor. The edit is memory-only, and quitting loses it while the notice said it was saved here.

c. **Native with a folder, restart:** `setup` calls `restore_local_only` (`N/🎬️actor-construction-drive-and-commands/🦀️.rs:380`), which only fills the list. Nothing emits the operations to the guest. The wgpu shell seeds the guest from the hub pair, which lacks them (`📎️sync-attach-and-open/🦀️.rs`, `open_document`). Result: the notice shows, and the image is gone from the screen.

d. **Native rebootstrap, hub-space guest:** `install_artifact_bootstrap` emits an archive without the edit (`N/🔗️actor-hub-link-and-bootstrap/🦀️.rs:351`). It then pushes `local_only` only into `self.remote` (`:386`), not as a `DocumentBackbone` event. `reseed_hub_document` emits `RemoteMutations` (`…/🎬️…/🦀️.rs:159`), while hub-space documents are fed by `DocumentBackbone` (`deliver_remote_operations`). The outbox already had this gap. For local-only edits it is permanent, because no hub echo ever repairs it.

e. **Native crash window:** both rebuild paths overwrite the folder with the hub pair first and append the kept-back operations afterwards: `:330` then `:358`, and `…/🎬️…/🦀️.rs:190` (`commit_archive`) then `:157`. A crash or kill between the two writes leaves the only durable copy destroyed. `require_artifact_rebootstrap` sets `current_archive = None` (`:63`), so the rollback on a failed push has nothing to restore. The fix is one atomic write of pair plus kept-back operations.

f. **Browser, crash mid-edit:** `withholdUnshareable` removes the operation from `pendingMutations` and publishes status before the IndexedDB transaction commits (`📮️hub-outbox/🟦️.ts:230-235`). The status reads "settled" with nothing durable yet.

g. **Browser, no durable writer:** this happens without IndexedDB, or when the session user cannot be resolved (`🔁️restore/🟦️.ts:99`). The notice still says "it is only saved here", but it is saved nowhere. The append is a silent no-op (`durableWriters.get(state)?`).

## F3 — High: undo of a kept-back edit corrupts others' state and never settles (Q3)

`Revert` depends on all mutation ids of the edit (`⚙️engine/📥️lifted/🏪️store/↩️supersede-undo-redo-and-backbone-pump/🦀️.rs:211-217`). Any one kept-back id holds the whole transition (`📮️hub-outbox/🟦️.ts:217`; Rust `withhold_unshareable`).

- **Single oversized op:** others get nothing, which is correct. The author's undo is added to the kept-back list, so the count rises from 1 to 2 and the notice stays, although nothing differs anymore. Redo makes it 3.
- **Edit with several ops, one oversized** (for example "add layer" + "fill pixels"): the small ops were already sent. Their undo is held. Others keep the layer forever and the author does not have it. This is permanent divergence, and the notice text does not describe it.
- `Supersede` has the same problem, since its dependencies are all its targets (`:136`).

## F4 — High: checkpoints are poisoned, while real dependents are not held (Q4)

- A `Commit` depends on every pending mutation id, the parent checkpoint's origin and the alternative's origin (`⚙️engine/🧱️store-components/📥️lifted/🏪️store/📒️store-log-operations/🦀️.rs:498-500`). After one oversized edit, the next commit is held. Every later commit depends on it through the parent, so **no checkpoint, branch or line history is shared again** for that document. Independent edits still flow, but their history does not. Undoing the image does not fix this.
- Ordinary domain edits have **no causal dependencies**: `dependencies: mutation.dependencies()` (`…/📬️store-owners-batch-fold-and-history/🦀️.rs:467`), whose default is empty (`🧰️framework/🔨️modules/📡️replication/🎮️mutation/🦀️.rs:54-56`). I found no override. So "move, rename or paint on the pasted layer" is sent. Others receive operations on an object they never got. The author is not told: the count does not change.
- A transaction or multi-op batch is torn: its small ops are sent and the large one is not.
- The fixture's `undo-of-the-large-one` uses a hand-made dependency. No test covers a real dependent edit, a commit or a multi-op edit.

## F5 — High: the notice never goes away and storage grows without bound (Q2, Q5)

- **No code removes from `localOnly` / `local_only`.**
  - `releaseDocumentBackboneOwnership` explicitly keeps those ids (`📮️hub-outbox/🟦️.ts:175`).
  - `discardUnsavedEdits` never touches them (`W/📁️folder/✍️write/🟦️.ts:152-165`).
  - Undo adds to them (F3).
  - Native `withdraw_refused` does not prune them either, so `keep_local_only` can write a retracted operation back into the folder log.
- Memory: the full payloads stay in the map for the life of the document and are deducted from the retention ledger (`:222-223`), so nothing bounds them. IndexedDB keeps up to 64 MiB per entry indefinitely, and native rewrites them on every rebuild.
- Quota: the writer puts all pending additions into one transaction (`📮️hub-outbox/🗄️durable/🟦️.ts:129-136`). One entry that does not fit makes every later outbox write fail and retry forever, including small shareable edits, which then are not durable.
- Under Q5, once nothing differs (undone, deleted, or replaced by a small version), the notice should disappear. It cannot.

## F6 — Medium: concurrency and hub bootstrap (Q6)

- The hub checkpoint never contains the edit, so a newly joined person, an export or a check-in silently lacks it. Only the author is told.
- After a rebuild, kept-back operations are replayed **before** the outbox, whatever the authoring order (`🚀️artifact-bootstrap/🟦️.ts:308`, `N/…/🔗️…/🦀️.rs:386`), and on top of newer remote state. If a peer deleted or changed the target, the replay is rejected or conflicts, and because the entry is durable this repeats on every open. I did not verify how the guest store treats that rejection.
- Restored kept-back operations are not emitted to the browser actor in order with the tail, and `forgetMountedDocument` (`W/📥️execution-target-read/🟦️.ts:329`) leaves their ids out of the re-noted set.

## F7 — Lower

- `history_edit_from_envelope` stores `inverse: Vec::new()` and drops `references` (`🔄️sync/🧵️backbone-worker-wire-and-history-envelopes/🦀️.rs:211`). After a restart, `restore_local_only` therefore classifies by diff only and loses image references. Store-authored envelopes currently carry an empty inverse anyway (`🧰️framework/🔨️modules/📡️replication/🔗️causal/🦀️.rs:872`), so "diff plus inverse" is effectively "diff" natively. An envelope with a large inverse would be silently forgotten.
- `withholdUnshareable` passes anything without an exact envelope (`:217`), which is the `localMutations` path. An oversized one reaches the hub, is refused and is withdrawn.
- The notice says "This image is too large" for any payload, undo or checkpoint (`ShellHelpers/💾️saved-state/🟦️.ts:22`). The wgpu pill ranks `LocalOnly` above offline and pending (`🎬️shell-actions/🦀️.rs:49`), so it permanently hides both.
- Native `restore_local_only` returns silently on a history decode error.
- Unverified: `spawn_actor` calls `seed_hub_document` before `setup` (`N/⏲️actor-runner-scheduling-terminal-and-spawn/🦀️.rs:345`). With a folder that holds kept-back operations, the seed write probes it as foreign and may latch `externalDivergence`. This needs a restart test with hub and folder bindings.

## Rust compile risk

I found no compile error by inspection. Checked: the new exports, the `Cow` signature, the disjoint field borrows, the imports, the `local_only` field in every `ArtifactSyncStatus` literal found, the `ShellSyncPill` arm and the fixture path. This is no substitute for `cargo check` and the new Rust test.

## Suggested direction

1. Make "kept back" a fold over the log, not an ever-growing side list: an entry leaves when it is reverted or superseded, and the count is derived from effective operations.
2. Decide what a dependent is from the operation's target (created-by or touches), and keep whole edits and transactions together.
3. Keep history transitions shareable by naming only shared ids in them.
4. Replay kept-back operations in one bounded stream, in authored order.
5. Write pair plus kept-back operations atomically, and use `HubOutbox` or the folder log in every actor.

Tests still missing: restart, rebootstrap, undo, redo, commit, multi-op edit, 64 or more entries, and two peers.
