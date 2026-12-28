# 🔎️ Review: settling a job's result before the commit

Reviewed: contract version 2 (`🔀️plan-import-rebase.md`) and the present store code. The settling step and the take-back function were not in the tree. Read only; nothing was run or reproduced.

Paths: `ST` = `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store`, `EN` = `ST/⚙️engine`, `PL` = `…/🔨️modules/🔌️plugin/🧵️instance`, `R` = `🧰️framework/🔨️modules/📡️replication`, `bundle` = `EN/🧳️bundle/🦀️.rs`.

## Findings, worst first

### 1. A remote event during the original commit path panics (critical, exists today)

- `EN/🧳️bundle/📤️message/🦀️.rs:71` reserves causal seeds on the live DAG (`admit_original_seeds`) over several turns before the commit.
- `bundle:659` starts every remote ingest with `(*store.log.dag).clone()`; `R/🔗️causal/🦀️.rs:404-408` asserts that no seed reservation is open. `insert` refuses with `OriginalSeedActive` (`:570`), and local seeding is refused too (`:622`).
- `ensure_durable_group_idle` is the only guard on the ingest side, and `PL/🔌️plugin-app-impl/🦀️.rs:1121` does not look at the pending publication.
- The new contract depends on exactly this order (ingest, then superseded), and holds nobody back in rounds 1-3. The path is taken when `outbound`, no open transaction and `original_message_admission` is set (`bundle:392`); which stores set it I did not check.
- **Test:** admit an outbound batch, step it until `seed_owner` is set, call `ingest_remote`; expect no panic, the event applied, the batch `Superseded`. Then the same with a local `dispatch(Apply)`.

### 2. Take-back as planned leaks reservations (critical)

- The plan releases inverse rows, post root, snapshot reads and the actor. A batch in `Publishing` also holds: DAG seed reservation, seed id in flight, history slot, displaced-owner slots, prepared revision and cursor vectors, outgoing message.
- `EN/📥️lifted/🏪️store/📑️delegating-operations-and-publication/🦀️.rs:227` (`prepare_apply_batch_close`) already unwinds these, one step per grant. `OriginalMutationDagSeeds` asserts in `Drop` if neither committed nor aborted.
- So reclaim is several turns. Remote ingest and local writes must wait until it has finished, also in rounds 1-3, or finding 1 applies.
- **Test:** for every turn `k` of a batch: supersede at `k`, reclaim, close. Assert history reservations, displaced slots, snapshot leases, outbox length and DAG stage equal the values before admission.

### 3. Other participants do not receive one edit (high)

- A receiver builds one edit per mutation: `ST/📒️ledger/🦀️.rs:539-545` (`id = mutation_id`, `forwards: vec![forward]`).
- `document_backbone_batches` (`EN/🧱️store-components/…/🗑️store-wire-scratch-owner-and-fold-history/🦀️.rs:267`) keeps envelopes together only when they share a `transaction`. A settled batch has none, so it may be split over messages, and the hub commits each message by itself.
- Consequences: peers can see part of an import or a divide; the hub can accept one part and refuse another; undo in a second tab of the same actor, or after the document is loaded again from the hub, removes one mutation instead of the edit.
- Atomic groups would fix it, but the real hub refuses them (`💾️durability.md`, first row).
- **Test:** replica A publishes a batch of 5; on B assert one history entry and that no intermediate document is observable; B (same actor) undoes once, both equal the start. A second case with a batch larger than one message.

### 4. The rule is checked against what has arrived, not against the hub's order (high)

- An edit that the hub or the HLC places before the job's edit but that arrives after the commit is merged by rewinding and replaying the job's mutations. The settling hook is not run again.
- `divide` can then create the new paths while its delete finds nothing, or the merge policy quarantines the edit (`bundle:841-873`). Participants converge, but not on "refused, nothing changed".
- Either carry the sources as conditions of the edit so that replay rejects it whole, or state that the rule holds only for what had arrived.
- **Test:** B deletes a source, A divides before receiving it; deliver in both orders; both replicas equal, and the division is either complete or absent.

### 5. An error after the commit writes looks like "not published" (high)

- Transaction append: `bundle:417` extends the live edit; fallible calls follow (`:439`, `bump` at `:443`; `bump` itself can fail after raising the generation, `EN/🎞️live/…/🛰️history-lane-commands-and-outbound/🦀️.rs:352-368`).
- New edit: `bundle:471` pushes on the cursor, then `?` on several steps to `:492`. Original path: `EN/🧳️bundle/📬️commit/🦀️.rs` swaps history and document, then `publish_prepared_diagnostics(..)?`, `append_reserved(..)?`, `commit_original_seeds(..)?`, and only then raises the generation.
- Then `published` is unset. Today the job fails although the edit is visible. With settling rounds, a path that answers `Superseded` here would apply the edit twice.
- Rule to write down: `Superseded` only before the first write; after it, only success or a fatal store fault.
- **Test:** inject a refusal at each of those calls; assert the document and log are unchanged, or the publication reports published.

### 6. Selection and effects can go out before the commit (high)

- `PL/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs:158` moves inline selection verbs out of the effects, before the freshness check at `:173`. The hook therefore does not see them, and `Settled.effects` cannot replace them.
- They run when the emission has no artifact mutations and no pending publication (`PL/👷️jobs/📥️staging/🧾️typed-operations/🦀️.rs:265-280`). That is true between the take-back and the next admission, and while the list is moved out for settling. Presence and the other lanes follow the same test.
- **Fix:** an explicit "artifact commit pending" flag that all later lanes wait for.
- **Test:** a job with a selection effect, superseded once; no selection before the receipt, exactly one after, with the settled ids.

### 7. A streamed tool transaction is not all or nothing (medium)

- Earlier ticks stay applied in the open edit; only the last batch can be taken back (`bundle:405-443`).
- Allow a dependency other than `Strict` only for emissions without a transaction, or refuse at completion.
- **Test:** stream two ticks, delete a source remotely, commit with `Sources`; expect refusal and the open edit aborted.

### 8. Starvation and blocking (medium, design)

- A comparison restarted by an edit is not a "superseded round", so a steady editor can keep a large comparison from ever finishing. Count restarts as rounds.
- Two jobs reaching round 3 in the same turn would each hold the other. The hold needs one owner.
- Release the hold at the commit (or fault or cancel), never at the result acknowledgement, which the shell may delay.
- The hold must cover every writer: `ingest_operations` (`PL/🔌️plugin-app-impl/🦀️.rs:1121`), `ingest_operations_text` (`:1139`), `attach_backbone` (`:1161`), `tick_backbone` (`:1174`), `advance_original_atomic_backbone` (`:1188`), member lanes, undo and redo, and tool previews.
- **Test:** two long jobs plus a remote edit per turn: both finish within a bounded number of turns; cancel during a hold releases it in the same turn.

### 9. A commit empties the redo stack (medium, design)

- The new edit path replaces redo ids with nothing (`bundle:437` and the original path). A user who undid something while an import ran cannot redo it once the import lands.
- The contract's `own-undo` case should say whether that is intended.
- **Test:** edit, undo, then the import publishes; assert the intended state of redo.

### 10. Small

- The clock of the batch is fixed at admission. Ingest merges the store clock per envelope (`bundle:715`); if that call then refuses, the revision does not move and the commit sets the clock back (`:440`, `:485`). Take the maximum. Test: ingest a refused far-future event, commit, assert the clock does not decrease.
- `bundle:311` answers a changed applied-edit count with an error, not `Superseded`.

## What holds, by reading

- Before `Publishing` nothing is visible: every step stages, and the revision check at `bundle:189` runs first in the same synchronous step as the commit.
- A crash before the commit leaves nothing: the stage is memory only.
- The announcement is sent in the same unit as the commit (`PL/…/🏃️mounted-run-and-pump/🦀️.rs:344`). A crash between commit and hub acknowledgement is the outbox's case (`💾️durability.md`); with a split batch (finding 3) it can keep part.
- On the author's replica the batch is one edit, and undo reverts all its mutation ids together (`EN/📥️lifted/🏪️store/↩️supersede-undo-redo-and-backbone-pump/🦀️.rs:216-217`). The open inverse-order question in the colour session's report is separate and not judged here.
- Asset additions travel in the same batch as the layers that use them.

## Not covered

Child-document publications, paged media batches (`artifact_mutation_pages`), the worker outbox and the native actor.
