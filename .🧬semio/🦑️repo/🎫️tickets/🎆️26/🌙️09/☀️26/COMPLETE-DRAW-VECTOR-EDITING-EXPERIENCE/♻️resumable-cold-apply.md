# ♻️ Resumable cold apply for the framework store

Design only, by reading (2026-12-24). No code, nothing compiled or run. For the owner of `ST` = `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store`. `C` = `ST/📬️paged-one-item/❄️cold-apply/🦀️.rs`, `R` = `🧰️framework/🔨️modules/📡️replication/🎮️mutation`.

## Problem

- **One uninterruptible turn.** `Decide` runs `diff`, `inverse` and `apply_diff_cold` (clone + apply) in one `advance` (`C:218–244`).
- **The mutation is not billed.** Publication demands `snapshot_bytes(base)` plus headers as copy bytes (`C:182`, `C:219–225`). `heap_quote` is never read there.
- **A misfit hangs.** The host grants 1 MiB copy and release per turn (`🔌️plugin/🏇️mounted-owner/🦀️.rs:57–58`). A larger demand returns `Blocked` every turn; `advance_with_turn_ceiling` is not overridden, so no refusal follows.
- **Replay hangs sooner.** The projection asks `snapshot_bytes` of copy (`C:375–384`). The edit asks `4 × (snapshot + mutation) + 4096` of release and capacity (`C:44–48`, `C:506–510`) and returns empty progress until granted: above about 256 KiB of measured document it never is.
- This also applies to the families that install bounds today (process3d, en1990, playground, sourcing, playbook), as far as their documents reach these sizes.
- **Draw installs no bounds** (`✳️any/✏️editor/💾️store-preparation/🦀️.rs`, `ColdMutationApplyFactory::default()`): no hang, nothing accounted, three copies per mutation (`R/🔺️diff/🦀️.rs:119–120`, draw `apply-delta/🦀️.rs:737`, `:41`).
- **One-copy adoption is not in the tree.** `adopts_staged` with `bounds.is_none()` exists only in `🧩️prepared-copies/apply-one-copy.py`; its test `ST/🧪️tests/🧪️tool-transaction/🧩️one-copy` is unmounted. Every batch item copies today (`ST/⚙️engine/🧳️bundle/🦀️.rs:253`).

## Decide first: a resumable apply already exists

The retained family (`mutation_apply_preparation_factory`, `ST/📬️paged-one-item/🧬️mutation-apply`) already steps decide, preflight, inverse and `commit_retained_diff`, for publication and replay. Draw has a `RetainedMutation` for part of it (drag, artboard, single field patches), lists structural, root, asset and multiple-payload rows as unsupported (`✳️any/🧬️schema/🔺️diff/🧳️retained/🔣️.json`), and its editor store uses the cold factory. Completing it means hand-written stepped owners per mutation kind; no `SnapshotProjection` for `DrawingSnapshot` was found either.
The design below is recommended because one driver also serves the five cold families that install bounds. If the store's owner prefers one resumable path only, finish the retained family and take from here only the ceiling refusal, the adoption and the tests.

## Change

One engine for publication and replay: **project** (copy of the base) → **decide** (diff and inverse) → **check** → **write** → **seal**. The store already has the two stepped interfaces, `SemanticProjection` and `SemanticEdit` (`ST/🔁️replay/🎮️operation/🧬️native/🦀️.rs:52`); only replay uses them. Publication drives them too, instead of `apply_diff_cold`.

In `R` (the capability is minted only there), two opt-in subtraits, so no existing `impl` changes:

```rust
pub enum ColdStep<T> { Progress(RetainedCloneProgress), Complete(RetainedCloneProgress, T) }

pub trait ResumableColdDiff<P>: ColdMutationDiff<P> {
    type Cursor: Default + RetireOwned;
    fn apply_demand(&self, cursor: &Self::Cursor, target: &P, body: usize) -> Result<RetirementDemand, ValueError>;
    fn apply_step(&self, cursor: &mut Self::Cursor, target: &mut P, capability: ApplyCapability,
                  grant: RetainedCloneGrant) -> MutationApplyResult<ColdStep<()>>;
}
pub trait ResumableColdMutation<P>: ColdMutation<P, ReferenceDiff: ResumableColdDiff<P>> {
    type Decision: Default + RetireOwned;
    fn decide_demand(&self, decision: &Self::Decision, base: &P, body: usize) -> Result<RetirementDemand, ValueError>;
    fn decide_step(&self, decision: &mut Self::Decision, base: &P, grant: RetainedCloneGrant)
        -> Result<ColdStep<(MutationOutcome<Self::ReferenceDiff>, Vec<Self>)>, ValueError>;
}
pub fn advance_diff_cold_into<P, D: ResumableColdDiff<P>>(diff: &D, cursor: &mut D::Cursor,
    target: &mut P, grant: RetainedCloneGrant) -> MutationApplyResult<ColdStep<()>>;
```

In `C`: `ColdMutationApplyFactory<S, M, Projection, Edit = ColdReplayEdit<S, M>>`, a `ResumableColdEdit<S, M>: SemanticEdit<S, M>` over the subtraits, and an alias `ResumableColdMutationApplyFactory` (like `RetainedColdMutationApplyFactory`). `ColdReplayEdit` stays the one-step edit for every other family.

```rust
pub struct ColdPreparationBounds<S, M> {
    pub maximum_bytes: usize,            // admission only
    pub mutation_bytes: fn(&M) -> usize,
    pub snapshot_bytes: fn(&S) -> usize, // admission only
    pub clone_bytes: fn(&S) -> usize,    // what one clone physically copies (handles when rows are shared)
}
```

`heap_quote` and `ColdHeapQuote` go: the one-step edit quotes `clone_bytes` (copy) and `mutation_bytes` (capacity, release), the resumable edit its next step.

## Quoted per step

| step | copy | capacity | release |
|---|---|---|---|
| project | the projection cursor's next step (`ClonedProjection`), or `clone_bytes` once | pages born | 0 |
| decide | rows read into the inverse | inverse and diff pages born | 0 |
| check | headers | index pages | 0 |
| write | rows copied on write in this step | rows and pages born | last-holder bytes of displaced rows |
| seal | as today | as today | 0 |

The one-step edit quotes the whole clone and the mutation in one turn. A resumable step takes as many changed rows as the grant holds, at least one. A single indivisible demand above the **turn ceiling** is a typed `WorkLimit` refusal (`advance_with_turn_ceiling`); above only the current grant it is `Blocked`. A permanent `Blocked` must not exist.

## Atomicity and rollback

- The live document is not touched before `Publishing`; the post is private. Refusal or cancel retires it.
- **Contract: `apply_step` may refuse only before its first write.** Checks read the untouched target across as many turns as needed, then writes cannot fail. No journal. Replay needs this, because it keeps a refused operation as a recorded no-op on the same state. A fault after the first write poisons the post: the whole preparation or replay ends, never a no-op.
- Preparation now spans turns, so a remote change can make it stale more often. The existing generation and revision check refuses it; the caller restarts or holds ingest (decide with `🔎️review-store-settling.md`).

## One-copy adoption

- `adopt_staged(Arc<S>)` on the preparation, `adopts_staged(&M)` on factory, batch authority and source, as drafted in `apply-one-copy.py`, **without the `bounds` condition**: `!mutation.may_emit_foreign_steps()` (those read the prebase in `original_proposal_forward`).
- Item 1 projects from the live snapshot. Later items take `stage.post` (no lease), skip project and decide from it. A shared `Arc` falls back to project.
- Refusal in any item closes the batch; the adopted post retires with it, the live document is unchanged.

## Replay

`ResumableColdEdit` holds `Decision` and `Cursor`; `demands` quotes the next step and `advance` returns `Progress` until complete. Same code as publication. The unfunded folds (`fold_operation`, `fold_recorded`) stay one-call, a separate question.

## Receipts and retirement

- Every turn returns a `RetainedCloneProgress` no larger than the grant and reports its work; a turn that examined rows counts items, so `record` does not read it as `Blocked`. `checkpoint.completed_items` drives the progress display.
- `Decision`, `Cursor`, diff, inverse, post and adopted root are owned fields of the preparation. `cancel` and refusal retire them through the close ladder under funded demands; `terminal_is_empty` requires all of them gone. No `retire_cold` of a large diff as a plain drop, no bare drop on any path.

## Callers that change

- `R/❄️reference`, `R/🔺️diff`: the subtraits and the new entry.
- `C` as above; adoption also in `ST/⚙️engine/🧳️bundle`, `ST/🎮️one-item/📬️publication`, `ST/📬️paged-one-item/📬️owners`.
- Bounds installers (`heap_quote` out, `clone_bytes` in): process3d `📏️envelope`, en1990 `🧊️cold-bounds` and its physical test, playground editor, sourcing curation (two), playbook editor, `ST/📬️paged-one-item/🧪️tests/❄️cold-replay`.
- Draw: the two resumable traits (check-then-write as in `apply-index.py`), the store preparation picks the resumable factory, forwards `adopts_staged`, installs bounds.
- Unchanged: users of `ColdMutationApplyFactory::default()`.

## Tests

`ST/📬️paged-one-item/🧫️fixtures/♻️resumable-cold-apply/🔣️.json`, schema-checked: rows (count, bytes), operations, grant, expected document, outcome and counts. Expected documents are reproduced with `fast-json-patch` in a TypeScript twin; the fixture is checked with Ajv.

1. A document and a list operation far above 1 MiB publish; every receipt stays within the grant; progress only rises.
2. A refusal at item 3 of 5 and a cancel at **every** turn index leave document, leases and retirement slots as before.
3. Five batched mutations equal five single ones and project once.
4. One changed row copies the same bytes at 100 and 10,000 rows.
5. Replay of the same log gives the same document and messages under the smallest and the largest grant.
6. A row above the ceiling is refused with `WorkLimit` and never loops.

## Order

1. Fixture and red tests (1 and 2) against today's store.
2. Ceiling refusal: ends the silent hang for every family. Then the subtraits.
3. Publication on projection + edit; then replay.
4. Adoption.
5. Bounds signature and all installers in one change.
6. Draw: shared rows (`apply-shared.py`, so `clone_bytes` is handles), the two resumable traits, then install bounds.
