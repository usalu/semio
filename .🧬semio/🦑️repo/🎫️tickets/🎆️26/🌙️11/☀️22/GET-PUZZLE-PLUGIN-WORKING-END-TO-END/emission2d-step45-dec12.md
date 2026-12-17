# emission2d steps 4 and 5 (2026-12-12): research verdict, no source changed, nothing built or run

Status: BLOCKED on a design correction. No file under S2 or the framework was edited, no test or build was run.
Reason: reading the framework showed that steps 4 and 5 as written (a bespoke raster-shaped cursor and parent per dimension) duplicate a generic route that already exists, and that the real 2D blockers are elsewhere. Writing the bespoke code would have repeated the per-kit copy the funded-kits audit wants to remove, and could not be law-verified against the other two agents' unfinished impls.

## 1. The generic cursor and parent already exist in the framework

Path: `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📬️paged-one-item/` (re-exported as `store::...`).
- `store::PagedOneItemPreparationFactory<S, M, store::MutationApplyEdit<S, M>>` and the constructor `store::mutation_apply_preparation_factory::<S, M>()` (bound: `S: SnapshotProjection<Output = S>`, `M: RetainedMutation<S> + ArtifactCanonicalJsonTree`).
- `MutationApplyEdit` (`🧬️mutation-apply/🦀️.rs`, 619 lines) is exactly the requested cursor: stages Birth -> Decide -> Source -> Plan -> Preflight -> Inverse -> Commit -> Join -> Publish -> Done over `RetainedMutationOwner` and `RetainedDiffOwner`, with central `inverse_admission`, in-place `commit` under the capability, a full close ladder with pending-reply recovery, and the sealer through `ArtifactStoreOneItemSealer`.
- Its law tests (`🧬️mutation-apply/🧪️tests/🦀️.rs`, toy `Document`) use `observe_heap_allocations_on_this_thread` and cover cancellation after decision, mid-inverse, mid-preflight, large documents, recovery of pending replies. Already mounted by bitmap (wfc), idml and layout (`store::mutation_apply_preparation_factory`, `PagedOneItemPreparationFactory<..., MutationApplyEdit<..>>`).
- The old per-kit `OneItemOwners` parent (`📬️paged-one-item/📬️owners`) is what 2D/3D/5D use today; `cold_mutation_apply_preparation_factory` is the unfunded cold twin.

Consequence: step 4 (cursor) and step 5 (parent + `advance_publication`) are already one generic implementation for every dimension. What a dimension supplies is only: `S: SnapshotProjection<Output = S>` for the store snapshot, `impl RetainedMutation<S> for Mutation`, `impl RetainedDiff<S> for Diff`, `ArtifactCanonicalJsonTree` for the mutation, then mount `store::mutation_apply_preparation_factory::<S, M>()` (plus `document_store_owners` wiring as in bitmap's `artifact-editor`).

## 2. The real blockers for 2D (found, not fixed)

1. No `SnapshotProjection` for `PagedList` or `PagedUtf8`. Existing impls (`🌱️value/📽️projection/📦️owned/🦀️.rs`): `String`, `Vec<T: RetainedClone>`, `Option<T>`, `[T; N]`, scalars, `SealedShared<T>`, `PersistentList<T>`, plus the `#[derive(SnapshotProjection)]` for records of such fields. `Puzzle2dSnapshot` (PagedList/PagedUtf8 fields) therefore cannot derive it. 3D and 5D use `Vec`, so they are not blocked here. The fix is ~10 lines each in the crate that owns the cursor (model: `Vec<T>` via `OwnedFieldProjection<Self>`), but the impl must sit in a crate that sees both the trait and the type: `snapshot-projection` -> `retained-clone/contract` -> `paged-clone` -> `paged-list` is already a dependency chain, while `value-paged` -> `persistent` -> `snapshot-projection` makes a `projection -> paged` edge a cycle, so `PagedUtf8` must be implemented inside `value-paged` and `PagedList` inside its own crate (new path deps, so every `Cargo.lock` that holds those packages needs the dependency line added by hand to stay valid under `--locked --offline`). Not attempted: too many lock files and a shared compiler lock to do blind.
2. The 2D store snapshot is `Puzzle2dPlaySnapshot` (wrapper: `Arc<Puzzle2dSnapshot>` + `OnceLock` caches + `publish_typed_from`), not `Puzzle2dSnapshot`. The generic route needs `SnapshotProjection<Output = Self>`, `RetainedDiff<Puzzle2dPlaySnapshot>` and `RetainedMutation<Puzzle2dPlaySnapshot>`. The two parallel agents implement the traits for `Puzzle2dSnapshot` (design section 3/4). Someone must either make the retained impls generic over a "typed authority" accessor or decide that the store snapshot becomes the plain typed record (the caches move out). This decision is the true step 5 prerequisite and belongs to the coordinator. 3D/5D have the same wrapper.
3. The derive `SnapshotProjection` also requires every record and enum nested in `Puzzle2dSnapshot` to project (derive for records, `ImmutableRootProjection` for enums such as node anchor and compat specificity). Mechanical sweep, not done.

## 3. If the coordinator still wants a bespoke cursor

It would be a generic `RetainedOneItemApply<P: RetainedClone, M: RetainedMutation<P>>` placed next to `📬️paged-one-item` (so 2D, 3D and 5D share it; `RetainedMutationOwner` and `RetainedDiffOwner` carry no `SnapshotProjection` bound, only `RetainedClone` for the post). It would replace `ApplyProducer`/`Call`/`Action` from `MutationApplyEdit` with a `RetainedClone`-driven Clone stage (`PagedListCursor` is stepwise: `retained_clone/📋️paged-list`, derive `RetainedClone` on `Puzzle2dSnapshot` already yields it). That duplicates about 600 dense lines of the existing edit; I recommend closing gap 1 instead.

## 4. Verified vs not

Verified (by reading): the trait shapes `RetainedMutation`, `RetainedMutationLeaf`, `RetainedDiff`, `RetainedDiffApply`, `RetainedDiffOwner`, `SnapshotProjection`; that `MutationApplyEdit` is generic and already used by three plugins; that no `SnapshotProjection` impl exists for `PagedList`/`PagedUtf8`; the dependency cycle risk.
Not verified: everything dynamic. No build, no law run, no toy model written, no trait changed. The claim that `MutationApplyEdit` satisfies the exact-heap law for 2D is untested (it is tested on the framework toy only).

## 5. Recommended next lanes (in order)

1. Framework lane: `SnapshotProjection` for `PagedList<T, N>` and `PagedUtf8<N>` with a prefix-and-cancel law modelled on `quick_immutable_snapshot_projection_composed_record_every_prefix` plus lock-file lines.
2. Coordinator decision on the `Puzzle2dPlaySnapshot` wrapper (section 2.2), then tell the diff/mutation agents the target type.
3. 2D snapshot: derive `SnapshotProjection` (by-value) on `Puzzle2dSnapshot` and nested types.
4. Mount `store::mutation_apply_preparation_factory` in step 6; delete `OneItemOwners` users and the cold route there; the Config lane is the same factory with `Puzzle2dConfig` (check its snapshot shape: probably small enough for `ImmutableRootProjection`/derive).

## 6. Follow-up (coordinator decisions, same day): what landed and what was verified

Landed (source):
- `SnapshotProjection for PagedList<T: RetainedClone, N>`: `🧰️framework/🔨️modules/🌱️value/📽️projection/📦️owned/🦀️.rs` (new path dependency `semio-framework-value-paged-list` in the projection crate manifest).
- `SnapshotProjection for PagedUtf8<N>`: appended to `🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/📦️paged/🦀️.rs` (crate `semio-framework-value-paged`, new dependency on `semio-framework-value-snapshot-projection`; placed there because `value-paged -> persistent -> projection` makes `projection -> value-paged` a regular-dependency cycle).
- Dev-dependency `semio-framework-value-paged` on the projection crate (integration test only).
- Every `Cargo.lock` that holds those packages (216 files outside `.cache`, found by grep) got the new dependency lines by script (sorted). Verified `--locked --offline` for the framework workspace lock (test run below). The 2D workspace lock passed once (run em12c-2, 16:41) and then went stale because another lane edited `retained-clone` test crate `Cargo.toml` (added `semio-s-artifact-puzzle-2d-diff`, `semio-framework-value-clone-source-testing`, a `retained-mutation` test) without a lock refresh; that is theirs, so no 2D run could be repeated after the derive.
- 2D: derive `semio_framework_value::SnapshotProjection` on `Puzzle2dSnapshot` (with `by_value_projection`), `Puzzle2dCamera`, `Puzzle2dMeta`; manual owned-field projection for the two scalar enums (`🧬️schema/🧱️records/🦀️.rs`, end of file). Only these three structs need the derive (all other records are elements of `PagedList` or `Option` and use the clone cursor).

Verified by running (log em12c-6, `repo capacity` lane, 4000 MB, 7 passed, 0 failed):
`cargo test -p semio-framework-value-snapshot-projection --test paged_record` (file `🧪️tests/paged-record.rs`, derived record `{value: String, text: PagedUtf8, rows: PagedList<String> (500 rows, 3 pages), nested}` through the real effect harness):
- exact heap == receipt on every advance, take and close step (assertion inside the harness loop);
- projection equals the source (text, 500 rows, nested) on take;
- cancellation at cuts 1,2,3,4,5,10 and at 60,150,300,520,600 advances closes the cursor and the source to empty;
- publish and retire of the output box; recovery after an unwound turn; zero-allocation seed.
Verified by compilation only: the 2D derives compiled in run em12c-2 (the 2D library and its snapshot/records crates built; the only error was the other lane's `retained-mutation` target).

Not done:
- Decision 2, the wrapper adapter (`RetainedTypedRoot`): not written. Findings: (a) a blanket `impl<D: RetainedDiff<T>> RetainedDiff<W> for D` is impossible: coherence rejects it because it overlaps every existing explicit `RetainedDiff<X>` impl (the trait is local to the framework crate, downstream may implement it for any `X`); so each dimension instantiates a macro or a local adapter. (b) No signature blocks the delegation: `RetainedCloneRef::project(discriminator, |w| &*w.typed)` maps `RetainedCloneRef<W>` to `RetainedCloneRef<T>` (identity-preserving), and `RetainedDiffApply::commit(&mut P)` can reach `Arc::get_mut` on the uniquely owned typed Arc produced by the projection. (c) The hard part is `SnapshotProjection for W`: its `take_into` must allocate the new `Arc<T>` funded and receipted (quote capacity = `Arc` allocation, release = the projected `Box<T>`) and the staged typed output must be closeable on every cancel cut. Estimated at ~300 dense lines for the projection cursor (about 28 trait methods) plus ~120 for the two delegating adapters (`RetainedDiffApply` about 28 methods, `RetainedMutationPreparation` about 24). The fallback (plain record as store snapshot, caches moved to the view side) was NOT taken; nothing depends on it yet.
- Decision 4 on the 2D types: not run (no exact-heap law over `Puzzle2dSnapshot` itself; the 2D crate lacks the effect-bank/allocator dev-dependencies and its lock is stale, see above). The generic law above covers `PagedList` and `PagedUtf8` fields, which are the new parts.

## 7. Wrapper adapter attempt (2026-12-12, em12c)

Status: NOT written. No adapter code, macro or law exists; the hard part is the projection cursor, not the delegating types.

Findings:
- No `SnapshotProjection` exists for `Arc<T>`/shared roots; `ProjectionOutput<T>` is sealed to `T` and `Box<T>`, so a derive record cannot hold an `Arc<T>` field without extending that seal.
- A `SharedRootProjection<W>` cursor must implement the full `SnapshotProjectionCursor` protocol (28 methods incl. `recover_*` variants, original birth/control close ladder through `RetainedCloneClose`, `OriginalEffectReply` scopes). The derive-generated record cursor for this is 30 KB of generated code (`🌱️value/✨️derive/📽️projection/🦀️.rs`); there is no reusable combinator.
- Funded primitives that fit the publication stage exist: `admit_shared_allocation_from` (one grant, quote `shared_allocation_slot_demand::<T>()`, work `shared_allocation_work_demand()`, receipt `retained_capacity_bytes = shared_allocation_bytes::<T>()`, needs `T: SnapshotProjection<Output=T>` which `Puzzle2dSnapshot` now satisfies via `by_value_projection`), and `try_uninitialized_arc_into` + `publish_uninitialized_arc_from` + `release_uninitialized_arc_from` for the split alloc/publish/release ladder.
- Delegating `RetainedDiffApply`/`RetainedMutationPreparation` types are feasible via `RetainedCloneRef::project`; blanket impls are impossible (coherence), so a macro is required.
- Recommended design: (1) `SharedRootProjection<W>` staged Inner(T cursor) -> Staged(T, via inner take) -> Arc(admit_shared_allocation_from) -> wrap with empty caches, closing by retiring staged T through `RetainedCloneClose` and releasing any uninitialized Arc; (2) laws on a toy wrapper modelled on `🌱️value/📽️projection/🧪️tests/paged-record.rs`; (3) macro; (4) 2D instantiation once the router and mutation agents land their impls and the 2D lock is refreshed.
