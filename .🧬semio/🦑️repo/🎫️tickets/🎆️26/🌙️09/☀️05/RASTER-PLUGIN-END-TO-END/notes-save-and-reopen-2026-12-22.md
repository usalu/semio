# Raster: what is saved, reopened and synced (2026-12-22)

`M` = `🧰️framework/🛍️products/💻️os/🔨️modules`, `X` = `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any`.
Everything below is from reading source unless it says "test run". No Rust was compiled or run.

## Outcome

Not met: the editor still accepts edits that cannot be synced, and edits that no folder archive can hold.
One silent loss is fixed (uncompiled): an archive the codec refuses is now reported and leaves the folder unsaved.
The rest needs a change to the shared envelope and history format. Design below; nothing of it is implemented.

## 1. What goes where

- A raster document has no member envelopes. `X/✏️editor/🖥️app/🦀️.rs` (near line 180) declares no child slot for `assets`. The 262,144 member check (`M/🔌️plugin/🗃️document/🗄️document-archive-load/🦀️.rs:667`) therefore does not apply to raster.
- The folder archive is `parent_pack` (the genesis snapshot) plus `parent_spr` (the history log) plus members (`M/📡️spr/🧵️channel/📦️archive/🧬️schema/🦀️.rs`). One ceiling of 16,777,216 bytes covers all of it.
- Image pixels are inline: in the snapshot as base64 RGBA8 on the asset record, and in mutations (add asset, write pixel region) as raw samples. No paged snapshot, media store or child artifact takes them.
- The history log stores forward and inverse bytes of every edit (`M/🏪️store/🚪️io/📝️text/📦️document-spr-pack-and-history-composition/🛂️history-messages-and-persisted-validation/🦀️.rs:375-401`, `write_backwards_section: true`).
- A paint stroke's forward op is its points (two f64 each, so at least 16 bytes per point). Its inverse is `write-pixel-region`: the old RGBA of every changed pixel (`X/🧬️schema/🧬️mutations/🖌️paint-stroke/🦀️.rs`, `inverse`; `🔲write-pixel-region/🦀️.rs:100`), so up to width x height x 4.
- Sync sends one `MutationEnvelope` per edit, with both payloads. A single envelope cannot be split.

## 2. The cases

Limits: hub and backbone message 262,144 bytes (`📡️replication/🚪️io/💾️binary/🔗️causal/🦀️.rs:139-145`, `M/🏪️store/🔗️backbone/🦀️.rs:109,124`); pending 1,048,576; folder archive 16,777,216 (`📚️archive-and-pack-codecs/🦀️.rs:93-107`); plugin reopen reads at most 8,192 history records (`🗄️document-archive-load/🦀️.rs:47-64`).

| Case | Bytes | Synced | Saved in folder |
| --- | --- | --- | --- |
| Stroke of 20,000 points | at least 320,000 forward, plus inverse | no, over 262,144 | yes while the log stays under 16 MiB |
| Stroke of 131,072 points | at least 2,097,152 forward, plus inverse | no | same |
| Any paint, erase or fill changing more than about 65,536 pixels | inverse over 262,144 | no | same |
| 500 strokes of 300 points | forward about 500 x 4,800 = 2.4 MB; inverse 500 x bbox x 4 (200x200 gives 80 MB) | each only if its inverse is under 262,144 | no once the sum passes 16 MiB: about 100 strokes of 200x200 |
| 4000x4000 photo | 64,000,000 raw | no | no |
| 64 layers of 4000x4000 | 4,096,000,000 raw | no | no |

The dirty rectangle, not the point count, dominates. That decides the stroke question: neither paging the points nor a smaller leaf alone holds. A smaller leaf also leaves the inverse, spends history records faster and needs a transaction to undo in one step.

Import accepts an encoded file up to 16 MiB (`X/✏️editor/🎮️commands/📥️import-png/🦀️.rs:7`) and the reserved import output bound is about 872 MB (`🎞️reserved-import/📂️file/🦀️.rs:14`), so nothing at the edit stops a decoded photo that cannot be saved. The 8 MiB command ceiling may refuse a large encoded file earlier; not traced.

## 3. When the user learns

- Sync, over 262,144: the native actor drops the message before it persists or relays it (`M/🏪️store/🔄️sync/🖥️native/🎭️actor/🎬️actor-construction-drive-and-commands/🦀️.rs:~380-403`). The edit stays applied locally. From reading, `decode_document_backbone_message_exact` refuses an over-size message first, so the code is "malformed", not the capacity code. The `LocalMutations` path has no such check and writes the folder. Later edits are saved without the refused one, so a reopened or remote document can differ from the screen.
- Archive over 16 MiB: before this change `persist_spr` and `persist_genesis` discarded the encode error. Nothing was written, nothing was shown, and the op ids were already marked known, so nothing retried. Silent loss at save.
- More than 8,192 records: the folder saves, the reopen is refused. The user learns only at reopen.

## Fixed (uncompiled)

`M/🏪️store/🔄️sync/🖥️native/🎭️actor/`:
- `📁️actor-folder-persistence-and-watcher/🦀️.rs`: both encode errors call `refuse_folder_archive`, which emits conflict `folderArchiveRefused` once. No later log is written, because it would skip the refused edit. A complete archive from the store (`LocalDocumentArchive`) clears the state.
- `📨️actor-hub-frames-acks-and-delivery/🦀️.rs`: status is not persisted and carries `folder-write-failed`, which the shell already words in EN and DE ("The folder refused the write.").
- `🔌️actor-socket-types-bootstrap-control-and-folder-endpoint/🦀️.rs`, `🎬️actor-construction-drive-and-commands/🦀️.rs`: the `folder_overflow` field.

This reports the loss. It does not prevent it: the edit is already accepted, and it is lost if the app closes.

## Tests

- Fixture `M/🏪️store/🧪️tests/🧫️fixtures/🗄️document-archive-authority/🔣️.json`.
- `M/🏪️store/🧪️tests/🗄️document-archive-authority.test.ts`: test run, 2 pass, 14 expects. Covers the TypeScript archive codec at the limit and one byte over, and the fixture arithmetic. It does not cover the Rust actor.
- `the_document_archive_authority_corpus_saves_reopens_and_refuses`, appended to `M/🏪️store/🔄️sync/🧪️tests/🔬️unit/♻️rebootstrap-supersession-refusal-and-presence-corpus-laws/🦀️.rs`: not compiled. Rust codec at and over 16 MiB; hot backbone decode at and over 262,144; folder save and reopen of the two strokes, the 500-stroke session (inverse 4,096 each), a 4 MiB photo payload and 64 layers of 64 KiB; the overflow path.
- The payloads are synthetic bytes of the stated sizes, not real raster encodings. No test reopens through the raster plugin.

## Design: large payloads leave the envelope (not implemented)

1. Schema: an operation payload (`ArtifactDiff.payload`, `InverseMutation.payload`, `OpPayload.binary`) becomes `inline bytes` or `blob {sha256, length}`. Anything over 65,536 bytes spills. Mutation schemas do not change.
2. Blob store: content-addressed files beside the archive, written and fsynced before the log that names them; collected from the set the log references. The store already has a `BlobStore` lane for members to build on.
3. Sync: blobs travel in pages of at most 262,144 bytes, resumable, with progress and cancel, before the envelope that names them is submitted. The hub admits the envelope only when it holds every named blob.
4. Snapshot: image assets become blob references, so the genesis pack stops carrying pixels. This is what the photo and the 64 layers need.
5. Backpressure: refuse at the edit, with an EN and DE notice, when a blob cannot be admitted (size authority, disk full). Raise or page the 8,192 record bound, or checkpoint the log, so a long session reopens.

Why not strip inverses (`write_backwards_section: false`) and derive them by replay: it bounds only the folder, not sync, not forward payloads and not photos.

Affected: the store, spr history, replication envelope, hub db submit, TypeScript wire contracts and worker, and every consumer of the envelope. Plugins whose mutation schemas name binary payloads (grep, not audited): raster, stdio (las, zip, gif, mp4, svg, bcf, binary, xlsx, pdf, idml, docx, png, jpg, tiff, deflate, gltf, semio, bmp), wfc, norm en1998, remodel, puzzle.

## Correction to notes-long-strokes-2026-12-22.md

Its remark that the envelope decode limit may stop a long leaf persisting named the wrong limit. The limits that apply are the 262,144 message and 16 MiB archive above. A 131,072-point stroke paints and undoes locally but does not sync.

## S0 and S1 of the tiled-storage design (2026-12-22, later)

### S0: stopped. The stored inverse bytes are read

Nothing of S0 is implemented. The design's assumption does not hold.

Readers that need them:

1. Refused or transformed batch, the actors undo their own envelopes from the stored inverse:
   - `M/🏪️store/🔄️sync/🌉️wire-bridge-sync-session-and-presence-heartbeat/🦀️.rs:27-44` `rollback_envelope` makes the inverse the forward payload.
   - Native actor `🔄️sync/🖥️native/🎭️actor/📨️actor-hub-frames-acks-and-delivery/🦀️.rs:147,163`.
   - Wasm actor `🔄️sync/🌐️wasm/🎭️actor/📡️wasm-actor-protocol-and-spawn/🦀️.rs:152,165` and `🚇️wasm-actor-relay-and-bootstrap/🦀️.rs:46`.
   - TypeScript worker `M/🏪️store/👷️worker/🌉️wire-bridge/🟦️.ts:197` `rollbackEnvelope`, used by `📮️hub-outbox/🟦️.ts:136`.
   With an empty inverse the rollback has an empty forward payload, so a change the hub refused stays on the author's screen and the replicas diverge.
2. An outbox rebuilt from the folder log (`🧵️backbone-worker-wire-and-history-envelopes/🦀️.rs:172`) takes its inverse from the log, so stripping only the log breaks reader 1 after a restart.
3. GIS inference undo reads a stored inverse (`🌎️hub/💡️inference/🔗️binding/🦀️.rs:75,108`). Not affected if only raster declares derived inverses.
4. Hydration replays applied edits only. Undone edits would keep an empty inverse after reload, and `CursorRevisionAccumulator::edit_digest` hashes the inverse (`M/🏪️store/📒️ledger/🔏️digest/🦀️.rs:24-40`). Whether any durable record compares that digest across a reload was not traced.

Checked and not a blocker: undo and redo are `Revert`/`Reinstate` transitions plus the cached previous projection or a re-fold (`📣️replay-invalidation-announcements-and-transactions/🦀️.rs:196-218`); remote ingest re-folds and adopts its own inverses (`🧳️bundle/🦀️.rs:796,910-915`); duplicate detection compares envelopes built by one function (`🧩️atomic-ingest.rs:69-80`); db undo reads inverses of the path-map schema only; hub submit and check-in only count the bytes.

Smallest alternative (not implemented): **roll a refused edit back by retraction, not by inverse.** `BackboneMessage::Retract` already withdraws refused history transitions from the store and the persisted log without any inverse. Extend it to ordinary edits:
- the store's `retract_transitions` also removes the named edits and re-folds the forwards, with the same dependency closure;
- `persist_retraction` drops the edit records;
- the three actors put refused operations in `retracted` when their inverse is empty, as `refusedBatchCorrection` and `retract_refused_transitions` do for transitions.
Then S0 can proceed as designed. Readers 2 and 4 fall away: nothing rolls back from a rebuilt outbox by inverse, and reader 4 needs one trace of the durable-group digest.

### S1: implemented, Rust uncompiled

- Record bound (`M/🔌️plugin/🗃️document/🗄️document-archive-load/🦀️.rs`): 8,192 replaced by 16,777,216 / 11 = 1,525,201, the number of smallest frames the byte ceiling can hold. A log inside the ceiling is no longer refused for its record count. Fixture `🧫️fixtures/📚️history-records/🔣️.json`, Rust test `archive_history_record_bound_is_derived_from_the_byte_ceiling`, TypeScript `history-records.test.ts`.
- Folder log: new `M/🏪️store/🔄️sync/🖥️native/📥️lifted/🔄️sync/🧹️compaction.rs`. After a save, once superseded bytes exceed both the live bytes and 1 MiB, the log is rewritten to the newest snapshot per document and newest blob per hash, staged, synced and renamed. A writer now locks the file that currently has the log's name, so it cannot append to a replaced file.
- The dev server writes the same file: `M/🧑‍💻dev/🔌️vite-plugins/🗄️backbone-storage/📜️event-log/🟦️.ts` got the same rule, and re-appends when the file was replaced under it.
- Fixture `M/🏪️store/🧪️tests/🧫️fixtures/🧹️folder-event-log-compaction/🔣️.json`; TypeScript `M/🧑‍💻dev/🧪️tests/📜️event-log-stream/event-log-compaction.test.ts`; Rust `the_folder_event_log_compaction_corpus_keeps_the_log_proportional_to_its_live_archives`.
- The earlier authority test read the folder through the wrong storage type; fixed. It gained a 10,000-edit save and reopen case.

Test runs (Bun 1.4.2): compaction and event-log files 5 pass, 49 expects; history records 1 pass, 8 expects; archive authority 2 pass, 15 expects. No Rust compiled or run.

By reading only: every Rust change; the minimum frame size (`📐️format/🦀️.rs:161-186`).

Not met:
- S0, so painting still does not sync past 262,144 bytes and a 500-stroke 200x200 session still passes 16 MiB. The two requested tests (save, reopen, undo of that session; two replicas after strokes, undo, redo) are not written, because they cannot pass without S0.
- No test reopens 10,000 edits through the plugin's retained decoder. Its 32 MiB allocation ceiling may refuse a very large count of small edits before the byte ceiling does; not measured.
- Member histories still stop at 8,192 (`🧩️composition/🚪️open/📜️history/🗂️dictionary/🦀️.rs:131`). Raster has no members.
- The archive itself stays capped at 16 MiB; sealed segments are S10.
- The TypeScript writer has no file lock. An append racing a native rewrite in the instant before the rename can still be lost, as two unlocked appends can today.
- On Windows a rewrite is skipped while another handle holds the log; it happens at a later save.

## Refused edits are withdrawn by id; S0 not started (2026-12-22)

### Digest over undone edits (finding and decision)

The revision identity does hash inverse operations: `🏪️store/📒️ledger/🦀️.rs` (`revision_value`, `EditDigestChains`), `📒️ledger/🔏️digest/🦀️.rs` (`NativeEditDigest`), both `🧵️canonical-edit/🦀️.rs` (the `inverse` member of the edit node) and `🧵️operation-wire` (`original_history_digest`). Redo records use it too. Today every inverse is in the log and on the wire, so replicas agree.

Decision for S0: **identity never covers inverses, for any mutation kind.** Inverses are derived from base and forward, so a replica that reloaded or received an edit without them must get the same identity as the author. Making this depend on the mutation's property is not possible at the digest sites, which know `M` but not the snapshot type `P` of `Mutation<P>`. The smallest form that renumbers no cursor: every site above reads an empty inverse list. **No digest code has been changed**, because nothing omits inverses yet.

### Withdrawal (implemented, Rust uncompiled)

- `BackboneMessage::Retract { mutation_ids }` now names ordinary operations as well as transitions. The store removes them, drops emptied edits, trims partly refused coalesced edits, replays the rest and forgets the ids in the causal DAG (`MutationDag::forget_applied`). Transitions that depend on a withdrawn operation go with it. The stored inverse is never applied.
- A later edit that no longer applies stays in history, carries its replay message, and the pump returns it as a `MergeReport`.
- `withdraw_history_from_spr` (was `retract_history_transitions_from_spr`) does the same on the folder log.
- Native and wasm actors: `withdraw_refused`. TS worker: `refusedBatchWithdrawal`. `rollback_envelope`/`rollbackEnvelope` are deleted.
- Shared corpus `🏪️store/🧪️tests/🧫️fixtures/🔙️refused-withdrawal/🔣️.json`: refused edit in the middle of three, later edits replaying, one operation of a coalesced edit, undo and redo afterwards. Read by `🧪️supersede-replay/🔙️refused-withdrawal-laws/🦀️.rs` (author and hub compared by content SHA-256, **not compiled**) and by `🧪️tests/🔙️refused-withdrawal.test.ts` (`node:crypto`, 2 pass).

### Replay cost

A withdrawal replays from the nearest in-memory prefix-ring snapshot at or before the first withdrawn position (removing the tail uses the tail cache). No persisted checkpoint is used; none exists for this. After a restart, hydration replays from the start.

### Not met

- **S0 is not implemented.** Inverses are still in log and wire. It touches identity, the log codec, the text form, the wire cursor, the sync envelope, plugin emit, TS codecs and the GIS property, and without a compiler a missed site would make replicas disagree silently. It needs a worker that can build.
- The `sync.edit-too-large` refusal (EN/DE) belongs to S0 and is not there.
- The 500-stroke save/reopen/undo test and the strokes/undo/redo convergence test are not written; they depend on S0.
- No test for an outbox rebuilt after a restart (it takes the same ack path, with ids persisted in `op_id`), or for the report when a later edit cannot apply.

### Known gaps (from reading)

- A commit that lists a withdrawn edit id without depending on its mutation could fail to fold; the store then restores itself and returns an error.
- A folder peer that already read a withdrawn edit keeps it.
- Outbox envelopes of transitions retracted by dependency stay queued; the hub refuses them and they are withdrawn then.
- A partly withdrawn edit moves to the end of the ledger.

## Second pass: law suites, missing tests, gaps, S0 edit list (2026-12-22)

### The 16 failing worker law tests

- **15: the channel change 25 to 26 was half published.** TypeScript constants and Rust said 26; schema consts and fixtures said 25. Ran `channel-version generate` (5 files), then hand-derived what it refuses: `🧭️document-open-plan-v1.json`, `🌐️browser-document-open-v1.json` (catalog hex and generation id), `🔏️document-execution-target-lease-v1/🔣️.json` (Pack-encoded `descriptorHex`, its SHA-256, generation id), and the unregistered commit-witness exchange schema. The old catalog hex and ids were first reproduced from the old data.
- **1: stale fixture** `🪟️browser-actor-command-windows-v1.json`: split window instances are now admitted when the view names them, so the refusal is "command view owner mismatch". Added the admitted row.
- None came from the withdrawal change. The suites then passed 102/102, and 131/131 with the new test and three parity files. In between, `retains the exact bootstrap owner` failed twice while another agent was editing `📡️hub-frames` (`await restoreHubOutbox` before bootstrap adds a turn); it passes now.

`channel-version check` still has findings outside these suites:
- Derived, need their owner: hub `🔗️compiled-dependencies`, `🧬️stdio-gis-bootstrap`, `🧊️gis-map-frozen-binding-v1`; host `🧪️testing/🧩️component/🔣️.json`.
- Guest-linked: `🧪️testing/⚖️scale/🦀️.rs` (needs `--guest` inside a landing window).
- Census bookkeeping: unregistered or miscounted literals in test files (some deliberately 25 or 1), `🧱️generation-stage`, the plugin action-handoff schema.

### New tests

- Outbox rebuilt after a restart, then refused: `🧪️tests/📨️document-backbone-batches/🟦️.ts` (passes).
- A later edit that cannot apply: Rust law in `🔙️refused-withdrawal-laws` (**not compiled**); notice decision `⚖️merge-notice/🧪️tests/merge-notice.test.ts` (passes).
- Queued dependents: the TS law above and a Rust law in the sync `♻️rebootstrap…corpus-laws` file (**not compiled**). One corpus for all.

### Telling the user

The React shell showed nothing: it only announced a report that names a `degraded` conflict, and a withdrawal names none. Now `mergeNoticeV1` also announces a conflict-free report with `error` or `fatal` replay messages, label `ui.conflict.replayFailed` (EN, DE). A remote history change that breaks later edits takes the same path and is announced too. **The wgpu shell shows no notice from any `MergeReport`**; only the two vocabulary strings were added. Nothing was checked in a running app.

### The gaps

- **Folder peers:** covered by existing code. A peer sees operations missing from the file and reloads from it (`externalHistoryReplaced`), or raises `externalDivergence` if it has pending operations (`🖥️native/…/📁️…` `handle_external_change`). From reading.
- **Commits naming withdrawn edits:** cannot happen for own commits. A commit's `dependencies` include its `mutation_ids` (`checkpoint_transition_of`), so the closure retracts it. A foreign commit cannot name an operation the hub never accepted.
- **Queued dependent transitions:** was real (a batch mixing one with good edits would be refused whole). Fixed: `queuedDependents` in `🧮️hub-ack`, `withdrawal_closure` in the sync wire bridge, used by both Rust actors (**Rust not compiled**). `📮️hub-outbox` untouched.
- Unchanged: a partly withdrawn edit moves to the end of the ledger. Batches already in flight that depend on a refused one are refused by the hub and withdrawn then.

### S0 edit list, in order

Each step must build and pass before the next is published. `M` = `🧰️framework/🛍️products/💻️os/🔨️modules`, `S` = `M/🏪️store`, `R` = `🧰️framework/🔨️modules/📡️replication`.

**Step 1: identity stops covering inverses (one publication; nothing omits yet)**
1. `S/📒️ledger/🦀️.rs`: remove field `inverse` from `EditDigestChains` (108) and its checks and loop (121-134); `revision_value` (161) drops the `inverse` member; `edit_digest_extending` (180) drops inverse length and chain from the chained form.
2. `S/📒️ledger/♻️retirement` and `📥️lifted/♻️retirement`: drop the retired chain field.
3. `S/📒️ledger/🔏️digest/🦀️.rs`: `NativeEditDigest.chains` from 3 lanes to 2; remove `advance_with_inverse` (26) and its callers; `OriginalEditView` (76-78) loses `inverse` and the ordinal shift in `descend`.
4. `S/🧵️canonical-edit/🦀️.rs`: `fields()` (133) from 12 to 11 without `("inverse", true)` (141); renumber the arms after 3 (184).
5. `S/🎮️one-item/📬️publication/📥️lifted/🧵️canonical-edit/🦀️.rs` (sealer, about 274), `🧵️operation-wire/🦀️.rs` (`original_history_digest`, 58-130) and `🎯️target/🦀️.rs`; `S/📒️ledger/🏁️publication/📚️metadata/🦀️.rs` (101); `S/🏗️initialization/🔁️replay/🦀️.rs` (156, 577).
6. Recompute `expectedJson`/`expectedDigest` in `🔏️canonical-edit-sealer.json`, `🗺️canonical-borrowed-map.json` and the `📒️ledger/🔏️digest` tests; update the TS oracles (`🧵️canonical-edit/📜️script.ts`, `🔮️oracle`).

**Step 2: the declared property (additive)**
1. `R/🎮️mutation/🦀️.rs`: `Mutation<P>::persists_inverse() -> bool`, default `false`, next to `inverse_rows` (83).
2. `M/🗣️dsl/✨️derive/…/🔁️mutations-expansion/🦀️.rs`: accept `#[mutations(persists_inverse)]` (parser at 33) and emit the override.
3. `✏️s/…/🗺️gismap/…/🧬️schema/🧬️mutations/🦀️.rs`: set it on `GisMapMutation` (GIS inference undo reads the inverse: `🌎️hub/🧩️compositions/🌍️gis/💡️inference/🦀️.rs` 236, 288). Check `gisterrain` for the same need.

**Step 3: encoders omit (decoders first where they differ)**
1. Text form: keep the `Inverse` record with an empty list (`S/🚪️io/📝️text/🗒️…` 79-87); the parser (`🔁️replay-ops-and-document-parsing` 144, 180) needs no change.
2. History log: `🛂️history-messages-and-persisted-validation` (375-401) emits an empty `inverse`; the spr codec (`📡️spr/📜️history/⚙️codec/✏️op-and-edit-payloads` 173, 209) already flags absence.
3. Wire: `R/🔗️causal/🦀️.rs` `mutation_envelopes_from_edit_since` (813-854); `S/🔄️sync/🧵️backbone-worker-wire-and-history-envelopes` (172-181); `S/🧵️operation-wire/📤️edit/🦀️.rs` (40) returns no inverse element.
4. `S/⚙️engine/🧳️bundle/🧩️atomic-ingest.rs` `same_event` (193): stop comparing inverse, or a redelivery without it is a conflict.
5. Plugin emit: `🧵️instance/📨️dispatch/📥️staging/📤️emit/🦀️.rs` (548, 577), `🧵️instance/🏪️stores/📥️staging/📨️dispatch/🦀️.rs` (194), `🧩️composition/…/🧾️receipt/🦀️.rs` (415): empty payload, schema kept.
6. Hub: `🌎️hub/🏗️bootstrap/📌️check-in/🦀️.rs` (118) only sums sizes; `💡️inference/🏃️runtime/🏭️inference-runtime` and `🔐️committer` keep working for GIS through the property.
7. TS: `R/🚪️io/💾️binary/🔗️causal/🟦️.ts` (133-178), `M/🏪️store/👷️worker/🌉️wire-bridge/🟦️.ts` (76-143) already carry an empty payload; check `R/🔖️sync-protocol/🟦️.ts` (20) allows it.

**Step 4: refusal and tests**
1. `sync.edit-too-large` before commit when one forward exceeds 262,144 bytes (EN "This change is too large to sync and was not applied." DE "Diese Änderung ist zu gross für die Synchronisierung und wurde nicht übernommen.").
2. 500 strokes of 200x200 save/reopen/undo; two replicas converging after strokes, undo, redo; one shared fixture.

Line numbers are from reading on 2026-12-22 and will drift. The list comes from searches, not from a compiler; expect it to find more sites.

## Channel version 26 (launch check)

`M` = `🧰️framework/🛍️products/💻️os/🔨️modules`.

### Is the launch safe

No. Host and guest sources agree on 26, but the published raster descriptor
`🌎️hub/🧩️compositions/🖨️raster/🧩️component/🔣️.json` (and its `.descriptor.semio`) says 25.
It is byte-identical on g1-m14.

- Proven by rendering the catalog in memory (publication selected by `📋️build-owners.json`):
  75 plugins withheld as `stale-channel`, 0 admitted, raster playground row kept,
  `buildPlaygroundSession("raster")` returns `plugins: []`.
- By reading only: `publishPreparedPlaygroundActivationV1` then ends in
  `healthyPreparedComponents` with `No component of 0 prepared`, after the builds. A prototype
  describe is `local` and never rewrites the published pair, so the launch does not heal itself.
- Fix (a cargo build, coordinator): `repo run workspace:components describe raster --profile prototype`.
  The boot closure of `raster` is `raster` alone, so the other 74 stale descriptors do not block it.

### Where the launch reads the version

| Place | File | Value |
| --- | --- | --- |
| guest, compiled into the wasm; `describe` writes it into descriptors | `M/📡️spr/🧵️channel/🦀️.rs` `CHANNEL_VERSION` | 26 |
| browser host, component bridge `HOST_CHANNEL`, descriptor-pair verification | `M/🧾️app-channel/🔢️request-sequence/🟦️.ts` | 26 |
| browser actor action handoff | `🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/🟦️.ts` | 26 |
| document open protocol | `M/📇️directory/🧬️schema/📂️document-open/🟦️.ts` | 26 |
| registry admission | `M/🔌️plugin/📇️registry/🛂️descriptor-verification/🧬️schema/🔣️.json` const | 26 |
| published raster descriptor | hub raster composition | **25** |

### Guest consumers and the landing window

The guest consumers are the two files whose number is compiled into a wasm guest: the channel crate
above and `🧪️testing/⚖️scale/🦀️.rs` (crate `semio-os-scale-fixture`, a test guest with no dependents).
`generate` rewrites them only with `--guest`, so that the change lands in a `repo land` fixed window
(5 minutes of every 15). Host and guest compare for equality: after such a change a running host refuses
newly built guests (`plugin.channel-mismatch`), and a new host refuses guests built before it.
Both files already say 26, so no window is needed and none was opened.

### `channel-version check`

`pin 26: 72 registered consumers, 0 finding(s)` (before: 44 consumers, 37 findings).
g1-m14 had finished this and most of it had not arrived here. Copied from g1-m14: the three consumer
lists, three commit-witness tests, `witness-route.test.ts` (replaces `v25-witness-route.test.ts`, removed),
the hub fixtures (compiled-dependencies, stdio-gis-bootstrap, gis-map-frozen-binding,
gis-map-proposal-approval, gis-inference-job), catalog-publication, the host test component with its
`.descriptor.semio`, and the scale fixture. This also repairs a hostile literal my earlier `generate`
had raised from 27 to 26 in catalog-publication (stale consumer list here).

Tests: four witness files plus channel parity 39/39; worker law and parity suites 131/131.
No Rust compiled. Several copied JSON files are `include_str!` inputs of Rust test targets
(hub inference, trusted catalog, plugin host); no product crate input changed.

`check-descriptors`: 76 published, 75 stale.

### Not replicated from g1-m14

`M/📡️spr/🧵️channel/🦀️.rs` there declares `chunked_read`; the module directory `🪓️chunked-read/` does
not exist here. Not copied. Two schema files (`🌉️mcp/🏠️workspace`, `descriptor-verification`) also
differ there in content unrelated to the version.

## S0 applied (second compiler window)

Rust is uncompiled. No cargo was run here.

### What changed

- Revision digest no longer covers inverses (ledger, ledger digest, canonical edit text, borrowed reader, operation wire, publication and replay metadata, durable-group laws, fixtures and TS oracles).
- Inverses are written empty or left out in: the retained edit wire (`S/🧵️operation-wire/📤️edit`, phases renumbered), the spr history edit (`history_edit_from_edit`), ops text (`Inverse` record with no ops), backbone envelopes and `history_edit_from_envelope`, `mutation_envelopes_from_edit_since`, bundle `same_event`. The browser projection check now demands an empty envelope inverse. Replay on load derives them again; undone edits keep an empty inverse after a reload.
- `persists_inverse` from the list above was not needed: nothing reads inverse bytes from the log or the sync wire. GIS inference reads the server command and the durable-group recovery pack.
- Refusal: `Mutation::sync_bounded()` (default false), derive attribute `sync_bounded(..)`, set on `PaintStroke`, `FillRegion`, `FillSelection`, `ApplyFilter`. `ArtifactStoreOneItemFootprint::for_gesture_iter` returns `VcsError::EditTooLarge` (`sync.edit-too-large`, EN and DE notice) over `ARTIFACT_STORE_OPERATION_MAXIMUM_BYTES` = 262,144 - 4,096. Imports, flatten and merge are not bounded, as the design says.
- Based on a newer published version than ours: `🧰️framework/🔨️modules/🎠️kernel/📜️history/🦀️.rs` (g1-m15, 17:18; adds the `file-import.*` notices). `M/🔌️plugin/.../📬️typed-operation-unit/🦀️.rs` is older here but was not edited.
- Tests: `🧬️schema/🧬️mutations/🧪️tests/🧪️stroke-history/` (`🦀️.rs`, `🔣️.json`, `🟦️.ts`), mounted in `semio-s-artifact-raster-raster-tests`. 500 strokes (diameter 200) on a 512x512 layer, not 4000x4000, to keep a debug run affordable.

### Proven by a run

- `bun test` of the stroke-history `🟦️.ts`: 2 pass, `sharp` shows the pinned probes.
- `bun test` of the document backbone worker wire suite (through a scratch wrapper): 11 pass.

### Not met

- The durable-group recovery pack (`EditWireTree`) and the plugin-to-host `InvocationResult` mutations still carry inverses.
- Strokes over about 12,000 points are now refused; the leaf itself allows 131,072. Config lanes and authoring outside the typed operation unit are not checked.
- The refusal law calls the admission function, not a dispatched command.
- The canonical-edit TS oracle has 10 failures in source-text linkage and schema checks that are unrelated to S0; its digest assertions before them pass.

## Long strokes: compact points and one edit in parts (2026-12-22)

Requirement: a stroke over about 12,000 points must not be refused after it was drawn. All Rust below is uncompiled.

### Points

- Before: two `f64` per point (16 bytes in the store record). There are no pressure or tilt fields; a point is `x`, `y`.
- Now every point lies on a 1/64 px grid (error at most 1/128 px). The author rounds once (`RasterStrokePoint::on_grid`, half away from zero, clamped to +-262,144 px) before any pixel is computed; the leaf invariant refuses off-grid points, so every replica paints from the same numbers.
- Store and wire form: integer grid-step deltas `dx`, `dy` (DSL text and binary). The leaf JSON and in-memory form stay `f64`, which holds every grid value exactly.
- Size: typically 2 to 4 bytes per point, 8 at worst. The bun test measures the delta payload with protobufjs zigzag varints (under 4 bytes per point for the fixture path); that is a proxy, the real DSL encoding with its tags is only measured by the Rust tests.

### Splitting

- Looked first: one command or transaction with N mutations already is one edit, one undo, one redo and one history row, and outbound batching puts the operations of one edit on several messages. Missing was only that each operation must fit one message, and that separate strokes blend twice where they meet.
- `PaintStroke.split {original, opens}`. A stroke over 24,565 points is authored as parts sharing their end points (131,072 points: 6 parts). The opening part keeps the target's image under `stroke-original-<transaction id>`; later parts repaint over that original and keep the strongest coverage, so the pixels equal the unsplit stroke. The edit ends with `remove-layer-asset`. Shorter strokes are unchanged.
- Code: `authored_parts`, `stroke_part`, `stroke_end` in the mutations crate; the command (`handle_in_window`) and the retained work (stages 27 to 30, chunked and cancellable) call them.
- The refusal `sync.edit-too-large` (EN and DE) stays for a leaf that skipped the parts or that is large for another reason (a very large selection).

### Hub refusal of one part

Refusal withdraws operations one by one (`Retract`), not the edit. By reading only, no test:
- opening part withdrawn: later parts and the removal find no kept original and fail; nothing is painted;
- middle or last part withdrawn: that stretch of the path is missing; no seam, no corruption;
- removal withdrawn: an unshown asset stays in the document.

Withdrawing the whole edit when one operation is refused would be a store change (shared with every plugin); not done.

### Recovery pack and `InvocationResult`

A paint stroke touches one artifact with no child emits, so no durable group is formed. Its interactive route (typed operation) does not build an `InvocationResult` with inverses. The reactor route `dispatch_emit` does, and it copies the whole edit's inverse payload onto every mutation: for a split stroke on a very large image that would be many times the image size. A paint stroke does not use that route today. By reading only.

### Limits and caveats

- Time-travel editing of a split history row changes single parts.
- A remote operation ordered between two parts of one edit could be painted over by the later part; not tested.
- Memory: each part has its own region inverse, so the in-memory inverse of a split stroke can be several times that of an unsplit one.
- Selection runs are repeated on every part.
- A mutation given from outside with off-grid points is now refused (the invariant message is English only).

### Tests

- Fixture `🧪️stroke-history/🔣️.json`: `split` (131,072 points), `seam` (soft brush, 50 percent opacity), `grid`, new `refusal` rows.
- Rust (not run): saved, reopened, one undo, one redo, second replica; seam equality at hardness 0, opacity 0.5, and a check that separate strokes differ; refusal rows.
- TypeScript (run): `bun test` on `🧪️stroke-history/🟦️.ts`, 5 pass, 0 fail, 162 expectations. It covers grid rounding, part ranges and size, refusal rows, and sharp and the TypeScript pixel editor against the pinned 50 percent probes. It does not execute the Rust split.
- The six paint-stroke mutation fixtures gained `"split": null`; `parsePaintStroke` accepts all six.

## One refused operation takes its whole edit (2026-12-22)

All Rust is uncompiled. No cargo run.

### Rule
A sender never splits an edit across `Commands` batches. The hub engine submit is atomic per batch, so an edit is accepted and relayed whole or not at all. No compensation and no new frame.

- Identity: the envelope's `transaction` field. The store stamps `TransactionRef::edit_group` (tool `edit`) on every commit of several operations that no tool transaction owns (batched publication fold and `replay_mutations`). The history view does not show that ref.
- Cuts that now keep a ref together: `document_backbone_batches` (moved to engine-core, used by `announce_history` too), `commands_frames_within` (wasm actor), the browser outbox (`✂️batch-cut`).
- Size: `DOCUMENT_BACKBONE_BATCH_MAXIMUM_BYTES` and the hot backbone message limit are 1 MiB (Rust, TS, wire contracts); several edits still fill up to 256 KiB (`DOCUMENT_BACKBONE_CUT_BYTES`; browser 128 KiB). One operation stays below 256 KiB - 4 KiB. A whole edit above 960 KiB is refused before it is recorded (`sync.edit-too-large`).

### The four questions
- How the hub and actors know the edit: they do not need to on the hub; the actors read `transaction.id`. The hub cannot verify that a group is complete (no extent on the wire): the guarantee rests on our senders.
- Refusal after other parts were accepted: cannot happen, there is one batch.
- Later local edit: unchanged. Dependents are withdrawn by id, independent edits replay.
- Remote operation between two parts: all operations of one commit carry one clock tick (the publication path already did; `replay_mutations` now does) and identities `<edit>#<padded position>`. No other actor's key can sort between equal keys of one actor, so the result is that of the unsplit stroke. My earlier statement that such an operation could be painted over was wrong for the publication path. Tool transactions authored over time keep one tick per operation, as authored; they are still withdrawn whole.

"Told once": one `commandOutcome` per batch, notice by code in EN and DE (existing path, read only). A refused batch also withdraws any other small edits that shared it, as before.

Per-operation result in `Ack`: not added; this change does not touch `Ack`.

Off-grid: `raster.paint.points-off-grid` with EN and DE in `📢️fault-notices`; the invariant carries that identifier. The editor command rounds points, so only a foreign operation reaches it. That the shell resolves it from a mutation refusal is from reading only.

### Replica
`📮️hub-outbox/🟦️.ts` here was older than the published one (g1-m10, 19:07). I based the edit on that version. It imports `📦️atomic-hub-group/🚿️queue/🟦️.ts` (published 19:29), which had not arrived at 20:09: the browser worker cannot load on this machine until it does.

### Tests
Bun: whole-edit 3 pass, refused-withdrawal 2, stroke-history 5, fault-notices 7 (17 pass, 0 fail, together); replication backbone batch 2 pass through a scratch runner; hub-outbox transpiles, not run.
New Rust laws (sync tests-2): `a_refused_operation_withdraws_its_whole_edit`, `a_batch_never_cuts_an_edit`, corpus `🧫️fixtures/🧺️whole-edit`.

### Not met
- wgpu web target: its socket door sends at most 48 KiB, so a larger edit is refused whole there.
- Native `flush_outbox` sends the whole offline queue as one frame; above 1 MiB the hub refuses all of it (before: above 256 KiB).
- An edit that spans documents (parent and child) is one batch per document.

### To compile and run
replication (causal, mutation), os-spr, store engine-core, engine-live, engine, one-item, vcs, store-sync with tests-2 and connect tests, wasm actor (wasm32), plugin history-view, raster mutations. Tests that fill a batch to its maximum now do so at 1 MiB (db submit, WAL span, hub batch-limit laws). Multi-operation edits from `replay_mutations` have new identities, so a test pinning the old content hashes will differ.
