# 🩹️ Step B: store repairs, prepared

Prepared only: no existing file was changed, nothing was compiled or run. Two new test files are in the tree, unmounted until E5 and E11 are applied. All anchors matched exactly once when written.

`ST` = `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store`, `R` = `🧰️framework/🔨️modules/📡️replication`.

## Failures and gaps first

- **Item 3 has no exact edits.** It is a plan. It needs a wire, hub, worker and ingest change that I have not designed to the line.
- **Fix 1 keeps the plugin alive but can still fail the author's edit**: a remote change during the reservation makes the publication stale, as a remote change does today. Waiting instead of failing is step C's hold.
- **A local write during a reservation is still refused** (`R/🔗️causal/🦀️.rs:622`, `OriginalSeedActive`): an error, not a panic. Not addressed.
- **A remote history transition during a reservation is not traced** (`admit_remote_transitions`, `ST/⚙️engine/🧳️bundle/🦀️.rs:724`): test it before calling item 1 closed.
- **No store-level test for item 1.** The test is at the DAG, where the assert is.
- **Item 2's fault is injected at one cause**, the displaced queue's headroom. By reading it is the cause every retained replacement in the commit shares; a refusal from another cause is not injected.

## Order by risk for users today

| # | Item | Who meets it | Harm |
|---|---|---|---|
| 1 | Panic on ingest during a reservation | Draw and every editor listed below, on a document with a backbone, when a remote message arrives while a commit is being prepared | plugin instance dies |
| 2 | Item 3: one edit is not one group | every multi-row edit on a shared document | partial content at peers, per-row undo, large edits and images that never arrive |
| 3 | Error after a commit write | needs the displaced queue within a few owners of its 1,024 limit, or a refused diagnostic | visible edit reported as failed |

## 1. Can it crash a user today? Yes, by reading

- The path is taken when the publication is outbound, has no open transaction, appends to nothing and the store installs an original-message owner (`ST/⚙️engine/🧳️bundle/🦀️.rs:392`).
- **Draw installs it**: `✏️s/🔌️plugins/🖍️draw/…/✏️editor/💾️store-preparation/🦀️.rs:75-77`. So do puzzle 2d, 3d, 5d, process3d, pdf, remodel, raster, energy and several window configs.
- The reservation lasts many turns: one census step per applied identity and envelope, then one step per row (`R/🔗️causal/🌱️original-seeds/🦀️.rs`, `stage_original_seed`). It grows with the history.
- Remote messages arrive as separate host calls between those turns (`plugin_receive_document_backbone` → `tick_backbone`, `…/🔌️plugin/⚛️reactor/🏃️runtime/🧰️ops/📄️document/🦀️.rs:408`; `plugin_ingest_operations`, `:40`). Nothing gates them.
- `ingest_remote_merge` clones the DAG before it looks at the envelope, so even an echo asserts.
- Not reproduced on a running app.

**Fix:** the clone is the published state (E1); a DAG that is replaced gives up its reservation (E2, E6); the issuing publication closes cleanly (E3, E4) and reports itself stale (E7).

**Test (red today, panics):** `R/🔗️causal/🌱️original-seeds/🧪️reserved-clone.rs`.

**Missing test:** two replicas, Draw store, step an outbound batch until a seed is reserved, `ingest_remote`, expect the event applied, the batch closed, no owner left.

## 2. Fully published or not at all

All refusals in the commit step come from `displaced_retirements.reserve` (a capacity check against 1,024), factory presence (checked a step earlier), the diagnostics grant (checked before the first write) and, on the original path, the causal commit check. The one earlier headroom check is in the previous step, for 12 owners; `bump` can evict up to a ring of stale snapshots after the writes. So the step checks its whole headroom before its first write (E8, E9, E10). Nothing is published on refusal, so a retry applies once.

**Test (red today):** `ST/🧪️tests/🧪️tool-transaction/🧯️commit-fault/🦀️.rs` (headroom 0 to 32, new edit and transaction append).

**Not covered:** `bump`'s `relieve_displaced_pressure` can still return an error after the writes; it needs a decision by the store's owner whether maintenance may fail a commit.

## 3. One edit arrives as one group (plan)

Already there: atomic ingest builds one edit from all rows (`ST/⚙️engine/🧳️bundle/🧩️atomic-ingest.rs:148-158`), and the hub engine commits a group as one WAL batch.

Still missing, on top of `🧾️hub-atomic-groups.md`:

1. **A marker that is not "original media".** Every edit with more than one row carries one transaction with a requested edit id. Schema first, Rust and TS.
2. **Producers, both of them:** the original-message encoder (`ST/🧵️operation-wire/📤️edit`, `🧳️custody`; raise its bound from 256 KiB to the group's 2 MiB) and `flush_outbound` / `announce_history`, which must send a group as one group.
3. **Splitting:** `document_backbone_batches` must never cut a marked group; a group over one message travels as atomic parts.
4. **Receivers on non-hub backbones** (folder, native, memory): `ingest_remote` today makes one edit per envelope (`ST/📒️ledger/🦀️.rs:539-545`). Parts must be held until complete, then ingested atomically. Late join and reattach send the same groups.
5. **Hub:** the flag, the resend check before the replay guard, group deadline and budgets (changes 5 to 7 of `🧾️hub-atomic-groups.md`).
6. **Worker:** remove committed groups from its atomic queue.
7. **Images by reference**, or no image group fits.

Test files to write with it: `ST/🧫️fixtures/📦️edit-group/🔣️.json` (bytes and expected edits, read by Rust and TS), `ST/🧪️tests/📦️edit-group/🦀️.rs` (two replicas: together, one undo, split over messages, reconnect, late join), `🌎️hub/🧪️tests/🔬️bin-unit/🧭️open-plan/🔬️unit/📦️group-laws/🦀️.rs` (two sockets; kill between append and ack).

### Finding 4: the same outcome in the hub's order

- Until then, state openly: **the source rule covers what had arrived at the commit.**
- The edit carries its conditions: for each source, its id and a digest of the parts the operation read (schema field on the group header, not on each row).
- They are checked wherever the group is applied: by the hub engine before the WAL append, and by every replica's replay, against the state just before the group.
- A failed condition refuses the group as a whole. The hub answers `Rejected` with the notice code; the author's replica withdraws the group and shows it (EN and DE). A replica that rewinds and finds a condition false quarantines the whole group, never single rows.
- The check must be a pure function of state and group, so all participants decide alike. It needs one method on the artifact's mutation trait, beside apply.
- Test: B deletes a source, A divides unaware; hub order delete-then-divide gives refusal and a notice to A, divide-then-delete gives the division and then the delete; both replicas equal in both.

## Edited files (for comparison with other prepared edits)

- `R/🔗️causal/🦀️.rs` (E1)
- `R/🔗️causal/🌱️original-seeds/🦀️.rs` (E2 to E5)
- `ST/⚙️engine/🧱️store-components/📥️lifted/🏪️store/🏗️store-owners-retained-reads-and-retirements/🦀️.rs` (E6)
- `ST/⚙️engine/🧳️bundle/📤️message/🦀️.rs` (E7)
- `ST/⚙️engine/🧳️bundle/🦀️.rs` (E8, E9). **Step C's take-back edits the same function.**
- `ST/⚙️engine/🧳️bundle/📬️commit/🦀️.rs` (E10)
- `ST/🧪️tests/🧪️tool-transaction/🦀️.rs` (E11)
- New: `R/🔗️causal/🌱️original-seeds/🧪️reserved-clone.rs`, `ST/🧪️tests/🧪️tool-transaction/🧯️commit-fault/🦀️.rs`

## Exact edits

### E1. `🧰️framework/🔨️modules/📡️replication/🔗️causal/🦀️.rs` (matches: 1)
Find:
```rust
        assert!(self.original_seed_stage.is_none(),"original causal seed reservation must settle before cold cloning");
        Self { original_seed_stage:None,original_seed_epoch:self.original_seed_epoch,envelopes: self.envelopes.clone(), applied: self.applied.clone(),
```
Replace:
```rust
        let mut applied = MutationDagFixedSlots::new();
        for identity in self.visible_applied() { applied.push_reserved(identity.clone()); }
        Self { original_seed_stage:None,original_seed_epoch:self.original_seed_epoch,envelopes: self.envelopes.clone(), applied,
```

### E2. `🧰️framework/🔨️modules/📡️replication/🔗️causal/🌱️original-seeds/🦀️.rs` (matches: 1)
Find:
```rust
    pub fn original_seed_abort_demands(&self,owner:&OriginalMutationDagSeeds)->Result<RetirementDemand,ValueError>{self.check_original_seeds(owner)?;Ok(
```
Replace:
```rust
    /// 🪂️ Whether the DAG that issued this reservation dropped or replaced it.
    pub fn original_seeds_preempted(&self,owner:&OriginalMutationDagSeeds)->bool{self.check_original_seeds(owner).is_err()}
    /// 🫳️ Gives the reservation up before this DAG retires; its suffix retires with the DAG.
    pub fn abandon_original_seeds(&mut self){self.original_seed_stage=None;}
    pub fn original_seed_abort_demands(&self,owner:&OriginalMutationDagSeeds)->Result<RetirementDemand,ValueError>{if self.original_seeds_preempted(owner){return Ok(Self::original_seed_commit_demands())}Ok(
```

### E3. `🧰️framework/🔨️modules/📡️replication/🔗️causal/🌱️original-seeds/🦀️.rs` (matches: 1)
Find:
```rust
let d=self.original_seed_abort_demands(original)?;if !retained_clone_grant_admits(grant,d){return Ok(None)}if self.applied.len()>original.base{
```
Replace:
```rust
let d=self.original_seed_abort_demands(original)?;if !retained_clone_grant_admits(grant,d){return Ok(None)}if !self.original_seeds_preempted(original)&&self.applied.len()>original.base{
```

### E4. `🧰️framework/🔨️modules/📡️replication/🔗️causal/🌱️original-seeds/🦀️.rs` (matches: 1)
Find:
```rust
return Ok(Some((Some(identity),RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})))}self.original_seed_stage=None;
```
Replace:
```rust
return Ok(Some((Some(identity),RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})))}if !self.original_seeds_preempted(original){self.original_seed_stage=None;}
```

### E5. `🧰️framework/🔨️modules/📡️replication/🔗️causal/🌱️original-seeds/🦀️.rs` (matches: 1)
Find:
```rust
#[path="🧪️.rs"]
mod tests;
```
Replace:
```rust
#[path="🧪️.rs"]
mod tests;
#[cfg(test)]
#[path="🧪️reserved-clone.rs"]
mod reserved_clone;
```

### E6. `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🧱️store-components/📥️lifted/🏪️store/🏗️store-owners-retained-reads-and-retirements/🦀️.rs` (matches: 1)
Find:
```rust
        let previous = std::mem::replace(&mut *store_log.dag, next);
```
Replace:
```rust
        let mut previous = std::mem::replace(&mut *store_log.dag, next);
        previous.abandon_original_seeds();
```

### E7. `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🧳️bundle/📤️message/🦀️.rs` (matches: 1)
Find:
```rust
 let receipt=if stage.seed_owner.is_none(){
```
Replace:
```rust
 if stage.seed_owner.as_ref().is_some_and(|owner|store.log.dag.original_seeds_preempted(owner)){return Err(VcsError::ValidationFailed("batched publication became stale before commit".into()))}
 let receipt=if stage.seed_owner.is_none(){
```

### E8. `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🧳️bundle/🦀️.rs` (matches: 1)
Find:
```rust
            let refusal=|error:ValueError|VcsError::ValidationFailed(error.into_message());
            let staged=publication.stage.as_mut().ok_or_else(||VcsError::ValidationFailed("diagnostic publication lost its original batch stage".into()))?;
```
Replace:
```rust
            store.owners.displaced_retirements.reserve(COMMIT_DISPLACED_HEADROOM)?;
            let refusal=|error:ValueError|VcsError::ValidationFailed(error.into_message());
            let staged=publication.stage.as_mut().ok_or_else(||VcsError::ValidationFailed("diagnostic publication lost its original batch stage".into()))?;
```

### E9. `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🧳️bundle/🦀️.rs` (matches: 1)
Find:
```rust
fn advance_apply_batch_inner<P, Mutation>(
```
Replace:
```rust
/// 🧮️ The displaced-owner headroom one commit may draw: its own owners and every stale prefix snapshot it evicts. Checked
/// before the first write of the commit step, so no later replacement of that step can be refused.
pub(super) const COMMIT_DISPLACED_HEADROOM: usize = 32;

fn advance_apply_batch_inner<P, Mutation>(
```

### E10. `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🧳️bundle/📬️commit/🦀️.rs` (matches: 1)
Find:
```rust
 let before=store.cursor.generation;
```
Replace:
```rust
 store.owners.displaced_retirements.reserve(COMMIT_DISPLACED_HEADROOM)?;
 if !store.log.dag.can_commit_original_seeds(stage.seed_owner.as_ref().ok_or_else(||fail("original commit lost its causal reservation"))?,grant.retained_grant()).map_err(VcsError::InverseRefused)?{return Ok(ArtifactStoreOneItemAdvance::Blocked)}
 let before=store.cursor.generation;
```

### E11. `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🧪️tool-transaction/🦀️.rs` (matches: 1)
Find:
```rust
use batch::{announced_operations, publish_batch};
```
Replace:
```rust
use batch::{announced_operations, publish_batch};

#[path = "🧯️commit-fault/🦀️.rs"]
mod commit_fault;
```

## With `apply-one-copy.py` (one working copy per edit)

- **Fit:** only `🧳️bundle/🦀️.rs` is shared. Anchors do not overlap in either direction; its `check` passes on the present tree, and none of E1 to E11 is applied yet.
- **Order:** E1 to E11, then `apply.py`, then `apply-one-copy.py` (which needs `apply.py`).
- **A later mutation refused:** the taken-over post stays in the preparation (`staged`) and retires with it; the batch closes and the document is unchanged, as before. A failed in-place apply puts a partly changed copy back, which is only retired, never published.
- **Error in the middle:** holds as long as every close of a batch closes its preparation, which its `begin_close` path does. Step C's take-back must reclaim from the preparation as well as from `stage`.
- **Reconnect:** no effect; nothing on the wire changes.
- **Order of inputs:** `next_adopts_staged` asks about `input(0)`, and inputs are taken with `pop_front`: the same item.
- **One thing to test with it:** a batch whose second item is refused after adopting the post, then `close`: snapshot leases and retirement counts equal the start.

# 🩹️ Round 2: nothing short gets lost

Prepared only; nothing compiled or run.

## Failures and gaps first

- **The native (wgpu) shell reruns nothing.** Only React repeats a command after `interactive-job.stale`; I found no retry in the Rust shell. On native every overtaken short edit is lost with a notice. No edit is prepared for that.
- **A pen path finished by Enter or double-click is still lost silently when overtaken** (only pointer releases are retained).
- **A release that changes geometry outright** (skew, node drag, continued pen path) is refused with a notice on rerun instead of overwriting the other's change. `drawing.gesture-overtaken` still needs its row in draw's fault notices (EN "Another edit arrived first; repeat the gesture." DE "Eine andere Änderung kam zuerst; wiederholen Sie die Geste.").
- **No test for typed values or canvas text input**: by reading they are rerun and land; I did not write laws I could not anchor.
- **Item 2 has exact edits only for its first step.**
- **Queue instead of stale is not built.** Remote edits still overtake; step C's hold is what stops that.

## What the author sees today when overtaken

A publication whose document moved is cancelled with `interactive-job.stale` (`…/📬️typed-operation-unit/🦀️.rs:173`). React reruns up to 8 times (`…/🚀️program-dispatch/🟦️.ts:126,149,235`).

| Edit | React | Why | After these edits |
|---|---|---|---|
| Finished drag | **disappears, no word** (under select and node tools the rerun is read as a click and changes the selection) | the gesture session is dropped before publication (`🖐️gesture-owners/🦀️.rs`, abandon after release); the rerun meets a tool at rest (`🖌️drawing-session` `release`) | repeated (D1 to D3); geometry-absolute: notice |
| Drawn shape, brush, pencil | **disappears, no word** | same | repeated |
| Pen path closed by a release | disappears | same | repeated |
| Pen path finished by Enter or double-click | disappears | same | unchanged |
| Typed value (property field) | repeated silently | stateless command | unchanged |
| Menu command, keyboard nudge, delete | repeated silently | stateless command | unchanged |
| Canvas text input | repeated silently | the draft is cleared only with the publication, so the rerun finds it (not tested) | unchanged |
| Undo, redo | never stale | exempt from the revision check | unchanged |
| Undo, redo or any second write **during a reservation** | **refused with an error**, not repeated | `OriginalSeedActive` (`🔗️causal/🦀️.rs:622`); a second publication fails in `admit_original_seeds` | undo goes first (E13, E14), a second publication waits its turn (E15) |
| Remote undo or redo during a reservation | a history transition: the ingest clone asserts (same panic as E1); after E1 the candidate is free of the reservation | `🧳️bundle/🦀️.rs:659,724`; whether `adopt_remote_transitions` also seeds the live DAG I did not trace: E14 makes that harmless | covered by the store test's remote case only for edits, not transitions |
| Import and other long jobs | lost with notice | no rerun for natural-file jobs | step C |

**Same operation, not twice:** the retained release keeps its transaction reference. A repeat is only honoured with no live gesture and before any new press; after a successful publication the shell sends no second release.

## Tests per kind

| Kind | Test |
|---|---|
| Finished drag | `…/✏️editor/🧪️tests/🔬️unit/🔁️rerun-laws` (red today) |
| Menu command | same file |
| Undo and remote edit at every turn of a publication (store level; also item 1's missing test) | `ST/🧪️tests/🧪️published-reload/🧨️reserved-seeds` (red today) |
| Typed value, text input | not written |

## Item 2: one edit, one group, in steps

Each step compiles and is tested alone, in this order.

| Step | Change | Test | Exact edits |
|---|---|---|---|
| G1 | an edit of several rows gets one transaction (`store#edit`); the ordinary outbound path then never cuts it (`document_backbone_batches`) | `tool-transaction`: a 3-row batch announces 3 envelopes with one ref in one message | **G1a, G1b** below. Existing laws that expect no ref on a plain multi-row batch must change |
| G2 | non-hub receivers: the envelopes of one message with one ref become one edit (`pump_with_reports` groups them; a new `ingest_remote_edit` inserts all into one candidate DAG before draining) | two stores, `MemoryBackbone`: one history entry, one undo | to write |
| G3 | the original-message path marks the group (`edit_prefix`) and raises its bound from 256 KiB to 2 MiB | T1 of `🧾️hub-atomic-groups.md` | to write |
| G4 | a group larger than one message travels as atomic parts; receivers hold parts until complete; reconnect and late join send groups | split, reconnect, late join | to write |
| G5 | hub: flag on, resend check before the replay guard, deadline and budgets; worker clears committed groups | T2 to T9 | to write |
| G6 | images by content reference, so an image group fits | T10 | to write; needs a schema change |

The 2 MiB cap stays: an edit larger than it is refused with a notice, not split.

## Edits: Item 3 (maintenance after the writes)

### E12. `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🎞️live/📥️lifted/🏪️store/🛰️history-lane-commands-and-outbound/🦀️.rs` (matches: 1)
Find:
```rust
        store_live.prune_prefix_ring(store_owners)?;
        store_owners.relieve_displaced_pressure().map(|_| ())
```
Replace:
```rust
        store_live.prune_prefix_ring(store_owners)?;
        let _carried_over = store_owners.relieve_displaced_pressure();
        Ok(())
```

## Edits: Item 1: local writes and undo during a reservation (after E1 to E7)

### E13. `🧰️framework/🔨️modules/📡️replication/🔗️causal/🌱️original-seeds/🦀️.rs` (matches: 0 after E2)
Find:
```rust
    /// 🪂️ Whether the DAG that issued this reservation dropped or replaced it.
```
Replace:
```rust
    /// 🚥️ Whether a publication holds the causal seed reservation.
    pub fn original_seeds_reserved(&self)->bool{self.original_seed_stage.is_some()}
    /// ↩️ Takes the reservation and its suffix back so that a local write goes first; the publication reports itself stale.
    pub fn withdraw_original_seeds(&mut self){let Some(stage)=self.original_seed_stage.take()else{return};while self.applied.len()>stage.base{drop(self.applied.pop());}}
    /// 🪂️ Whether the DAG that issued this reservation dropped or replaced it.
```

### E14. `🧰️framework/🔨️modules/📡️replication/🔗️causal/🦀️.rs` (matches: 1)
Find:
```rust
        if let Err(error)=self.validate_seed(&mutation_id.0){
```
Replace:
```rust
        self.withdraw_original_seeds();
        if let Err(error)=self.validate_seed(&mutation_id.0){
```

### E15. `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🧳️bundle/📤️message/🦀️.rs` (matches: 1 also the anchor of E7; apply E7 first, its anchor line stays)
Find:
```rust
 let receipt=if stage.seed_owner.is_none(){
```
Replace:
```rust
 if stage.seed_owner.is_none()&&store.log.dag.original_seeds_reserved(){return Ok(Some(ArtifactStoreOneItemAdvance::Blocked))}
 let receipt=if stage.seed_owner.is_none(){
```

### E16. `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🧪️published-reload/🦀️.rs` (matches: 1)
Find:
```rust
type Wire = ArtifactOperationWire<DemoMutation>;
```
Replace:
```rust
#[path = "🧨️reserved-seeds/🦀️.rs"]
mod reserved_seeds;

type Wire = ArtifactOperationWire<DemoMutation>;
```

## Edits: Item 1: a finished drag survives the rerun (draw)

### D1. `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖐️gesture-owners/🦀️.rs` (matches: 1)
Find:
```rust
    shared_at: u64,

```
Replace:
```rust
    shared_at: u64,
    /// 🔁️ The last release that published mutations, until the next press: a repeat of it is the shell's rerun after a
    /// stale publication, and answers with the same mutations under the same transaction.
    released: Option<(canvas_pointer_up::CanvasPointerUp, Vec<DrawingMutation>, Vec<semio_plugin::Effect>, Option<protocol::TransactionRef>)>,

```

### D2. `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖐️gesture-owners/🦀️.rs` (matches: 1)
Find:
```rust
shared_at: 0, 
```
Replace:
```rust
shared_at: 0, released: None, 
```

### D3. `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖐️gesture-owners/🦀️.rs` (matches: 1)
Find:
```rust
        let mut dispatched = self.dispatch_gesture(payload, context)?;
```
Replace:
```rust
        let original = payload.original.as_ref();
        let command = original.map(|original| original.command.as_ref());
        if matches!(command, Some(DrawingCommand::CanvasPointerDown(_))) { self.released = None; }
        if let (Some(original), Some(DrawingCommand::CanvasPointerUp(up)), None) = (original, command, self.active) {
            if let Some((_, mutations, effects, transaction)) = self.released.as_ref().filter(|(previous, ..)| previous == up) {
                let absolute = mutations.iter().any(|mutation| !matches!(mutation, DrawingMutation::DragLayers(_) | DrawingMutation::RotateLayers(_) | DrawingMutation::ScaleLayers(_) | DrawingMutation::CreateLayer(_)));
                if absolute { self.released = None; return Err(Fault::new(FaultOrigin::App, FaultCode::new("drawing.gesture.rerun"), "drawing.gesture-overtaken")); }
                let mut emit = Emit::mutations(mutations.clone());
                emit.effects = effects.clone();
                emit.transaction = transaction.clone();
                return Ok(Some((emit, canvas_window::transient::from_snapshot(original.context.window_transient.as_ref()))));
            }
        }
        let mut dispatched = self.dispatch_gesture(payload, context)?;
        if let (Some(DrawingCommand::CanvasPointerUp(up)), Some((emit, _))) = (command, dispatched.as_ref()) {
            if !up.cancelled && !emit.artifact_mutations.is_empty() { self.released = Some((up.clone(), emit.artifact_mutations.clone(), emit.effects.clone(), emit.transaction.clone())); }
        }
```

### D4. `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs` (matches: 1)
Find:
```rust
#[path = "👯️two-editor-laws/🦀️.rs"]
mod two_editor_laws;
```
Replace:
```rust
#[path = "👯️two-editor-laws/🦀️.rs"]
mod two_editor_laws;
#[path = "🔁️rerun-laws/🦀️.rs"]
mod rerun_laws;
```

## Edits: Item 2, step G1: rows of one edit share one transaction

### G1a. `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🧱️store-components/📥️lifted/🏪️store/🖱️store-cursor-operations/🦀️.rs` (matches: 1)
Find:
```rust
        let media_demand = media_app.map(|app| tool_transaction_demand(original_actor.as_str(), app, ATOMIC_BACKBONE_TOOL))
            .transpose()?.unwrap_or_default();
```
Replace:
```rust
        const GROUPED_EDIT_MARKER: (&str, &str) = ("store", "edit");
        let marker = media_app.map(|app| (app, ATOMIC_BACKBONE_TOOL)).or((admitted_items > 1 && transaction.is_none() && lane == HistoryLane::Document).then_some(GROUPED_EDIT_MARKER));
        let media_demand = marker.map(|(app, tool)| tool_transaction_demand(original_actor.as_str(), app, tool))
            .transpose()?.unwrap_or_default();
```

### G1b. `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🧱️store-components/📥️lifted/🏪️store/🖱️store-cursor-operations/🦀️.rs` (matches: 1)
Find:
```rust
        let minted = if let Some(app) = media_app {
            let (transaction, _) = admit_tool_transaction(original_actor.as_str(), &next_clock, app, ATOMIC_BACKBONE_TOOL, grant)?
                .expect("funded registered original media transaction");
```
Replace:
```rust
        let minted = if let Some((app, tool)) = marker {
            let (transaction, _) = admit_tool_transaction(original_actor.as_str(), &next_clock, app, tool, grant)?
                .expect("funded edit transaction");
```

New files of this round: `…/✏️editor/🧪️tests/🔬️unit/🔁️rerun-laws/🦀️.rs`, `ST/🧪️tests/🧪️published-reload/🧨️reserved-seeds/🦀️.rs`.
Order of application: E1 to E11, E12, E13 to E16, D1 to D4, G1a and G1b; then `apply.py`, `apply-one-copy.py`, and step C on top.

# 🩹️ Round 3: the remaining silent losses

Prepared only; nothing compiled or run. **D1' to D3' replace D1 to D3.** D4 stays.

## Failures and gaps first

- **On the native (wgpu) shell an overtaken edit can still be lost** (with a notice). D5 removes the loss for finished shapes, strokes, pen paths and layer moves overtaken *before* their publication is admitted, but needs step A. A change arriving *during* the commit still needs a rerun, and wgpu has none: its publication carries no operation id to match an action with (`🌉️ProgramBridge/…/📡️operation-publications/🦀️.rs`). Adding one, and the rerun, I have not prepared as exact edits.
- **Skew, node drag and gradient on a layer that itself changed are refused**, and nothing drawn is kept for them (there is no drawn geometry, only a motion). A continued path is kept, as a new path.
- **Edits to another layer land**: the refusal compares only the target layer and its place in the world. No test drives the node or skew case.
- **Too many reruns** (8) end in the stale notice; Enter offers a pen path again, a release is gone with the next press.
- **IME is tested in the guest only** (the draft and its value). The browser text field's composition while the drawing repaints is not tested.
- **G2 to G6 are not prepared.** Only G1 exists. They need the ingest, custody and hub code read line by line.

## Tests

| What | File |
|---|---|
| Pen path finished by Enter, typed value, finished drag, menu command | `…/✏️editor/🧪️tests/🔬️unit/🔁️rerun-laws` (D4) |
| Text typed with composition while the drawing changes | `…/🧪️tests/🔬️canvas-tool/🔤️remote-text` (E17) |
| Remote undo and redo during a reservation | `…/🏪️store/🧪️tests/🧪️published-reload/🔁️remote-history` (E18) |

The size rule for groups and images is in `🧾️hub-atomic-groups.md`.

## Edits

### D1'. `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖐️gesture-owners/🦀️.rs` (matches: 1)
Find:
```rust
    shared_at: u64,

```
Replace:
```rust
    shared_at: u64,
    /// 🔁️ The last commit that published mutations, until the next press: what a rerun after a stale publication repeats.
    retained: Option<DrawingRetainedCommit>,

```

### D2'. `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖐️gesture-owners/🦀️.rs` (matches: 1)
Find:
```rust
shared_at: 0, 
```
Replace:
```rust
shared_at: 0, retained: None, 
```

### D3'a. `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖐️gesture-owners/🦀️.rs` (matches: 1)
Find:
```rust
pub struct DrawingInstanceOperationOwner {
```
Replace:
```rust
/// 📦️ One committed gesture as it was handed to publication, with the document it was computed against.
struct DrawingRetainedCommit {
    command: &'static str,
    release: Option<canvas_pointer_up::CanvasPointerUp>,
    base: std::sync::Arc<DrawingSnapshot>,
    mutations: Vec<DrawingMutation>,
    effects: Vec<semio_plugin::Effect>,
    transaction: Option<protocol::TransactionRef>,
}

/// 🧲️ Whether layer `id` differs, itself or in its place in the world, between `base` and `current`.
fn layer_changed(base: &DrawingSnapshot, current: &DrawingSnapshot, id: &str) -> bool {
    use semio_s_artifact_draw_drawing_model::find_drawing_layer;
    find_drawing_layer(base, id) != find_drawing_layer(current, id) || semio_s_artifact_draw_drawing_editor_tool::layer_world_matrix(base, id) != semio_s_artifact_draw_drawing_editor_tool::layer_world_matrix(current, id)
}

pub struct DrawingInstanceOperationOwner {
```

### D3'b. `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖐️gesture-owners/🦀️.rs` (matches: 1)
Find:
```rust
        let mut dispatched = self.dispatch_gesture(payload, context)?;
```
Replace:
```rust
        let original = payload.original.as_ref();
        if matches!(original.map(|original| original.command.as_ref()), Some(DrawingCommand::CanvasPointerDown(_) | DrawingCommand::CanvasEscape(_))) { self.retained = None; }
        if self.active.is_none() {
            if let Some(replayed) = self.repeat(payload, context)? { return Ok(Some(replayed)); }
        }
        let mut dispatched = self.dispatch_gesture(payload, context)?;
        if let (Some(original), Some((emit, _))) = (original, dispatched.as_ref()) {
            let release = match original.command.as_ref() {
                DrawingCommand::CanvasPointerUp(up) if !up.cancelled => Some(Some(up.clone())),
                DrawingCommand::CanvasCommitDraft(_) | DrawingCommand::CanvasDoubleClick(_) => Some(None),
                _ => None,
            };
            if let Some(release) = release.filter(|_| !emit.artifact_mutations.is_empty()) {
                self.retained = Some(DrawingRetainedCommit { command: original.command.command_id(), release, base: original.snapshot.clone(), mutations: emit.artifact_mutations.clone(), effects: emit.effects.clone(), transaction: emit.transaction.clone() });
            }
        }
```

### D3'c. `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖐️gesture-owners/🦀️.rs` (matches: 1)
Find:
```rust
    fn dispatch_gesture(&mut self
```
Replace:
```rust
    /// 🔁️ The shell's rerun of a commit whose publication went stale: nothing when it already landed; otherwise every
    /// mutation again under the same transaction, except a shear, node drag or gradient on a layer that itself changed, which
    /// is refused, and a path edit on a changed path, which becomes a path of its own.
    fn repeat(&mut self, payload: &DrawingGestureOperationPayload, context: &mut StepContext<'_>) -> Result<Option<(Emit<DrawingMutation, NoConfigMutation, NoDraftMutation>, DrawingCanvasWindowTransient)>, Fault> {
        let Some(original) = payload.original.as_ref() else { return Ok(None) };
        let release = match original.command.as_ref() {
            DrawingCommand::CanvasPointerUp(up) if !up.cancelled => Some(up.clone()),
            DrawingCommand::CanvasCommitDraft(_) | DrawingCommand::CanvasDoubleClick(_) => None,
            _ => return Ok(None),
        };
        let Some(kept) = self.retained.as_ref().filter(|kept| kept.command == original.command.command_id() && kept.release == release && kept.base.id == original.snapshot.id) else { return Ok(None) };
        let current = original.snapshot.as_ref();
        let find = |id: &str| semio_s_artifact_draw_drawing_model::find_drawing_layer(current, id);
        let landed = kept.mutations.iter().all(|mutation| match mutation {
            DrawingMutation::CreateLayer(create) => find(&semio_s_artifact_draw_drawing_model::layer_base(&create.layer).id.to_string_owner()).is_some(),
            DrawingMutation::UpdatePathGeometry(update) => matches!(find(&update.layer_id.to_string_owner()), Some(semio_s_artifact_draw_drawing_model::DrawingLayerNode::Path(path)) if path.segments == update.segments),
            _ => false,
        });
        let window_transient = canvas_window::transient::from_snapshot(original.context.window_transient.as_ref());
        if landed { self.retained = None; return Ok(Some((Emit::default(), window_transient))); }
        let changed = |id: &str| layer_changed(&kept.base, current, id);
        let (mut mutations, mut recovered) = (Vec::new(), false);
        for mutation in &kept.mutations {
            let overtaken = match mutation {
                DrawingMutation::UpdateLayerTransform(update) => changed(&update.layer_id.to_string_owner()),
                DrawingMutation::ReplaceLayerFill(replace) => changed(&replace.layer_id.to_string_owner()),
                DrawingMutation::DragPathPoints(drag) => drag.targets.iter().any(|target| changed(&target.layer_id.to_string_owner())),
                _ => false,
            };
            if overtaken {
                self.retained = None;
                return Err(Fault::new(FaultOrigin::App, FaultCode::new("drawing.gesture-overtaken"), "drawing.gesture-overtaken"));
            }
            match mutation {
                DrawingMutation::UpdatePathGeometry(update) if changed(&update.layer_id.to_string_owner()) => {
                    let id = update.layer_id.to_string_owner();
                    let operation = semio_plugin::AppOperationContext { app_instance_id: original.app_instance_id, parent_document_id: original.parent_document_id.clone(), operation_id: original.operation.operation.0, generation: original.operation.generation.0, canonical_base_revision: original.canonical_base_revision, retained: original.retained, authoring_seed: original.authoring_seed.clone() };
                    let mut session = DrawingSession::new("pen", &operation.authoring_seed);
                    session.identity_cancel = Some(context.cancel_token());
                    let identity = session.with_identity_control(|control| canvas_pointer_down::prepare_identity(current, "path", &operation, control))?;
                    let mut layer = semio_s_artifact_draw_drawing_model::create_drawing_path_layer(identity, "Path", update.segments.clone());
                    if let Some(source) = semio_s_artifact_draw_drawing_model::find_drawing_layer(&kept.base, &id) {
                        let attributes = semio_s_artifact_draw_drawing_model::layer_base(source).attributes.clone();
                        let base = semio_s_artifact_draw_drawing_model::layer_base_mut(&mut layer);
                        base.attributes = attributes;
                        base.transform = semio_s_artifact_draw_drawing_model::affine::drawing_matrix_to_transform(semio_s_artifact_draw_drawing_editor_tool::layer_world_matrix(&kept.base, &id));
                    }
                    mutations.push(semio_s_artifact_draw_drawing_structure::create_layer::mutation::create_layer(None, None, layer));
                    recovered = true;
                }
                other => mutations.push(other.clone()),
            }
        }
        let mut emit = Emit::mutations(mutations);
        emit.effects = if recovered { Vec::new() } else { kept.effects.clone() };
        if recovered {
            let labels = original.context.view_state.as_deref().map(semio_plugin::resolve_labels::<semio_s_artifact_draw_drawing_editor_interaction::terminology::DrawingPlayLabels>);
            emit.effects.extend(labels.map(|labels| semio_plugin::Effect::Notify { message: labels.path_continuation_unavailable.as_str().to_owned() }));
        }
        emit.transaction = kept.transaction.clone();
        Ok(Some((emit, window_transient)))
    }

    fn dispatch_gesture(&mut self
```

### D5 (only after step A). `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖐️gesture-owners/🦀️.rs` (matches: 1)
Find:
```rust
            if let Some(original) = payload.original.as_ref() {
                let selection
```
Replace:
```rust
            if !emit.artifact_mutations.is_empty() && emit.artifact_mutations.iter().all(|mutation| matches!(mutation, DrawingMutation::CreateLayer(_) | DrawingMutation::DragLayers(_) | DrawingMutation::RotateLayers(_) | DrawingMutation::ScaleLayers(_))) {
                emit.depends = semio_plugin::PublicationDependency::Nothing;
            }
            if let Some(original) = payload.original.as_ref() {
                let selection
```

### D6. `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📢️fault-notices/🦀️.rs` (matches: 1)
Find:
```rust
            ("drawing.gesture.command",
```
Replace:
```rust
            ("drawing.gesture-overtaken", LocalizedLabel::native("Another change to this layer arrived first; your gesture was not applied. Repeat it.", "Eine andere Änderung an dieser Ebene kam zuerst; deine Geste wurde nicht übernommen. Führe sie erneut aus.")),
            ("drawing.gesture.command",
```

### E17. `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️canvas-tool/🦀️.rs` (matches: 1)
Find:
```rust
#[path="../🔬️snapping/🦀️.rs"]
```
Replace:
```rust
#[path="🔤️remote-text/🦀️.rs"]
mod remote_text;
#[path="../🔬️snapping/🦀️.rs"]
```

### E18. `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🧪️published-reload/🦀️.rs` (matches: 1)
Find:
```rust
type Wire = ArtifactOperationWire<DemoMutation>;
```
Replace:
```rust
#[path = "🔁️remote-history/🦀️.rs"]
mod remote_history;

type Wire = ArtifactOperationWire<DemoMutation>;
```

# 🧩️ Script and receiver side (2026-12-23)

`python3 -I -B 🧩️prepared-copies/apply-multi-user.py check|apply [store] [gestures] [groups]`. All edits of the chosen sets or nothing; line ends follow the file. It is a source of `check-all-plans.py` (`multi-user`, and `multi-user-after-step-a` for D5). The script, not the blocks above, is what gets applied: it combines E7 with E15 and E16 with E18 so that a second run changes nothing, and it leaves out D1 to D3.

**G1a and G1b are withdrawn.** The tree already stamps `TransactionRef::edit_group` on every commit of several operations, ships it in one batch of at most 1 MiB and the hub takes or refuses that batch whole (`RASTER-PLUGIN-END-TO-END/notes-save-and-reopen-2026-12-22.md`). G1a would have replaced that ref and its ordered member ids. G3 to G6 as listed above are not written: they would compete with that design.

**G2 (receivers, set `groups`, edits G2a to G2j).**
- Works then: the operations of one commit that arrive in one message are one edit at the receiver: one history entry, one refusal unit, one fold and one replay instead of one per operation. A second delivery changes nothing.
- Does not: operations of one commit that arrive in separate messages, or that wait for a missing dependency, still become separate edits. A catch-up or late join that cuts the log inside a commit is not checked. A tool transaction authored over time stays one edit per operation, as before.
- Law: `🏪️store/🧪️tests/🧪️supersede-replay/🧺️received-whole-edit` (mounted by G2j). Nothing compiled or run.

## 🚚️ Sets `catchup` and `limits` (2026-12-23)

- **H1 (`catchup`):** the hub's tail reader put at least 256 envelopes of any size into one frame, while a receiver takes at most 1 MiB and 8 192 envelopes, so a catch-up over large commits could not be installed. It now closes a frame before a commit that would not fit. It never cut inside a commit and still does not. `grouped_frontier_frames` and `handle_frontier_advertise` still send one frame; no client in the tree sends `FrontierAdvertise`.
- **L1 to L7 (`limits`):** the size check before admission only counts `sync_bounded` operations (draw declares none) and no inverses. The batched fold now charges every forward operation (inverses never travel; L4 is removed) of a publication that leaves the device and refuses before the first write; new notice text.
- Item 2 needs no holding buffer: see the rule in `🧾️hub-atomic-groups.md`.
- Not covered: history written while not shared can hold an oversized edit, which the hub refuses once the document is attached; the inline `replay_mutations` path is not charged.
