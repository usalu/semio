# Nothing is saved that does not open again: the identity guard (2026-12-23)

Patches: `history-id-guard-1223.patch` (live, 60 files) and `history-id-guard-1223-frz.patch` (`~/.frz/bim-1223e` with 0a–0e, 40 files). Nothing was written into live source or the frozen tree.

**State: written by reading. No Rust compiled, no Rust or vitest law run.** Revised by an adversarial review the same day. What ran after it: `rustfmt` parse of every changed Rust file, TypeScript `transpileModule` of every changed TS file, JSON parse, `patch -p1 --dry-run` on both trees; on copies, `history-id-check-live-1223.patch` and `history-open-measure-1223.patch` stack on the live patch without a failed hunk.

`S` = `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store`, `C` = `🧰️framework/🔨️modules/📡️replication/🔗️causal`. Line numbers: live; those of the guard's call sites are of the patched files.

## How opening counts

| Open path | Counts | Evidence |
| --- | --- | --- |
| Replay initializer (store replacement) | every edit id, then every operation id that differs from its edit id; a repeat is refused | `S/🏗️initialization/🔁️replay/🦀️.rs:556-559` |
| Construction and `reset` | the distinct set of the same plus every transition id | `S/⚙️engine/📥️lifted/🏪️store/🌱️runtime-seed-construction-and-owned-close/🦀️.rs:17,44` |
| Backbone attach | operation ids and transition ids into the same graph | `seed_known_events`, `S/⚙️engine/🧱️store-components/…/📒️store-log-operations/🦀️.rs` |
| Editing (before this patch) | operation ids and transition ids only, **no edit ids** | `C/🌱️original-seeds/🦀️.rs:33` |

So a new edit costs 1 (one operation: it is named after its edit) or n + 1. The guard counts the union, `Σ edit_causal_identities + transitions`, i.e. the largest of the open paths. This agrees with the energy table (drag of 500 zones 3,001, multi-edit 501, field edit 1).

**The second 8,192 (`H/🛂️identity/🪪️id/🦀️.rs:105`, row 22 of the capacity design): not on the parent document's open path.** `RetainedHistoryIdV1` is used only by the member-document open (`S/🧩️composition/🚪️open/📜️history/🗂️dictionary/🦀️.rs:324`), whose limits also refuse more than 8,192 records (`…/🏭️operation/🦀️.rs:486`, `…/🗂️dictionary/🦀️.rs:131`). A member is at most 256 KiB, so reaching either needs records of 32 bytes on average; calculated as unreachable, not tested. The guard does not count it.

## The limits

- Local edits: `MUTATION_DAG_EDIT_CAPACITY` = 8,192 − 256.
- Undo, redo, checkpoints, branches, supersessions, remote operations: 8,192. The 256 kept free are a choice of this patch, so that a full document can still be undone. The constant itself is unchanged.

## The choke point

`StoreLog::admit_causal_identities(growth, capacity)` and `admit_edit_identities` (`📒️store-log-operations`). Refusal is the existing `VcsError::HistoryFull` (`history.full`), before anything is recorded. It also counts the causal graph's own occupancy (`MutationDag::applied_len`).

Callers: batched publication preflight (`S/⚙️engine/🧳️bundle/🦀️.rs:376`), group publication (`📚️metadata:15`), `apply_command` (imports and paste arrive here or in the batch path), tool transaction appends and restore, remote batch and remote transitions (hub), conflict accept, history steps (`install_transitions`), checkout branch, history-edit replay publication. No plugin has code for it.

## Remote transitions that wait, and streaming gestures (second pass)

- `StoreLog::admit_causal_identities(growth, waiting, capacity)`: every local admission passes `StoreReplay::waiting_transitions()`, so remote transitions held by a deferred replay count as soon as they are admitted, also beyond the 256 reserve. The history patch and `DocumentExtent` report `ArtifactStore::known_identities()` (history plus waiting). Before, the graph's occupancy caught this only when waiting transitions outnumbered the multi-operation edits.
- A tick that would pass the limit did keep the earlier ticks, but left the transaction OPEN: a release that carried operations was refused too, so the gesture never closed and the document refused other changes until an abort. Now `StoreReplay::admit_gesture_identities` (appending and batched path) commits the open transaction with the kept ticks and answers `VcsError::GestureStopped`; every later publication under that ref is refused with the same, so it stays one edit and ONE undo takes it back. A later abort finds nothing open and keeps the edit.
- Notice `history.gesture-stopped` (EN, DE; Rust and TS tables, shared fixture): the tool stopped, what it did is kept, one Undo takes it back, then the same conditional way out.
- A commit command after the stop, without operations, is answered `toolTransaction.unknown` ("recording has already ended"); the mounted plugin path closes silently.
- Unchanged: when REMOTE edits push a document past 8,192 while a transaction is open, restoring the open edit is refused and the whole gesture is dropped. `frz` has no checkout branch or redo admission, so those two edits are live only.

## Second review (the second pass only; by reading, nothing compiled)

- A streaming gesture whose FIRST tick is refused was not remembered: a smaller later tick or the release recorded the rest of it. Now that ref stays refused with `history.full` and records nothing.
- On the appending (cold `dispatch`) path the forced close queued its announcement and returned before `flush_outbound`: collaborators got the kept edit only with the next command. `dispatch` now sends it with the refusal.
- Laws: both added to `stoppedGesture` (`refusedFirst`).
- Wording: `history.full`, `history.gesture-stopped` and the fill warning's `other` way now name “Save Copy Without History” (both trees); `history-copy-1223.md` lists the texts.

## Undo and redo leave the state alone when refused

Before this patch: a history step recorded the transition and moved the head, and only then could `seed_applied` fail (`🚦️cursor-admission…:196-197,247-251`). Every cause of that refusal (full, duplicate id, id too long, a seed stage in progress) is now checked with `MutationDag::validate_seed` before the first change: `install_transitions` (undo, redo, both the tail step and the fold), the checkout branch, and the deferred adoption. Redo on a checked-out checkpoint checks the count before it releases the checkout.

**Left open:** `dispatch` sends the announcement after the step (`flush_outbound`). If the send fails, the step is done and kept but the call returns an error, and the unsent batches are dropped. By reading, only the host-port backbone can fail there (the channel and memory backbones queue; they fail only when closing). This is not specific to undo and not changed.

## Warning and messages

- One warning from 75 %, in steps of 5, percent of the nearer limit: size, byte limit, room, recorded changes, their limit, what remains (EN, DE). It replaces the byte-only text of 0b (`📏️document-size`). The counts reach the shell in `HistoryPatch.identityCount` / `identityMaximum` (schema first).
- `DocumentExtent` carries `identities` and `identity_maximum` for file actions.
- The one way out is to save the content as a file while the document is open and open it as a new document; the history stays behind. See the next section for who can.

## The way out, and what it is not

- **A save of a copy without history does not exist.** "Save a copy" (guest recovery) and the document archive export keep the history; so do compaction and undo (energy ticket, `history-id-limit.md`).
- The way out is a content export the same plugin reads back. By source scan (an export and an import of its own content; round trips and losses not checked): **with** one: bim, cad, energy, fem, gis, layout, lowpoly, norm, procedural, process, puzzle, raster, remodel, shooting, sourcing, trinity. **Without** one, so a full document there stays readable and takes no more changes: animate, architect, block, dag, demonstrator, draw, flow, forms, imperative, mathematical, note, playbook, reasoning, sequence, space, vcs, wfc, writer. `stdio` not determined (many importers, one shared export command).
- Wording promises nothing it cannot know. The refusal is conditional ("if this editor can save the content as a file and open it again"). The warning uses the direct wording only for an editor that declares a paired Save/Open natural file that does not convert (`naturalFileFormatV1`); by scan only energy does. BIM exports and imports through its own commands, so it gets the conditional wording until it declares that pair.
- Documents already past the limit and closed have no route in the product.

### What building "Save a copy without history" takes (next piece)

1. Guest command: build a fresh envelope from the current head snapshot (`create_document_envelope`, same schema, new document id) and print it with `print_document_pack`; do the same for each owned member; return the `DocumentArchivePack`. Stepped, with progress and cancel like the archive load.
2. Framework action in the shell, offered in the warning, in the `history.full` notice and in the file menu; EN and DE.
3. Laws: the copy opens, its snapshot and members equal the original's, its history is empty, the original is unchanged; also at 8,192 identities.
4. Decide what a hub document does: the copy is a new document, collaborators move over by hand.

## Not covered

- Energy's unmounted law `S/🧪️tests/🧪️history-id-limit` expects 8,192 one-operation edits to be admitted; with the guard it fails as written. Its meaning (opening takes 8,192, refuses 8,193) is in the laws below; do not mount it unchanged.
- `semio-os-store-durable-group-tests` already mounts 264,047 bytes (limit 262,144) without this patch; the laws are therefore in `semio-os-store-tests-07`.
- A peer's operations past 8,192 are refused on the receiving replica, which then differs from the sender. The hub server does not count; it should refuse the command.
- The wgpu shell shows the refusal but not the warning.
- The warning needs a shell persistence pass (open document); a program that is not an open document only gets the refusal.
- Documents below 8,192 can still be refused by other walls (`live-base/history-id-check-1223.md`: replay lists, transition list).
- Cost, by reading: the graph stages each new identity by scanning the applied list one entry per step, so a large gesture near the limit takes millions of steps. Not changed, not measured.
- The guard adds one pass over all edits per edit, remote batch and history patch (at most about 8,000 entries).

## Faults the review fixed

| Fault | Effect | Fix |
| --- | --- | --- |
| A remote batch installs its causal graph, then admits its transitions against `max(history, graph)` plus their count | they were counted twice; refusal after the edits were committed (half state) | that admission counts the history only |
| A waiting (deferred) step or remote transitions were not counted when the step was adopted or a remote batch admitted | more than 8,192 identities could be saved | both count them |
| The batched path counted the whole history on every turn of the preparation | time per gesture grew with history times turns | counted once, before publishing |
| Laws mounted in a crate over its source limit | the source boundary check | moved to `semio-os-store-tests-07` |

The first two have no law: they need a deferred replay at the limit.

## Laws

| Law | Where |
| --- | --- |
| graph opens 8,191 and 8,192, refuses 8,193; identity costs; limit −1, limit, limit +1 | `C/🧪️tests/🔬️unit/🦀️.rs`, fixture `C/🧪️tests/🧫️fixtures/🧫️identity-budget/🔣️.json` |
| the same three documents through the store: save, open in a fresh store (`reset`), compare, at 7,936 and at 8,192 after history steps; refusal records nothing; undo at the limit; a refused history step changes nothing; opening takes 8,192 and refuses 8,193; a batched gesture that would pass the edit limit is refused as a whole | `S/🧪️tests/🧱️identity-limit/🦀️.rs` |
| 280 remote supersessions waiting on a deferred replay refuse a local edit that would fit without them; adoption saves and opens | `S/🧪️tests/🧱️identity-limit/🦀️.rs` (`waitingRemote`) |
| a stopped gesture closes as one edit, refuses later ticks, ONE undo restores; appending and batched path; fault code | the same file (`stoppedGesture`) |
| TS: independent count with `Set` from the same fixture, warning percent and text | `📺️renderer/🧑‍🎨engine/🧪️tests/💾️saved-state/📏️document-size.ts` |

The store laws open through `reset`, not the replay initializer. The whole-gesture law uses the batched path; the others the cold `apply_command` path.

```
repo cargo --lang=en --store=shared --configuration=prototype -- test --locked -p semio-framework-replication-causal opening_seeds
repo cargo --lang=en --store=shared --configuration=prototype -- test --locked -p semio-os-store-tests-07 identity
```
The store-testing prelude now re-exports `FaultFrom` (no new dependency). After this pass: `rustfmt` parse of the changed Rust files (one pre-existing rustfmt-internal trailing-whitespace complaint in `🔄️full-operation`), TS transpile, JSON parse, `patch -p1 --dry-run` on both trees, crate source limits of every crate holding a changed file (all within; `semio-os-store-engine` 256,889 of 262,144 B). `history-copy-1223.patch` fails one hunk on top of this patch (`🪆️children/…/🧵️instance-root`), the same as on the previous guard patch.

TS: the renderer vitest project, file `🧪️tests/💾️saved-state/📏️document-size.ts`. Also touched and worth running: the kernel `history.full` notice laws, the manifest fault-notice fixture, `🧺️list-notices-and-document-load`.

## Composed gestures are admitted as a whole (1 + N)

Problem: a gesture with members is one identity of the owner's edit or history step plus one `Members` transition per member per 192 KiB part. Before, parts were not counted before the commit, the own identity was not counted beside them, streaming releases skipped the check, and a member share could be refused after the commit: other replicas silently missed it.

**Rule now.** `ArtifactStore::reserve_gesture_identities(transaction, own, members, capacity)` admits `own + members` before anything commits, or refuses the gesture with `history.full`. The room is held in `StoreLog::identity_ledger` (`causal::IdentityLedger`), which every admission counts, also remote batches, remote transitions and deferred adoption. It returns a `causal::IdentityReservation` (RAII: dropping it gives the room back). `record_member_events`, `publish_member_events` and `publish_member_history` require it. The caller spends the own part right before the edit or step that records it.

| Path | `members` (upper bound) | Capacity |
| --- | --- | --- |
| Composed dispatch (`dispatch_emit_group`, also transaction commit) | `MemberEvent::parts_bound` of each child's genesis and operation bytes, 16 KiB envelope overhead each | 7,936 |
| Mounted private group (check directly before `group.commit`) | the same, from the typed source; operation bytes unknown, so the per-operation ceiling each (2 parts for a one-operation member; at most 64 members), widened before the commit by `MemberEvent::parts_excess` of the encoded operations the prepared receipts carry | 7,936 |
| Group undo / redo (before anything moves) | one per member whose tail carries the group | 8,192 |

A release of an open tool transaction that does not fit closes with the kept ticks (`history.gesture-stopped`), as a refused tick does.

**Typed, and where it is only a law or weaker**
- A member record cannot be called without a reservation, and within it is never refused for room. That the reservation is large enough rests on the bound (law: `parts_bound >= split_member_event().len()`); a record past it falls back to the ordinary admission at 8,192.
- Sequential composed dispatch: a remote change pumped by the parent's own apply, after the own part is spent, can still take that one identity. The parent apply is then refused and `dispatch_group` compensates the members: the whole gesture is refused, nothing is announced. Group undo/redo holds announcements, so nothing arrives in between.
- Mounted path: a parent edit already counted by the graph before the commit is counted twice in `own` (refuses earlier, never later).
- Other causes of a failing member record (history shape, duplicate id) are unchanged.

**The frozen patch is unchanged.** In `~/.frz/bim-1223e` members are not counted in the owner's store: `send_member_lane` (`🔌️plugin/🧵️instance/🪆️children/📥️staging/🚪️ingress/🦀️.rs:209-217`) sends a member's events as `BackboneMessage::Member` (`🏪️store/…/🗑️store-wire-scratch-owner-and-fold-history/🦀️.rs:78-91`) without recording anything in the owner's log, and `HistoryTransition::Members` does not exist there. A gesture with members takes only the owner's edit identities; each member store admits its own. N is 0.

**Run-time check of the need (third review).** Composed dispatch: before anything commits, `member_parts` is computed from the encoded operations themselves and, under a tool transaction, the member's tail edit that the announcement repeats. Mounted group: the encoded operations exist only as prepared receipts, so the reservation moved behind `take_final` and before `group.commit`; it asks for the typed bound plus `parts_excess` (an operation above 245,760 B was uncounted before). Either way a refusal is the whole gesture, before the commit. Law `an_oversized_operation_widens_the_reservation_before_the_commit` (row `oversizedOperation`).

**Test crates over or at their limit, moved in this patch** (no `unitLimits` row exists for either):
- `semio-os-store-engine` test: the test-fixture support `replay_census` is now the crate `semio-os-store-engine-replay-census` (`⚙️engine/🧮️replay-census`), an optional dependency of the engine's `replay-census` feature, re-exported at the same path. 261,677 → 256,369 B. It holds no test.
- `semio-framework-replication-history` test: the rejection laws are mounted by `semio-framework-replication-history-tests` (same file, same function names, module `rejection_laws`). 276,824 → 261,864 B (280 spare; the lib is the same size). Companion test: 131,170 B.

**Also fixed:** `MEMBER_PART_BYTES` was re-exported by neither the replication facade nor `spr`, so the store law naming it did not compile.

Laws (`S/🧪️tests/🧱️identity-limit`, fixture rows `composedGestures`, `waitingGestures`): one identity short of 1+N, exactly 1+N, N = 0 with and without room, two gestures waiting, a remote transition between reservation and commit; each ends with two replicas holding the same document. No law drives the plugin-level paths (dispatch, mounted group, group history) at the limit.

## Apply order (live, `patch -p1 --binary -E -F0`)

`history-id-guard-1223.patch` → `split-durable-group-1223.patch` → `history-copy-1223.patch` → `history-rescue-1223.patch` (→ `history-rescue-rest-1223.patch` also stacks). `-E` removes `⚙️engine/📥️lifted/🏪️store/replay-census.rs`, which Apple `patch` otherwise leaves empty. Verified on a fresh copy of the touched live files; no `.rej`, no `.orig`. Before the build: the registry rows of `registry-rows-1223.md` (workspace member, `Cargo.lock`).

Frozen: `history-id-guard-1223-frz.patch` → `history-copy-1223-frz.patch` → `history-rescue-1223-frz.patch` (stacks on copies of the frozen files; engine test 248,993 B, history test 260,392 B).

Sizes after the live stack: `semio-os-store-engine` lib 256,272 / test 256,369; `semio-framework-replication-history` 261,864; `semio-plugin-instance-typed-ops` 259,156; `semio-plugin-instance-dispatch` 214,017 (limit 262,144).
