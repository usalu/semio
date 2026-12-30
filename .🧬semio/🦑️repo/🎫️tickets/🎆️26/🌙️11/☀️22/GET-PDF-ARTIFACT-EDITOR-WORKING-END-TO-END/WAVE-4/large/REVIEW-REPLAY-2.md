# Review: replay adopts a replaced state whole, and runs ahead

## Verdict: LAND (this version), with the follow-ups below

This applies to the staged set as of 2026-12-25 03:31 (`📬️paged-one-item/❄️cold-apply/🦀️.rs`, md5 `4af327d979661febb0f52b7bdd76ff9e`). The set changed while I was reviewing it.

- The version I first read (`displaced_states_drop_whole` returned `true` for every cold factory) was **do not land**.
- The current version makes it opt-in (`ColdMutationDiff::DISPLACED_STATES_DROP_WHOLE`, default false, only `NoteDiff` sets it). That closes the problem.

If anyone holds or applies an earlier copy of the set, do not use it.

Nothing was compiled or run. Paths below are relative to `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/` unless they start with `✏️s` or `🧰️framework`.

## 0. What was wrong in the superseded version (kept because it shows what the flag protects)

Proved from code. Loading a history with two or more applied forwards would drop the post state of forward 1 plainly (`🏗️initialization/🏃️runtime/📥️lifted/🔁️replay/🦀️.rs:49`). After forward 1 the old state is shared with the genesis, so only a holder is lost. From forward 2 on, the runtime is the last holder.

- generation2d and generation3d: `FlowHostSnapshot.layout: OrderedMap<WidgetLayout>` asserts on drop when non-empty (`🧰️framework/🔨️modules/🌱️value/🗂️ordered/🦀️.rs:104-105`, active in release). `GenerationPlayRoot` panics when non-empty. Result: the load panics.
- raster (editor and viewer): `RasterSnapshot.assets: RasterOwnedMap` asserts on drop when non-empty. Result: the load panics for a document with an asset.
- fem2d and fem3d: `nodes` and `materials` are `SealedShared`. Dropping the last alias hits a `debug_assert` in debug builds. In release it calls `abandon()` and leaks the list (inferred from `retire`/`abandon`).

All of these use `ColdMutationApplyFactory` and none declares the new constant, so they keep the item-wise route now.

## 1. One replayed edit, before and after

Common to both, per forward:

1. The runtime owns `current: Arc<P>`. For the first forward this is the genesis `Arc`, shared with the envelope's genesis.
2. A registry read lease (second holder) is given to the producer as `base`.
3. The producer clones `base` into its own `post`, applies the diff in place on `post`, and wraps it as `next: Arc<P>`. A refused operation produces no `next`, and `post` is retired item by item by the producer close.
4. The fold moves `next` out, cancels and closes the producer (the lease returns), and settles the returned read (the alias is dropped, `current` still holds the state).

Adoption:

- **Before (and still the default):** `current` moves into a retirement frame that walks and releases the old state one owner per turn. Then `current = next`.
- **After, opted-in diff types only:** `current = next` in one assignment. The old `Arc` is dropped there. A uniquely held state is freed in that one turn. A shared one (genesis) only loses a holder.

The initial state is owned by the envelope/genesis and released at close, unchanged.

## 2. Ways the result could differ

- **Document content, order, commit digests, undo/redo entries, checkpoints, alternatives:** no difference. The change is only how the displaced `Arc` is released, after the producer has finished. `CommitApplied`/`CommitRedo`, supersession folding and checkpoint selection are untouched.
- **Refused or failing operation:** never sets `next`, so never reaches adoption. A half-applied `post` is never published.
- **Cancellation:** when closing, `🏗️initialization/🔁️replay/🧬️native/🦀️.rs:190-193` retires `next` item-wise before line 208 is reachable. `current` is retired by the runtime close.
- **Budget runs out between steps:** `adopt_native_next_whole` either does nothing or does the whole move. `next` stays parked and the next turn retries.
- **Empty history:** no adoption. **One forward:** the only displaced state is the shared genesis. **Shared with another holder:** only a count is dropped.
- **Merges:** the live edit path (`ArtifactStoreOneItem`) is not touched.
- **RetainedCloneFactory, paged-one-item factories, custom implementors** (raster replay, xlsx, draw, sourcing, FixtureAuthoringFactory, the transient test double): inherit the default `false`. No factory wraps another and would need to forward the method.
- `RetainedColdMutationApplyFactory` (norm EN1990) goes through the same impl and is opt-in the same way.

## 3. Accounting

- `StepContext`: zero performed work is accepted (`with_original_effect_at` cancels the action). One item and the copy bytes are consumed. A zero-progress return cannot loop: `physical_work` checks admission first.
- **Low, proved:** the whole-drop receipt reports no `released_bytes` and no work, although the turn frees the old state. The capacity charged at `Stage::Share` for the `Arc` is never shown as released. I found no production invariant that needs these to balance. A heap-accounted law (`requested, released == receipt`, as in the replay unit tests) would fail if run on an opted-in producer (inferred; those laws use a non-opted producer).
- **Low, proved:** the drop is unbounded in one turn, with no fuel charged and no cancellation inside it. For a very large note this is a single long pause per forward.
- **Trivial, proved:** `🧬️native/🦀️.rs:160` still quotes the old `adopt_native_next_demand` (more than needed). When closing, line 155 answers first. No deadlock.
- **run_ahead** (`🏗️initialization/🔁️replay/🦀️.rs:857-867`, `funds_run_ahead` 1008): the loop stops on fault, cancel, deadline, half fuel, half loan, or an unchanged `(progress, work, phase)`. A construction that does not fit the remaining loan returns `Pending`; only the turn ceiling refuses. `step` now surfaces a failure left by `run_ahead` before running another turn. Cancellation requested by the job is set before `run_ahead` in plugin `♻️lifecycle`. I found no way to loop without progress.

## 4. An edit in the middle that cannot be applied

The load succeeds and says nothing. This is **unchanged by this set**.

- `ColdReplayEdit` returns `Refused` with messages (including a fatal one for a failed apply).
- The initializer runs in `HistoryPrefix` mode, where `ArtifactDerivedOperation` retires the messages (`🔁️replay/🎮️operation/🌱️derived/🦀️.rs`, `step_turn`, the `MutationMessageLedgerRetirement` arm).
- `prepared.next` is `None`, the current state is kept, and the edit is still committed to history.

The person sees a document without that change and no notice. Only a producer *error* (not a refusal) becomes `RetireFault` and a failed load.

Severity: high as product behaviour, pre-existing, not a reason to hold this set.

## 5. Tests

- The whole-drop path is exercised by one test only: note `the_work_of_a_load_grows_linearly_with_the_added_blocks`. It compares the loaded document and the saved bytes with the authored ones, so a wrong adoption would fail it. It uses only added text blocks: no cancellation, no refused operation, no groups, images, tables or removals.
- The replay unit tests, including the new run-ahead law, use a non-opted producer, so they cover the item-wise route.
- The run-ahead law compares snapshot and content revision over 24 edits. It does not cover cancellation, a refused operation, supersessions or a tight grant while running ahead. The `turns * 8` bound is unverified (not run).

**Most valuable missing test:** a store law with a demo snapshot whose `Drop` asserts (for example one holding an `OrderedMap`), loaded through the cold factory for at least three operations with the constant left false. It fails at once if the default or the gating regresses. The set's README lists it as not written.

**Follow-up (medium, inferred future risk):** nothing enforces the opt-in's promise. A field with an asserting `Drop` added later to `NoteSnapshot` compiles and then panics on loading two or more edits. A marker trait required on the owned field types, or that law per opted-in family, would catch it.

## 6. Compile check by reading

No errors found.

- `ColdMutationDiff` is re-exported by `semio_os_spr` (`📡️spr/🦀️.rs:92`). `ColdMutation::ReferenceDiff: ColdMutationDiff<P>` holds, so `cold-apply/🦀️.rs:659` resolves. There is no `dyn ColdMutationDiff`, so the associated const breaks no trait object.
- Both new trait methods have defaults, so no implementor breaks (`displaced_states_drop_whole`, `run_ahead`). I checked the test implementors of `ArtifactStoreInitializationAuthority`.
- `original_work_units_spent` and `retained_progress` reach `StepContext` through `Deref`. `Phase` is `Copy + PartialEq`.
- Imports and borrows in `adopt_native_next_whole` and the native fold look sound.
- `NoteMutation` declares `reference_diff = NoteDiff`, so note really is opted in.

## Smaller notes

- PDF is not opted in by this set. The two one-line additions are in the README for PDF's own set. A type scan found no asserting `Drop` in `PdfSnapshot`, so adding them looks safe. Without them PDF keeps the old load cost.

## Not checked

- No compile, no test run, no browser.
- The drop safety of `NoteSnapshot` and `PdfSnapshot` rests on a textual type scan plus spot reads. It can miss macro-generated types, and it looked for `Drop` impls, not for `ManuallyDrop` fields without one (which would leak). I spot-checked `RetainedOrderedMap` and `ArtifactChild`.
- The other files in the staged set (typed refusals, identity filter, field bound, stored-operation "stale" change and the rest).
- Whether the native decode control has a cumulative capacity limit that many units in one job step could reach on very large documents. The run-ahead law is too small to show it.
