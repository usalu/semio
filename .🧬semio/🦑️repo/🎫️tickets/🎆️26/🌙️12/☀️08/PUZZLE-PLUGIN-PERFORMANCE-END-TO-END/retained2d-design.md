# retained2d design: funded in-place publication for the 2D Puzzle editor

Status: design only. Source paths are relative to
`✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any` (call it S2).
Raster reference paths are under `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster` (call it R).

## 1. What must be replaced (measured by prep2d/fund2d)

`Puzzle2dArtifactStorePreparation::advance` (S2/✏️editor/🧰️kit/🦀️.rs:279) has two unfunded phases:

| phase | call | unpaid heap (req/rel, turn 0) |
|---|---|---|
| 0 | `mutation.inverse(base)` | 1932 / 958 |
| 0 | `apply_diff_cold(mutation.diff(base).diff(), base)` (`Arc::make_mut` deep clone, apply, `forget_derived`) | 11643 / 5254 |
| 1 | `authority.prepare_one_item(next_edit(..), Arc::new(post))` (`Box<Edit>`, edit digest, ids) | 14279 / 7993 |

All three return `RetainedCloneProgress::default()`; this is exactly the law gap
(87461,48384 observed vs 59607,34179 paid). `Puzzle2dConfigStorePreparation` (same file, line 28) has the identical pattern for
`Puzzle2dConfig`; it is out of scope for the 2D artifact law but must follow the same route afterwards (section 8).

## 2. The 2D mutation kinds (schema `S2/🧬️schema/🧬️mutations`, enum in `🦀️.rs`, `KINDS`)

36 leaves, every one a `dsl::MutationLeaf` whose `ColdMutationKind::diff` lowers to one `Puzzle2dDiff`
(`S2/🧬️schema/🔺️diff/🦀️.rs`). `Puzzle2dDiff` has seven fields: `artifact`, `schema`, `camera`, `nodes`, `edges`,
`target_regions`, `meta`. No mutation writes `artifact`, `schema` or `camera` (documented: no camera mutation,
no whole-document mutation; reset/import go through `ArtifactStore::reset`). So every kind collapses onto four
fragment families:

| family (diff field) | leaf type | mutation kinds |
|---|---|---|
| `nodes: Puzzle2dNodesDelta` insertion | `Puzzle2dNodeInsertion` | create-node |
| `nodes` removal (+ cascade `edges`) | `Puzzle2dNodeRemoval` | delete-node (cascade severs every edge on the node's handles, inverse re-creates and re-connects) |
| `nodes` modification, scalar patch | `Puzzle2dNodePatch` | move-node, scale-node, replace-node-geometry, change-node-kind, edit-node-text, change-node-icon, change-node-visible, change-node-locked, change-node-root, change-node-anchor |
| `nodes` modification, nested `handles: Puzzle2dHandlesDelta` | `Puzzle2dHandleInsertion/Removal/Modification` + `Puzzle2dHandlePatch` | add-node-handle, remove-node-handle, replace-node-handle |
| `edges: Puzzle2dEdgesDelta` | `Puzzle2dEdgeInsertion/Removal/Modification` + `Puzzle2dEdgePatch` | connect-handles, disconnect-handles, replace-edge-geometry, change-edge-kind, change-edge-tips, change-edge-visible, change-edge-locked |
| `target_regions: Puzzle2dTargetRegionsDelta` | `Puzzle2dTargetRegion*` + `Puzzle2dTargetRegionPatch` | create-/delete-/move-/resize-target-region, edit-target-region-label, change-target-region-hidden, change-target-region-locked |
| `meta: Puzzle2dMetaPatch` | `Puzzle2dMetaPatch` (`manifest_id`, `kind_compatibility: Puzzle2dKindCompatibilityDelta`, `kind_catalogs`) | change-manifest-id, connect-/disconnect-kind-compatibility, replace-kind-catalogs |
| `nodes` (many modifications, one diff) | `Puzzle2dNodePatch` x N (+ `x`/`y`/`scale`, `radius`/`width`/`height`) | drag-selection, rotate-selection, scale-selection (parametric, one row per target; inverse restores each target) |

Each leaf must be checked against its `S2/🧬️schema/🧬️mutations/<group>/<slug>/🔺️diff` and `↩️inverse` triad during
implementation: the table above is derived from the slugs and the delta types, and the exact row set of
delete-node and the three selection transforms is the part to verify first (they are the only multi-row kinds).

## 3. Mapping to `RetainedDiffFragment` leaves

Route chosen: framework machinery (`RetainedMutation` + `RetainedDiff`), exactly what `DrawingDiff`
(`✏️s/🔌️plugins/🖍️draw/.../🔺️diff/🧳️retained`) and `EnergyModelDiff` do, because all 36 kinds share one diff.
This is better than a raster-style bespoke 36-way cursor: the typed diff apply and the central inverse
admission are written once and every kind rides them.

`impl RetainedDiff<Puzzle2dSnapshot> for Puzzle2dDiff { type Apply = Puzzle2dDiffApply }` in a new
`S2/🧬️schema/🔺️diff/🧳️retained/` module. `Puzzle2dDiffApply` is a field router built from the shared
`semio_framework_replication_retained_*` primitives (`retained_routed`, `RetainedFieldPreparation`,
`RetainedRowPatchApply`, `RetainedPatchDiffApply`, `key::RetainedKeyLookup`):

| diff field | apply leaf | framework primitive |
|---|---|---|
| `nodes`, `edges`, `target_regions`, `meta.kind_compatibility`, node `handles` | keyed list delta: removal/insertion/relocation by id, modification by `RowPatch` | `RetainedDiffSequence` (🪢️sequence) + `RetainedKeyLookup` (id key: `Puzzle2dNodeKeys`, `Puzzle2dEdgeKeys`, `Puzzle2dTargetRegionKeys`, `Puzzle2dHandleKeys`, `Puzzle2dKindCompatibilityKeys`) |
| row patches `Puzzle2dNodePatch`, `Puzzle2dEdgePatch`, `Puzzle2dHandlePatch`, `Puzzle2dTargetRegionPatch`, `Puzzle2dKindCompatibilityPatch` | `impl RetainedDiffFragment<Puzzle2dNode> for Puzzle2dNodePatch` etc. | `RetainedPatchDiffApply` (scalars) plus `RetainedFieldPreparation<Option<PagedUtf8>>` for text fields (`text`, `icon_kind`, `node_kind`, `shape`, `edge_kind`, tips) |
| `meta.manifest_id`, `meta.kind_catalogs` | `RetainedSetField` | `🎛️set-field` |
| `schema`, `camera`, `artifact` | refused fragment: `UnsupportedOwner`, never produced by a mutation | none (documented invariant, pinned by a test) |

`Puzzle2dSnapshot` fields are plain `PagedList`s, so the in-place commit (the `install` helper of the s-diff lane)
is the commit step; the central `RetainedDiffOwner::commit` runs it under the `ApplyCapability`.
`Puzzle2dDiff` already derives `RetireOwned`, so no retirement derive is missing.
The s-diff residual (`Arc::make_mut` deep clone when the typed `Arc` is shared, S2/✏️editor/📸️snapshot/🦀️.rs:130) is
avoided here: the post is built by the retained apply from the base alias, never by cloning the shared `Arc`
(section 5).

## 4. `RetainedMutation` for `Puzzle2dMutation` (decision and inverse, funded)

`impl RetainedMutation<Puzzle2dSnapshot> for Puzzle2dMutation { type Preparation = Puzzle2dMutationPreparation }`, with
a leaf trait impl `RetainedMutationLeaf` per payload (`#[mutation_leaf]` derive emits the aggregate dispatch as in
`dsl::Mutations`; the `DrawingMutation` retained module is 279 + 192 + 207 + 162 lines for comparison).

- Decision (`decide_reply`): borrows base + mutation through `RetainedCloneRef`, validates (the existing `puzzle2d_targets_invariant`,
  id existence via `RetainedKeyLookup` index lookups not scans), and builds the typed `Puzzle2dDiff` (`take_decision`).
  Funded: every produced row is allocated under the grant, quote from the payload (`PagedUtf8` byte lengths) exactly as
  `RasterMutationCandidateAuthority::forward_demands` does.
- Inverse (`inverse_reply`) runs only after the central diff preflight admission (`RetainedDiffOwner::inverse_admission`),
  so the inverse is produced funded from the admitted diff and the base alias, never by `mutation.inverse(base)`:
  - scalar patches (10 node + 7 edge + 7 region + meta kinds): the inverse is the same leaf with the base value; quote =
    one payload copy.
  - add/remove/replace-node-handle, connect/disconnect-handles, create-/delete-*: inverse is the dual leaf
    (`create-node` <-> `delete-node`, `connect-handles` <-> `disconnect-handles`); delete-node quotes the cascade
    (`inverse_rows` of its `x-semio-inverse-rows` schema: the node plus one `connect-handles`/visible/locked row per
    severed edge, row count read from the base edge index).
  - selection transforms: one inverse row per target, reading each target's base pose through the key index; quoted as
    `targets.len()` bounded steps, so cancellation between rows is possible (cooperative, fuel per grant).
- Close ladder (`begin_close`, `close_demand`, `close_reply`, `terminal_is_empty`): required by the trait; implemented once
  in the preparation (children release in reverse birth order) and reused by every leaf.

## 5. The resident parent (`Puzzle2dArtifactStorePreparation`, modelled on `RasterStorePreparation`)

Replace the struct at S2/✏️editor/🧰️kit/🦀️.rs:222 (and drop the `phase` byte) with the raster layout
(R/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📬️store-preparation/🦀️.rs):

```
struct Puzzle2dArtifactStorePreparation {
    base: ManuallyDrop<Option<SnapshotRead<Puzzle2dPlaySnapshot>>>,       // exact base alias
    mutation: ManuallyDrop<Option<Puzzle2dMutation>>,
    post: ManuallyDrop<Option<Puzzle2dPlaySnapshot>>,
    inverse: ManuallyDrop<Option<Vec<Puzzle2dMutation>>>,
    authority: ManuallyDrop<Option<Arc<ArtifactStoreOneItemLiveAuthority>>>,
    assembly: OriginalPublicationAssembly<Puzzle2dPlaySnapshot, Puzzle2dMutation>,
    apply: ManuallyDrop<Option<Puzzle2dOneItemApply>>,                    // section 6
    mutation_retirement, snapshot_retirement: ManuallyDrop<Option<Arc<dyn ...RetirementFactory>>>,
    active: ManuallyDrop<Option<Box<dyn ErasedSnapshotRetirement>>>,
    factories: ManuallyDrop<[Option<FactoryAuthority>; 2]>,
    checkpoint, cancelled, closing, assembling, seal_base, last_work,
}
```

`OneItemOwners` (the owner bag the old preparation used) is deleted from this kit. `begin` copies the raster `begin`
(header quote `begin_copy_byte_demand`, `demand.admit(grant)`, request checks, item-count ceiling); `close_demands`,
`close_ladder`, `raster_owners_released` (named `owners_released`) and the `Drop` assertion are ported 1:1 with
the owner list above. `begin_demand`/`begin_copy_byte_demand` keep their present shape but size the new struct.
`advance` = `apply` fuel loop (`with_effect_reported`, halving budget, `advance_controlled`) until the post and the funded
inverse exist, then `advance_publication` (assembly then sealer), identical to raster.
The Puzzle2dHistoryPreparation (`ColdMutationApplyFactory`, artifact-editor:20) stays the replay path; it is not the
publication path and is not touched.

## 6. `Puzzle2dOneItemApply` (the apply cursor with exact quotes)

Wraps the framework owners instead of re-implementing them (this is the one place raster differs: raster's cursor is
bespoke because it has no shared diff, 2D has):

phases: `Clone` (funded snapshot clone authority, see gap 6) -> `Decide` (`RetainedMutationOwner::decision_*`) ->
`Preflight` (`RetainedDiffOwner::preflight_*` against base + post-in-progress) -> `Inverse` (`inverse_*` under
`inverse_admission`) -> `Commit` (`RetainedDiffOwner::commit` under `ApplyCapability`, in place on the clone) ->
`Done`. Each public turn is `advance_controlled(base, mutation, operation, generation, effect, should_yield)`; quotes
come from the owners' `*_demand`/`*_work_demand` pairs and the cursor's own `advance_demands`, `close_work_demand`,
`close_step`, `terminal_is_empty` (names as in `RasterOneItemApply`). Fuel unit = one bounded `PagedList` page
step; `Puzzle2dSnapshot` clone is the dominant cost and is bounded by page count, which is why a snapshot clone
authority is needed (analogue of `RasterSnapshotCloneAuthority`, R/🔨️modules/🏠️host/🧰️owned/🧬️snapshot-clone).
`Puzzle2dSnapshot` already derives `semio_framework_value::RetainedClone`, so the clone authority is generated rather than
hand-written (verify the derive yields a stepwise authority and not only a one-shot `retained_clone`).
The old cold functions are removed from this path: `inverse`, `apply_diff_cold` and `prepare_one_item` are no longer called from
the kit. `protocol::apply_diff_cold` and `ColdMutation` stay in the schema crate for tests and the history replay.

## 7. The edit digest through `ArtifactStoreOneItemSealer`

`prepare_one_item` allocates inside `CursorRevisionAccumulator::edit_digest`. The sealer (`begin_one_item_seal`,
`snapshot_clone_preparation::OriginalPublicationAssembly`, S: `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧬️snapshot-clone/📦️assembly`)
takes the post, the inverse rows, the authority and both retirement factories, and steps the digest natively with a
paid grant. 2D supplies:
- `operation_wire_source` (already present, `io::binary::mutations::prepared_operation_wire_source`) so the digest streams
  the mutation wire bytes without a `Box<Edit>` encode;
- `begin_batch_digest` (already `store::admit_artifact_batch_digest`);
- the typed snapshot/mutation retirement factories the request already carries (`mutation_retirement`, `snapshot_retirement`).
`advance_publication` is copied from raster (assembly turn, then sealer turn, `seal_base` checkpoint folding).
`prepare_one_item` and `Edit` boxing disappear from the kit.

## 8. Framework gaps (fund2d "mount map") and how each is closed or avoided

| gap | closure |
|---|---|
| Store `advance` error type is the narrow `OriginalReceivingPrimary`; receivers return `NativeReceivingFailure` | Avoided: the new route has no CreateNode `candidate-receiving`/`inverse-receiving` primitives; text rows are received through `RetainedFieldPreparation`, whose errors are `ValueError` mapped by the raster `primary(..)` helper. The unmounted CreateNode primitives (`🧰️kit/{create-node-source,candidate-receiving,inverse-receiving,create-output,typed-arc,failure-custody}`) are then either wired as the `create-node` leaf or deleted; they must not remain dead. |
| parent has no resident action selector | Closed by the phase machine of `Puzzle2dOneItemApply` (section 6); the parent only holds `apply`/`assembling` flags exactly like raster. No framework change. |
| `next_close_work` unimplemented | Avoided: raster does not implement it either; `close_step` reports `last_turn_work` through `RetirementPollExit::settle`. Port as is. |
| candidate completed-output retirement has no end-to-end native verdict | Avoided for the one-item route: the post and inverse are retired by `artifact_retirement_admit_owned` into `active` (raster close ladder), not by the CreateNode output receiver. |
| sealer opaque native-source and close-start Work contracts open | Closed by consuming the raster-proven `OriginalPublicationAssembly` unchanged (it already owns both for the raster kit). If a 2D-specific quote disagrees, fix inside the assembly generically; none is expected. |
| `RetainedDiff`/`RetainedMutation` missing for 2D (fund2d point 1) | This design: sections 3 and 4. It is the bulk of the work (about 1400 lines by the drawing plugin's size). |
| Shared `Arc` deep clone in `S2/✏️editor/📸️snapshot/🦀️.rs:130` (s-diff residual) | Avoided: the cursor clones in bounded pages under grant and commits in place; the `Arc::make_mut` path stays only for the cold replay factory. |

## 9. Test plan (test-first, per mutation kind)

1. Law `original_node_emission_publishes_and_undoes_with_exact_receipts` (red now), unchanged and not loosened, no runtime heap observer.
2. Per fragment family, a language-agnostic JSON case file under `S2/🧬️schema/🔺️diff/🧳️retained/🧪️tests` listing
   (base, mutation, expected post, expected inverse rows) generated from the cold path **once** and frozen, plus a
   cross-check against the third-party `serde_json`/proptest style used by the other retained plugins (drawing
   `🧪️tests`). One case per kind (36), plus: delete-node with cascade, selection transform with 0, 1 and N targets,
   missing id refusal, cancel at each phase (owners released: `terminal_is_empty`), exact receipt equality per turn.
3. Cost bound: no `String` allocation in the decision for scalar kinds; id lookup is an index lookup (assert via counting
   lookup struct, not a heap observer).
4. Then, in order: the law; 2D unit lib 120/120; 2D `full2` batch; 2D/5D `apply-sharing` tests; 3D `editor-gestures`
   (mutation-latency law stays at 8 turns; 3D is untouched by this change, confirm only).

## 10. Order of implementation (tree compiles after each step; mount last)

1. `RetainedDiff` for `Puzzle2dDiff` with the meta + target-region fragments (smallest), tests by kind.
2. Node scalar patches, then handles delta, then edges, then node insertion/removal (cascade).
3. `RetainedMutation` leaves family by family: decision, inverse, close.
4. `Puzzle2dOneItemApply` over the owners, with its own unit tests (cancel, fuel halving, quotes).
5. New parent + `advance_publication`; switch `Puzzle2dArtifactStorePreparationFactory::begin` to it and delete the old struct,
   `inverse`, `apply_diff_cold` and `prepare_one_item` calls in the same step (no dual route). Steps 1-4 are not
   mounted until step 5, so they must each be exercised by their unit tests to avoid dead code.
6. Port `Puzzle2dConfigStorePreparation`, remove or wire the CreateNode kit primitives.
