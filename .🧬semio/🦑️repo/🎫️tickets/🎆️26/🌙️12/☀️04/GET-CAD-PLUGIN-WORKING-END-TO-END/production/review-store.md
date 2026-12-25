# Review of the two framework changes (2026-12-24)

Short names as in `brief.md`. Marks: **[read]** seen in the code, **[assumed]** inferred. Nothing was compiled or run.

## 1. Group publication over a backbone

**A second client does not receive the child.** It receives at most the parent's edit.

| Fact | Evidence [read] |
|---|---|
| The group route announces only the parent | `OS/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/🪆️child-group/🦀️.rs` ends in `announce_member_publication(&mut *self.stores.store, …)`; nothing calls `announce_member_tail_edits` there |
| Every live child edit takes this route | `typed-operation-unit` turns `child_emits` into `owned_child_emits` (`PendingChildGroupPublication`); only the other route, `dispatch_emit_group`, announces member lanes (`📤️emit/🦀️.rs`, `announce_member_tail_edits`) |
| Announcing the child lanes would not help today | `documentBackboneEffectV1` (`🛰️backbone/🔗️binding/🟦️.ts`) throws `actor-document-port.member-lane-unavailable`; native `relay_one_backbone` and the wasm actor return "a composed member requires its exact member transport lane"; the MCP gateway refuses it too |
| A child's creation content never travels | a derived solid puts its whole topology in `ChildEmitGenesis.initial_pack` with **no ops** (`✏️editor/🎭️modes/✏️edit/🛠️tools/🧭️transform/🦀️.rs`, `cad_model_entries_emit`); a peer rebuilds the child with `cad_genesis_child_pack` (`🚪️io/🗺️geometry-import`), which gives the bundled or an **empty** brep |
| Child-only commits send nothing | add, delete, duplicate: `parent_touched == false`, no parent lane |
| Late join is the same | the hub only holds the parent's operations; children are re-derived from genesis |

So for CAD: a second client sees no new objects, moves or deletes, and sees a `CreateBrep` pointing at an empty topology. The author's fix made these commits possible; it did not make them shared.

### Twice or lost
- **Twice:** no path found. `flush_published_apply_batch` clears `publication.outbound` before sending, and `owned_child_committed` stops a second commit. [read]
- **Lost, send failure:** `flush_outbound` takes the queued operations before `send`; a failed send drops them. Same for parent-only edits. [read] Whether the port can fail during a short connection loss was not checked.
- **Error after commit:** if the announce fails, the publish turn returns an error although the commit stands; a user retry would create a second object. [read]
- **Rollback of one leg:** the announce is after the common decision, so no abort follows it. A hub refusal withdraws only the parent edit (`withdraw_refused`), leaving the child orphaned. [read, refusal not traced further]
- **Adoption keeps unsent operations** (`take_outbound`/`author_outbound` in `🗄️durable-group`): correct. [read]

### Undo and redo
- The parent's undo/redo goes through `ArtifactCommand::Undo/Redo` on the parent store, whose command end flushes outbound. [assumed from the flush contract, not traced]
- A child's undo/redo does **not** reach peers: member stores have no backbone and only tail *edits* are ever sent for them, never history transitions. A child-only group undo sends nothing. [read]

### Durable-group refusal
`stage_store_member` (refuses `backbone.is_some()`) is only called by the fixed parent/drawing/value assembly in `🏪️store/🧩️composition/🗄️durable-group`. No plugin or plugin-runtime code builds it (only `ensure_durable_group_idle` is used). Not reachable from CAD. [read]

### Related, older
- `dispatch_emit_group` (agent transactions, the non-mounted lane) does send `Member` messages; on a hub-bound composed document the host would reject them with the errors above. [read, not run]
- `fold_member_inbound` takes the inbound queue and `continue`s past a member that is not yet live while a follow is deferred: those envelopes are dropped. [read]

### Larger work needed (in order)
1. A member lane in the browser worker, native actor, wasm actor, hub storage and bootstrap (late join must get member logs).
2. A way to carry a new child's genesis: a genesis frame on that lane, or plugins emitting content as ops over the derivable genesis (CAD brep has to choose one).
3. Announce child lanes after the group commits, after the parent, only for rows that had a lane (a genesis-only row would otherwise resend nothing or an old edit).
4. Send member history transitions on undo/redo.

Adding step 3 alone now would make every composed commit fail in the browser, so I did not.

## 2. Example history floor

Sound for open, edit, undo, switch, import on one client: own edits, member tails and kept loads all keep the replaced document. [read]

**Fixed:** `holds_work` looked only at the current applied and redo stacks, so edits on another alternative or behind a checked-out checkpoint were replaced without a way back. It now asks the edit ledger (`envelope().vcs.edits`), in `🪆️children/📥️staging/🧵️instance-root/🦀️.rs`. No test for the alternative case.

Remaining:
- A document whose content is all in its genesis or snapshot with no edits (for example compacted, or seeded from a file with an edit-free log) counts as nobody's work. [assumed possible; no producer checked]
- Undo of an import back to an untouched example, then an example switch, discards the redo way to the import, including edits undone inside it. This is ordinary redo truncation.
- A child's *applied* or *redo* tail is checked; other member alternatives are not. [read]
- Second user: the decision is per replica, so an edit not yet received counts as absent. Whether a document load on a shared document reaches peers or the hub at all was not traced; treat switching examples on a shared document as unverified.
- Reload: the picker's way back is shell memory (stated by the author); the document undo survives.

## Tests
- No hub or CAD test covered a composed commit seen by a second client (`📐️cad-authenticated-root` was only listed, `history-and-convergence` converges parent-only edits).
- Added `a_second_client_sees_a_created_object` in `✏️editor/🧪️tests/🔬️unit/🔌️backbone-commits/🦀️.rs` (suite `commands-engagement`). It is `#[ignore]`d with its reason, because it is expected to fail until the work above exists. Not compiled; no third-party cross-check.

## 3. Implementation (follow-up the same day; nothing compiled or run, except the Python fixture oracle)

**Design changed from "larger work needed" above.** No new lane. A new history transition `Members` (tag 8) in the **parent's own log** carries, per composed member: owner path, slot, child id, optional genesis content, and the member's encoded events. Transitions already cross the browser worker, both actors, the MCP gateway, the hub (with its authority and size checks) and persistence, and late join replays them. So no host changed, and no host has to refuse.

| Requirement | How [read] |
|---|---|
| Parent edit, child genesis and operations together | after the group commit `publish_member_events` records the transition, then the parent's announcement flushes both in one batch, the member transition first |
| Late join, reconnect, offline | the transition is in `envelope.transitions`; `apply_member_events` (run by `follow_derivable_children`) folds every one not yet held; a new child is born from the recorded genesis, before the app's derivable one |
| Undo and redo | group history takes each member's authored transitions (`take_unsent_events`) into another `Members` transition; the legacy `dispatch_emit_group` lane publishes the same way |
| Not twice | transition and event ids are deduplicated by the causal graph; the author marks its own transition held |
| Not lost, commit never fails (defect 5) | `flush_outbound` puts unsent envelopes back; `tick_backbone` retries; the group commit only logs a failed announcement |

The member `Backbone` messages have no producer in the plugin runtime any more (`send_member_lane`, `announce_member_*` removed). `BackboneMessage::Member` itself, `send_member_mutations`, the member inbox and `fold_member_inbound` are still there and should be deleted.

Schema and oracle: the corpus `🧫️history-transition` has `members` cases and malformed cases, regenerated and checked by the Python encoder (run, passes). Rust and TypeScript twins extended (not run). There is no separate JSON schema file for transition payloads.

Defect 7: `holds_work` also counts content that arrived by any load other than an example open (`example_incarnation`). Assumes a fresh boot document is incarnation 0 and that the host loads nothing before the boot example on a new session. No new test.

Tests (CAD `backbone-commits`, `#[ignore]` removed, **not run**): live create with undo and redo, late client, commit made offline then connected.

### Open
- **Undo/redo of a group is two batches** (parent transition from the parent's command, then the member transition). A peer can briefly show one without the other, and a disconnect between them delays the second.
- **All or nothing on the receiver is not transactional**: a member event that fails to fold is logged and the parent stays applied.
- Member changes by time-travel supersede and by tool runs are still not published.
- Each member gets its own transition. One whose genesis plus events exceeds `DOCUMENT_BACKBONE_OPERATION_MAXIMUM_PAYLOAD_BYTES` (262,144) is expected to be refused when shared, and a refused edit is withdrawn (assumed, not traced). A large imported brep can reach that; it needs genesis chunking or blob references. 
- No hub or browser two-client scenario was added; the tests use the in-memory backbone.
- Existing laws that count envelopes, transitions or command outputs of composed gestures may now see one more transition.

## 4. Closing the open items (nothing compiled; the Python oracle run and passing)

This supersedes the matching rows under "Open" above.

### 5 MB imported solid, before this pass [read]
The solid's topology sat in one `Members` transition. The host's port admits it (local batch limit 64 MiB), but `withholdUnshareable` / `withhold_unshareable` keep any operation above 262,144 bytes on the device. Peers therefore got the parent's edit and an **empty** brep, with no refusal of the commit. The blob-reference route does not apply: history transitions are in its `INLINE_SCHEMAS` (the authority reads them), and a referenced payload is capped at the same 262,144 bytes. So not "refused and withdrawn", as section 3 guessed.

### Done
- **(1) Ordered parts with a digest.** `split_member_event` / `join_member_event` in the transition codec: slices of at most 196,608 bytes, `part`, `parts`, one BLAKE3 `digest`, at most 1,024 parts (192 MiB). A receiver folds a share only when every part arrived and the digest matches; until then the transitions stay pending. The parts leave before the parent's edit, so the child is not opened half-born. Wire cursor, fold decoder, corpus (new `members-second-part`), Python encoder, TS and Rust twins updated; a split/join law added. Bounded per operation; the assembled share itself is held in memory once.
- **(2) Group undo and redo in one batch.** The parent's backbone is held (`hold_announcements`) while the group history moves, then parent transition and member transitions flush together.
- **(3), partly. Resync and visible report.** A share that does not fold, or whose member is not live, stays pending and is folded again from the log on every later follow pass. `tick_backbone` adds a `plugin.member-events.unapplied` report with an English and German sentence.
- **Defect 5, also on the ordinary command path.** `dispatch`, `dispatch_apply_exact` and `apply_one` no longer return an error when only the announcement failed, and no longer drop unsent events when the next command opens its report.

### Not done
- **(3) The parent's edit is NOT held back** when a member share fails: the parent store has already folded it. Holding both needs the ingest of the parent's batch to be gated on the member shares (store-level: a staged receive across parent and members). What exists is detect, report, retry.
- Whether the shell shows a `MergeReport` message of this kind to the person was not traced, and the bilingual text is one string ("EN … / DE …", as `KEPT_DOCUMENT_DROPPED_MESSAGE`), not a shell label.
- **(4)** Time-travel supersede and tool runs still do not publish member changes.
- **Hub two-client scenario not written.** It needs a running hub and built components, and a scenario nobody has run would claim coverage it does not have.
- While a parent's announcements are held, its inbound queue is not pumped during that one undo.
