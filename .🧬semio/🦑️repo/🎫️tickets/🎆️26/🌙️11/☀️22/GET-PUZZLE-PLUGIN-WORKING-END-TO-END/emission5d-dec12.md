# 5D retained diff emission (Dec 12)

## State
`impl RetainedDiff<Puzzle5dSnapshot> for Puzzle5dDiff` with the field router `Puzzle5dDiffApply` and `SnapshotProjection` for `Puzzle5dSnapshot` are written and mounted. Results of the first compile and test run are appended at the end of this file (section Results).

## Design
- Root scalars (domain, label, kind_catalogs, kind_catalogs_extra): `Puzzle5dDiff` itself is a `RetainedRowPatch<Puzzle5dSnapshot>` (`retained_empty_option_patch!` over all 11 fields, `retained_row_patch!(retained_root_fields ...)` over the four scalars) applied by `RetainedPatchDiffApply<Puzzle5dSnapshot,Puzzle5dDiff>`.
- Router fields in fixed order: root scalars, meta, kind_compatibility, parts, fasteners, target_volumes. Preflight in that order, commit in that order, close in reverse. Projection keys 11..15.
- `artifact` and `schema` are refused as `UnsupportedOwner`: no 5D mutation writes them. `camera` has no 5D counterpart.
- Nested patches are funded now (the earlier refusing wrappers `Puzzle5dGripApply`, `Puzzle5dPartApply`, `Puzzle5dGripsApply`, `Puzzle5dPartsApply` and `scan_turn!` are deleted). Part patch nests part_2d, part_3d and grips; grip patch nests grip_2d and grip_3d.
- New generic pieces in `🧳️retained/🪺️nested/🦀️.rs`, liftable into the framework: `RetainedNestedRow`, `RowNest` (single nested row patch as a `RetainedPatchNest`), `NestPair` (two nests of one host in sequence). Concrete: `PartPart2d`, `PartPart3d`, `GripGrip2d`, `GripGrip3d`, `PartGrips`, `PartNest`, `GripNest`.

## Derives added
RetainedClone on Puzzle5dDiff (plus `retire_owned(cold_ceiling = 4096)`), Puzzle5dArtifact, Puzzle5dSnapshot, Puzzle5dAttribute, Puzzle5dAuthor, Puzzle5dRepresentation, Puzzle5dGripTemplate and the kind-catalog extras; SnapshotProjection on Puzzle5dSnapshot (`by_value_projection`) and Puzzle5dMeta.

## Laws
Fixture `🧪️tests/🧬️retained/🧫️fixtures/🧭️router.json` (21 cases: empty diff, every field alone, nested part/grip patches, combined, delete with cascade, refused removes of absent rows, combined diff with one refusal writes nothing). Driven through `router_law`: cold apply equals JSON oracle equals funded post, one-short grants change nothing, cancel before every preflight turn closes to empty; heap equals receipt per step is asserted inside `drive_reply`. The old nested-refusal tests became equality-with-cold tests and the `admitted:false` ride-along fixtures now expect the applied result.

## Unverified / limits
- SnapshotProjection has only a trait-membership law, no cursor-driven projection law (framework harness is specialised).
- Lock refresh added `semio-framework-artifact-reference` to the test crate (dev-dep for building an `ArtifactChild`).

# Funded mutation leaves for 5D (step 2, Dec 12 evening)

## 1. Inventory: 41 edit types in `S5/🧬️schema/🧬️mutations`

Source of truth: variant list of `Puzzle5dMutation` (🧬️mutations/🦀️.rs) plus the `🔺️diff` and `↩️inverse` files of each leaf. S2 is the 2D subset root, S5 the 5D one. The 2D retained file (485 lines) funds exactly one shape: seven `Puzzle2dNode` leaves, each a scalar patch on one row of one table plus at most one optional text field, an id text, and an inverse made of one mutation. That is shape A below; every other shape is new in 5D.

Counts: 41 edit types = 4 document + 9 flat row + 11 nested row + 8 list row + 3 nested list + 4 selection + 2 splice.

| Shape | Edit types | Diff built | Inverse | 2D covers |
|---|---|---|---|---|
| D document scalar (4) | ChangeDomain, RenamePuzzle5d, ChangeDescription, ReplaceKindCatalogs | `Puzzle5dDiff{domain}`, `{label: Some(opt)}`, `{meta: MetaPatch{description}}`, `{kind_catalogs, kind_catalogs_extra}` after `split_and_seed_kind_catalogs`; no-op warning when equal | one mutation carrying the base value | new (no row, no id) |
| A flat row patch (9) | ChangePartKind, ChangePartAnchor; MoveTargetVolume, RotateTargetVolume, ScaleTargetVolume, ChangeTargetVolumeHidden, ChangeTargetVolumeLocked; ChangeFastenerKind, ReplaceFastenerGeometry | `{parts\|target_volumes\|fasteners: modification(id, RowPatch)}`; missing id is error `mutation.target-missing`; equal values are a no-op warning with empty diff | the same leaf with the base value | same as 2D nodes, three tables instead of one |
| N nested row patch (11) | part 2d: MovePart2d, ReplacePart2dGeometry, EditPart2dText, ChangePart2dIcon, ChangePart2dHidden, ChangePart2dLocked; part 3d: MovePart3d, RotatePart3d, ScalePart3d, ChangePart3dMesh, EditPart3dLabel | `parts: modification(id, PartPatch{part_2d\|part_3d: Some(nested patch)})` | same leaf with base values | new (needs nested patch skeleton) |
| L list row insert and remove (8) | CreatePart, CreateTargetVolume, DeleteTargetVolume, ConnectGrips, DisconnectGrips, ConnectKindCompatibility, DisconnectKindCompatibility; DeletePart (cascade, see C) | `insertion(index.min(len), row)` with duplicate id refusal (fatal `mutation.duplicate-id` for parts and volumes, no-op for connect), `removal_by_id(id, at)` | the opposite leaf (create/delete, connect/disconnect) carrying the whole base row and index | new (whole-row clone, key struct for kind compatibility) |
| G nested list (3) | AddPartGrip, ReplacePartGrip, RemovePartGrip (cascade) | `parts: modification(part, PartPatch{grips: insertion\|removal_by_id\|modification})`; replace builds a field-by-field `GripPatch` with nested grip_2d and grip_3d | add/remove are each other; replace carries the base grip | new |
| C cascade (2, inside L and G) | DeletePart, RemovePartGrip | part (or grip) removal plus `fasteners: removals_by_id(all fasteners touching the removed grip ids "part:grip")` | create-part or add-grip first, then one connect-grips per severed fastener, reversed | new, dynamic row count |
| S selection (4) | DragSelection2d, DragSelection3d, RotateSelection3d, ScaleSelection3d | `parts: modified[..]` and `target_volumes: modified[..]` over the classified targets (locked, missing, unreached skipped with `mutation.partial` warnings) | one move/rotate/scale leaf per touched member, reversed | new, dynamic row count and warnings |
| W splice (2) | SpliceSceneRows | `removals_by_id(range)` plus `inserted[range.start+k]` on one of the three tables | one SpliceSceneRows carrying the removed rows | new |
|  | SpliceSceneRowBatch | `Puzzle5dDiff::replace_snapshot(snapshot)` = `artifact: Some(Box<Puzzle5dArtifact>)` | one batch of reversed inverses | new, and it writes `artifact` |

IMPORTANT CORRECTION to my earlier router note: `SpliceSceneRowBatch` is a 5D mutation that writes `Puzzle5dDiff.artifact`. The router (`🧭️router`) refuses `artifact` as `UnsupportedOwner` because I had found no writer. Either the batch leaf stays unfunded (this file refuses it as `UnsupportedOwner`) or its diff is rebuilt sparse: a funded diff of the final snapshot against the base per table (new generic "table splice diff"), after which the router needs no `artifact` field. I recommend the sparse rebuild; the batch cap is 32 splices of at most 64 rows (`SCENE_SPLICE_BATCH`, `SCENE_ROW_CHUNK`), so it is bounded.

## 2. What the new file funds (step 2)
Decided scope for this round: shapes D (3 of 4: domain, label, description), A (9) and N (11) = 23 of 41 edit types, using the 2D engine generalised from "one table" to a `Table` enum (Document, Parts, TargetVolumes, Fasteners). The remaining 18 are refused with `UnsupportedOwner` (as 2D does for every non-node variant) and the law asserts exactly that refusal, so nothing silently falls through to the cold path. Order of next shapes by reuse: L (whole-row clone slot), G, kind catalogs, then cascade and selection (need a funded growing row list), then splice and batch.

## Funded mutation leaves: what is written (unmounted)

Files (all new, nothing existing changed). S5m = `S5/🧬️schema/🧬️mutations/🧳️retained`.

- `S5m/🦀️.rs` (534 lines): the engine, copied from the fixed 2D form (the 20:12 version with `inner=body.saturating_sub(1)` and `child_max=max.saturating_sub(1)`; every quote is `inner`-based, so a body of 4096 cannot ask for a zero-sized step). `Table{Doc,Parts,Volumes,Fasteners}` replaces 2D's single node table; the node-specific `same/patch/id/inverse` fields of 2D's `Spec` became `probe` (Same or the scalar patch), `inverse` (skeleton), `id: KeySpec` (row id or, for document leaves, the String value) and `text: TextSpec`. The close ladder (CDIAG..CADMIT) is unchanged.
- `S5m/🧱️leaves/🦀️.rs` (208 lines): 23 leaf specs through three small macros (`row_leaf!`, `doc_leaf!`, plus the hand written `rename_puzzle5d`) and the `spec(&Puzzle5dMutation)` dispatch. The 18 other variants return `None`, so the engine quotes `UnsupportedOwner`.
- `S5m/🧪️tests/🦀️.rs` (244 lines) and `S5m/🧪️tests/🔣️.json` (50 funded cases, 18 unfunded variants). Laws, all copied from 2D: every frozen case equals the cold diff and the cold inverse and the frozen post/inverse, with one-short grants on every turn; halving the work budget changes nothing; cancel after every decision and inverse turn closes to empty; bodies 1, 2, 64 and 4096 finish; every unfunded variant refuses with `UnsupportedOwner`. Cases per leaf: change, no-op (warning, inverse still emitted, as cold), missing row (refused) for one leaf per table, long text (5000 bytes) for the text leaves, clear-to-None for the optional leaves.

Counts: 41 edit types; 23 funded (3 document, 9 flat row, 11 nested row); 18 not funded (8 list/cascade, 3 nested list, 4 selection, 2 splice, plus replaceKindCatalogs and the two compat leaves counted in the list shapes). Shapes new against 2D: document scalar (no table), nested row patch (`part2d`/`part3d` inside a part row), three tables instead of one. Shapes already covered by 2D: flat row with scalar plus at most one optional text.

### Exact mount lines (to apply after im12-5d-2)

In the mirror of the crate `semio-s-artifact-puzzle-5d-mut-any-5` (`S5/🧬️schema/🧬️mutations/🌱create-part/🧪️tests/🌱️appends-part-c/📦️packages/🦀️rust/🪞️mirror/🦀️.rs`), inside `pub mod mutations {`, after `pub use component::*;`:

```
#[path = "../../../../../../🧳️retained/🦀️.rs"]
mod retained;
pub use retained::Puzzle5dMutationPreparation;
```

The `impl RetainedMutation<Puzzle5dSnapshot> for Puzzle5dMutation` is inside the retained file. The crate root already has `pub use ...::Puzzle5dSnapshot;`, which the engine reaches as `crate::Puzzle5dSnapshot`.

In that crate's `Cargo.toml` (test package manifest), add to `[dev-dependencies]`:

```
semio-framework-value-clone-source-testing = { path = "<same relative path as the 2D manifest>/🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🔗️source/🧪️testing/📦️packages/🦀️rust" }
```

and the test target:

```
[[test]]
name = "retained-mutation"
required-features = ["testkit"]
path = "../../../../../../🧳️retained/🧪️tests/🦀️.rs"
```

(the path is relative to the manifest folder `.../🌱️appends-part-c/📦️packages/🦀️rust`; `S5m` is six levels up from `🧬️mutations`, check with `ls` before applying). The `testkit` feature already chains to the diff, record and mut-any crates. `semio-framework-diagnostic`, `semio-framework-value`, `serde_json` and `semio-os-kernel` are already dependencies of that crate. The lock needs one added dependency line for the clone-source-testing crate in the package entry (use the offline refresh procedure).

Run: `NAT_JOBS=4 "$T/nat-native-tests.sh" "$T/🗑️generated/<log>.log" 4000 --manifest-path <that Cargo.toml> -p semio-s-artifact-puzzle-5d-mut-any-5 --test retained-mutation` with `--locked`.

### Repeated code that could live once in the framework (not moved)

1. `field_close`, `poll_close`, `owner_close`, `child`, `nested`, `paid`, `stalled`, `progress`, `fixed` are byte identical between the 2D and 5D engines: one `retained_mutation_close` helper module next to `RetainedMutationPreparation`.
2. The keyed-text phase pair (advance, take, put into a row) appears four times per engine (diff id, diff text, inverse id, inverse text): a `KeyedTextStep` table driven by `(phase, slot, put)` would remove about 120 lines per engine.
3. The decision skeleton (row lookup one row per turn, same-check, funded `try_reserve_exact(1)`, diagnostic turns 10 to 12) is the same for every single-row mutation family: a `SingleRowMutation` trait over `Table` would let 2D, 3D and 5D share it; the leaves would only provide `probe`, `inverse` and the two text slots.
4. `RowNest`/`NestPair`/`PartNest`/`GripNest` in the 5D diff router repeat the nested-row logic of 2D handles and 3D objects.
5. The row-patch macro and the router macros (`router_field!`, `router_children!`) exist per standard; they belong in the replication module.

### Unproven

Nothing of the leaves compiled or ran: im12-5d-2 and r5d12-2 are the first builds. Likely first compile findings: import paths copied from 2D, `RowPatch::is_empty` import, closure inference inside the three macros, `Puzzle5dParts::from(Vec)` in the test base, and whether the cold `inverse` for a no-op returns the same single row (read from the inverse files: yes). The cold diff of an unchanged document leaf is assumed to be `Puzzle5dDiff::default()`. `SpliceSceneRowBatch` writes `artifact`, so it cannot be funded through the sparse router until its diff is rebuilt per table.

## Results r5d12-1 (compiled first try: 19 passed, 5 failed)

- Quote error "typed list close is already terminal" (parts list commit_demand), "original central close refused" (part and grip patch, cancel path) and "central close stalled" (full diff): proven by backtrace of the built binary that the two close failures come from `close_owner` after a cancelled run (test line 82/87 via `cancels_cleanly`), not from the commit path. Inferred cause (same as 3D): `RowNest::begin_close` left a freshly created, already terminal child in place (`settle` ran only inside `close_reply`), so the host list editor saw a non-terminal nest and asked it for a close quote. Fix in my own file `🪺️nested/🦀️.rs`: `begin_close` now calls `settle()`. The framework list-editor file was not touched.
- `the_full_diff_refuses_the_schema_and_artifact_owners...`: test route corrected as in 2D (expect UnsupportedOwner from the quote, post untouched, close to terminal-empty).
- Rerun queued as r5d12-2 after the 3D nest laws passed (r3d12-nest9: 2 passed, 0 failed).

# 5D typed-root adapter, store mount and resolved [A] items (em12a, Dec 12, unmounted text; the other sections of this file belong to the leaf and router agent and are untouched)
P5 = `S5/🧬️schema/🎞️play-snapshot/🦀️.rs` (`Puzzle5dPlaySnapshot`), E5 = `S5/✏️editor/✍️artifact-editor/🦀️.rs`, K5 = `S5/✏️editor/🧰️kit/💾️store-preparation/🦀️.rs` (own crate `semio_s_artifact_puzzle_5d_store_preparation`, re-exported by `S5/✏️editor/🧰️kit/🦀️.rs:17-18`). Nothing here is compiled; no existing file was edited.

## 1. Retirement seed: 5D drops nothing unreceipted
`Puzzle5dPlaySnapshot` has three fields, `typed: Arc<Puzzle5dSnapshot>`, `value: OnceLock<Arc<DslValue>>`, `projection: OnceLock<Arc<DslValue>>` (P5:20-24). The seed (P5:223-228) moves all three into `ArcLease` fields (`typed`, `value.into_inner().map(..)`, `projection.into_inner().map(..)`), and the cursor type lists all three. Nothing is dropped bare, so unlike 2D's `derived` (352 bytes) there is no fix to make and no derived-forms struct to add. Both caches are `DslValue` documents, which already have retirement owners.

## 2. Edits to P5 (existing file)
a) The two retained caches clone as shared Arcs (P5:58-70), so `typed_mut` must refuse while either is filled. Insert before `//#endregion 🔖️PlaySnapshot` (P5:220), after the last `SemanticMutation` impl:
```rust
/// 🔗️ The play root shares one typed authority and caches two host views, so it clones deep through the shared-root cursor and projects through the owned-field projection.
impl semio_framework_value::retained_clone::SharedTypedRoot for Puzzle5dPlaySnapshot {
    type Typed = Puzzle5dSnapshot;
    fn typed(&self) -> &Puzzle5dSnapshot { Puzzle5dPlaySnapshot::typed(self) }
    fn typed_mut(&mut self) -> Option<&mut Puzzle5dSnapshot> {
        if self.value.get().is_some() || self.projection.get().is_some() { return None; }
        std::sync::Arc::get_mut(&mut self.typed)
    }
    fn from_shared_typed(typed: std::sync::Arc<Puzzle5dSnapshot>) -> Self { Self { typed, value: std::sync::OnceLock::new(), projection: std::sync::OnceLock::new() } }
    fn forget_derived(&mut self) { self.value = std::sync::OnceLock::new(); self.projection = std::sync::OnceLock::new(); }
}
semio_framework_value::shared_typed_root_projection!(Puzzle5dPlaySnapshot);
protocol::typed_root_retained!(Puzzle5dPlaySnapshot; diff Puzzle5dDiff; mutation Puzzle5dMutation);
```
b) Delete the cold impls on the play root in the same file with the cold route: `impl ColdMutationDiff<Puzzle5dPlaySnapshot> for Puzzle5dDiff` (P5:117-128, it does `Arc::make_mut(&mut projection.typed)` and resets both caches, which is exactly what `forget_derived` now owns), `impl ColdDiffAlgebra<Puzzle5dPlaySnapshot> for Puzzle5dDiff` (P5:137-141, inverse via `base.typed()`), `impl protocol::ColdMutation<Puzzle5dPlaySnapshot> for Puzzle5dMutation` (P5:187-204, not read in full, re-check at mount), and the `use protocol::ColdDiffAlgebra` / `ColdMutationDiff` lines at P5:6 and 9 once nothing else in the file names them. Do it in the same change as the mount, not before: the History lane still runs `Puzzle5dHistoryPreparation` (a `ColdMutationApplyFactory`, E5:9) over these impls.
c) At the end of P5 add `#[cfg(test)] #[path = "🧪️shared-root.rs"] mod shared_root_tests;`.
d) Dev-dependencies of the crate that compiles P5 (`S5/🧬️schema/📦️packages/🦀️rust/Cargo.toml`, `[dev-dependencies]` at line 81; 12 `../` there, the existing `semio-framework-io-base64` line uses the same prefix), add `semio-framework-value-clone-source-testing` and `semio-framework-value-testing-allocator` with the paths from the 3D section of `emission3d-dec12.md`, prefix adjusted to this depth. `serde_json` must be available to that crate's tests, and `Puzzle5dPart` / `Puzzle5dFastener` derive `Deserialize` only under `cfg_attr(any(test, feature = "testkit"), ..)` (`document-records`, line 381), so the dev-dependency on `semio-s-artifact-puzzle-5d-document-records` needs `features = ["testkit"]`. Cargo.lock goes stale.

## 3. Tests (new files, included by nothing until edit c) lands)
`P5-dir/🧪️shared-root.rs` and `P5-dir/shared-root.json`: the same framework `RootLaw` suite as 2D and 3D, with the two caches (`caches_filled` needs both `value` and `projection`), a typed-access test that walks shared+filled, shared+empty, unique+only-`value`, unique+only-`projection`, unique+empty, and the edit-on-a-filled-base test (the post from `from_shared_typed` is empty, its value equals the edited document's value, the base keeps both filled cells). NOT verified: not compiled or run; the `Puzzle5dPart`/`Puzzle5dFastener` JSON shapes are `{"id","label"}` and `{"id","source","target"}` as the router tests build them (`🧬️schema/🔺️diff/🧪️tests/🧬️retained/🦀️.rs:172,259`); `PagedList` is built through `Vec::into()` (the router tests use `Puzzle5dParts::from(vec)`); `cuts`/`deepCuts` copied from 2D need calibrating on the first run (lower to the real turn count, never weaken the law).

## 4. Store mount lines (text only; blocked until the 5D leaves cover every `Puzzle5dMutation` variant, the router agent owns that)
K5 new content (replaces the whole file; the file stays because `🧰️kit/🦀️.rs:17-18` re-exports it):
```rust
//! 💾️ Store preparation of the puzzle 5d editor kit: the one-item publication factories of the document and the config. See [`super`].

use crate::standards::v1::subsets::any::schema::play_snapshot::Puzzle5dPlaySnapshot;
use crate::standards::v1::subsets::any::schema::mutations::Puzzle5dMutation;
use crate::{editor::puzzle5d::config::Puzzle5dConfig, editor::puzzle5d::config::Puzzle5dConfigMutation};
use std::sync::Arc;
use store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory;

//#region 📬️StorePreparation
/// 🎚️ Config lane: the bounded cold route. The old preparation had no envelope of its own and only the generic one-item footprint (1 MiB, `ARTIFACT_STORE_ONE_ITEM_MAXIMUM_BYTES`), so `maximum_bytes` is that constant; the byte measures are canonical JSON lengths like 2D and 3D, and `heap_quote` is `ColdHeapQuote::reference`.
pub fn puzzle5d_config_store_preparation_factory() -> Arc<dyn ArtifactStoreOneItemPreparationFactory<Puzzle5dConfig, Puzzle5dConfigMutation>> {
    store::bounded_cold_mutation_apply_preparation_factory::<Puzzle5dConfig, Puzzle5dConfigMutation>(store::ColdPreparationBounds {
        maximum_bytes: store::os_store::one_item::ARTIFACT_STORE_ONE_ITEM_MAXIMUM_BYTES,
        mutation_bytes: |mutation| semio_framework_pack_json::to_json_string(mutation).len(),
        snapshot_bytes: |snapshot| semio_framework_pack_json::to_json_string(snapshot).len(),
        heap_quote: |snapshot, mutation| store::ColdHeapQuote::reference(semio_framework_pack_json::to_json_string(snapshot).len(), semio_framework_pack_json::to_json_string(mutation).len()),
    })
}

/// 🧩️ Artifact lane: the generic funded route over the retained `Puzzle5dDiff` and `Puzzle5dMutation` leaves.
pub fn puzzle5d_artifact_store_preparation_factory() -> Arc<dyn ArtifactStoreOneItemPreparationFactory<Puzzle5dPlaySnapshot, Puzzle5dMutation>> {
    store::mutation_apply_preparation_factory::<Puzzle5dPlaySnapshot, Puzzle5dMutation>()
}

/// 🔌️ Standalone path: the old factory answered `operation_wire_source` itself, the owners path gets it from `owners.operation_wire.source`.
pub fn puzzle5d_standalone_artifact_store_preparation_factory() -> Arc<dyn ArtifactStoreOneItemPreparationFactory<Puzzle5dPlaySnapshot, Puzzle5dMutation>> {
    store::operation_wire_preparation_factory(puzzle5d_artifact_store_preparation_factory(), semio_s_artifact_puzzle_5d_mut_any_5::standards::v1::subsets::any::io::binary::mutations::prepared_operation_wire_source, |_| None)
}
//#endregion 📬️StorePreparation
```
The `use crate::editor::puzzle5d::modes::edit;` import of the old file is dropped: it has no use in the old file (grep `edit::` finds none); if the compiler objects, restore it.
E5 edits: line 9 `Puzzle5dHistoryPreparation` stays until the cold removal; line 13 `factory_arc_birth_bytes::<Puzzle5dStorePreparationFactory>()` -> `factory_arc_birth_bytes::<store::PagedOneItemPreparationFactory<Puzzle5dPlaySnapshot, Puzzle5dMutation, store::MutationApplyEdit<Puzzle5dPlaySnapshot, Puzzle5dMutation>>>()`; line 94 -> `Some(puzzle5d_standalone_artifact_store_preparation_factory())`; line 108 `(Arc::new(Puzzle5dStorePreparationFactory), ..)` -> `(puzzle5d_artifact_store_preparation_factory(), Arc::new(Puzzle5dHistoryPreparation::default()))`; line 119 -> `Some(puzzle5d_config_store_preparation_factory())`; line 110 `owners.operation_wire.source = ..prepared_operation_wire_source;` stays.
Delete in K5: `Puzzle5dStorePreparationFactory` and `Puzzle5dStorePreparation` (incl. the cold `inverse`/`apply_diff_cold`/`prepare_one_item` turns), `Puzzle5dConfigStorePreparationFactory` and `Puzzle5dConfigStorePreparation`, all four `OneItemOwners` uses (K5:15,66,183,226). `rg Puzzle5dStorePreparationFactory|Puzzle5dConfigStorePreparationFactory` finds only K5 and E5 (lines 13, 94, 108, 119) outside tests; the viewer (`S5/👁️viewer/🦀️.rs:108-109`) sets only the owners wire source and needs no change.

## 5. [A] items resolved by reading
1. `operation_wire_source` override: K5:23-25 returns `semio_s_artifact_puzzle_5d_mut_any_5::standards::v1::subsets::any::io::binary::mutations::prepared_operation_wire_source(operation)` (defined `S5/🚪️io/💾️binary/🧬️mutations/🦀️.rs:161`), the same function E5:110 and `S5/👁️viewer/🦀️.rs:108` already store into `owners.operation_wire.source`. Redundant on the owners path, needed on the standalone path (E5:94), hence the `operation_wire_preparation_factory` decorator above. No schema override exists in K5.
2. `Puzzle5dMutation: ArtifactCanonicalJsonTree`: yes, `S5/🧬️schema/🧬️mutations/🦀️.rs:25` derives `semio_framework_value::CanonicalJsonTree` (with `RetireOwned`). `Puzzle5dConfigMutation` derives `RetireOwned` and `CanonicalJsonTree` with `owner = semio_framework_pack_json` (`S5/✏️editor/🎚️config/🦀️.rs:538-539`), implements `Mutation` (549) and `ColdMutation` (581), and `Puzzle5dConfig` is `Clone + RetireOwned` (264-266), the bounds of `bounded_cold_mutation_apply_preparation_factory`.
3. Adapter bounds for `mutation_apply_preparation_factory::<Puzzle5dPlaySnapshot, Puzzle5dMutation>()`: `SnapshotProjection<Output = Self>` from `shared_typed_root_projection!`; `RetainedMutation` from `typed_root_retained!` once every variant has a `RetainedMutationLeaf` (leaf agent); `Puzzle5dSnapshot: RetainedClone` (derive at `S5/🧬️schema/📸️snapshot/🦀️.rs:26`); `Puzzle5dDiff: RetainedDiff<Puzzle5dSnapshot>` is the mounted router (this file, State). Open at mount: compile of the three items together; the bounded-cold bound check for the config at 1 MiB has not been run (2D's was read bound by bound in `emission2d-dec12.md`, the 5D bounds are the same kind but a larger maximum).

## Step 3 (Dec 12 evening): completeness law, cold no-op diff, SpliceSceneRowBatch redesign

### Completeness law (replaces the "unfunded refuses" law)
`🧪️tests/🦀️.rs` no longer asserts the gap. `every_edit_type_of_the_catalogue_is_funded_and_closes_empty` names all 41 edit types through the fixtures (50 funded cases cover 23 types, the `catalogue` array holds one sample for each of the other 18; the law asserts exactly 41 distinct tags), then quotes every sample and fails listing every type whose quote is refused. It fails today by design: 18 types are not funded. Each type that gets funded needs a frozen case moved from `catalogue` into `cases`.

### Cold no-op diff (checked by reading)
`change_domain/🔺️diff`: an unchanged value returns `MutationOutcome::empty().warning("mutation.no-op", ..)`; `MutationOutcome::empty()` is `diff: D::default()`. So the cold diff of an unchanged document leaf is `Puzzle5dDiff::default()` plus one warning, which is exactly what the funded engine returns (phase 2 Same, diagnostic route). Verified for change_domain; the other document leaves use the same pattern (rename and description were read in the earlier pass).

### SpliceSceneRowBatch
Users (scoped grep over S5): the editor example-and-brush-mesh kit pushes batches of at most 32 edits when importing an example or brush mesh (`✏️editor/🧰️kit/📚️example-and-brush-mesh/🦀️.rs:168`); `🧪️tests/🧪️every-example/🦀️.rs` (forward, inverse, too-many, bounded-chunk tests); the binary io mutation source (`🚪️io/💾️binary/🧬️mutations/🦀️.rs:209`); the enum, conflict path `Document` and re-exports in `🧬️mutations/🦀️.rs`; the create-part test mirror. The oracle json has no batch case. The inverse of an import is another batch (undo), so undo goes through the same cold diff. Only the cold diff `Puzzle5dDiff::replace_snapshot(snapshot)` (field `artifact`, built through `Puzzle5dArtifact::from_snapshot`) is the problem; the diff is the sent event body, so the shape matters for replication: a whole-artifact diff ships and replaces every row for a 64-row chunk edit.

Decision: build the diff per table from the edits, never the artifact field. Each `SpliceSceneRows` edit becomes row-list delta entries on its table (`parts`: removal ranges of the replaced ids plus insertions at `start + k`; `fasteners` and `kindCompatibility` the same; grips travel inside the part rows). The edits of one batch are folded in order with the diff algebra `absorb`, which already merges successive per-table deltas, so one batch gives one sparse `Puzzle5dDiff` bounded by 32 times 64 rows and the sparse router (6 fields, order parts, fasteners, volumes) applies it. The funded leaf then is a growing row-list build: one funded `try_reserve_exact` per list, one row clone per turn through a whole-row clone slot (the shape of the nested 2D create-node leaf), cancellable at every turn.

Change to the cold mutation (not done now, im12-5d-2 and r5d12-2 build on it): in `🔀️splice-scene-row-batch/🦀️.rs`, `diff` returns `SpliceSceneRows::table_diff` folded over the edits instead of `replace_snapshot(self.apply(..))`; `SpliceSceneRows` gets its own cold `diff` with the same delta (it currently returns what? it has no per-edit diff in the router, which is why the batch applies on a cloned snapshot). The validation (`checked_rows`: bounded extent, duplicate keys, grip removal with live fasteners) stays unchanged and runs per edit against the running snapshot. `Puzzle5dDiff::replace_snapshot` then has no producer left and is removed together with the router's `artifact` refusal staying valid. Affected callers: none by signature (same payload and inverse); tests to update: every-example forward/inverse/chunk tests must compare the post snapshot (unchanged) and may no longer assert an `artifact` diff; add a law that the batch diff has `artifact: None` and equals the fold of the per-edit diffs.

### Funding status
23 of 41 funded; 18 remain: ReplaceKindCatalogs (document, needs an ArtifactChild clone slot), 8 list-row types (CreatePart, CreateTargetVolume, DeleteTargetVolume, ConnectGrips, DisconnectGrips, ConnectKindCompatibility, DisconnectKindCompatibility, DeletePart cascade), 3 nested list types (AddPartGrip, ReplacePartGrip, RemovePartGrip cascade), 4 selection, 2 splice. Shared new machinery they all need and that is not written: a whole-row clone slot (insertion rows), a growing row-list phase for cascades and selections (rows per turn, one funded reservation per growth), and the table-diff builder above.

## Step 4 (Dec 12 evening): insertions and single-row removals written (30 of 41), still unmounted

Correction of the premise: neither the 2D nor the 3D retained mutation file funds create, delete or nested handles (2D has only the 7 node leaves; the 3D file is the same 7-leaf shape plus a rows folder), so there was no solution to port. The shapes below are new in the 5D engine.

Engine (`S5m/🦀️.rs`, was 534 lines): `InsSpec` extends `Spec` with `found` (one key scan per turn), `dup` (Fatal or Noop), `start` (funded `try_reserve_exact(1)` skeleton of the insertion or removal row), `remove`, a slot `chain` for the decision and an `inv_chain` for the inverse, and the optional slots `a`, `b` (texts into the new row or removal key), `part`, `volume` (whole-row clone into the insertion), and for the inverse `inv_a`, `inv_b` (texts from the command or from the original row), `inv_part`, `inv_volume` (whole original row cloned into the inverse command). New preparation slots: `da`, `db`, `ib`, `rpart`, `rvol`, with decision phases 20 to 27, inverse phases 5 to 12, and close routes 19 to 23. `Table::Compat` added. The 2D shape of one phase pair per slot is kept; the pairs are written once through two local macros (`advance!`, `take!`).

Funded leaves added in `S5m/🧱️leaves/🦀️.rs`: CreatePart, CreateTargetVolume (whole-row slot; duplicate id is a fatal refusal as in cold), ConnectGrips, ConnectKindCompatibility (texts through slots; existing key is the no-op with an empty diff as in cold), DeleteTargetVolume, DisconnectGrips, DisconnectKindCompatibility (removal row; the inverse rebuilds the create or connect from the original row through base-read slots; missing row refuses as target-missing). The fixture now has 67 funded cases and 11 catalogue samples (30 + 11 = 41 types named; the completeness law still fails for the 11 unfunded types).

Checked against definitions by reading: list-delta insertion `{index,row}`, removal `{id,index}`, delta fields `inserted`/`removed`/`modified`, insertion and removal type names from the `list_delta!` calls, cold diff and inverse of all seven leaves. Not checked by compiling.

Remaining 11: DeletePart and RemovePartGrip (cascade: severed fasteners collected one per turn into a growing `removed` list and a growing inverse vector that is reversed), AddPartGrip, ReplacePartGrip (nested modification in a part patch; needs a grip row slot and three optional text slots), the four selections (one modification per target id), the two splices (table-diff builder, depends on the approved change to the cold mutation), ReplaceKindCatalogs (`split_and_seed_kind_catalogs` creates child handles, so the diff needs the child-handle seed under a grant first).

## The insertion/removal engine as one shared framework type (description, no code)

Candidate: one `RowMutationPreparation<Schema>` in the replication module, next to `RetainedMutationPreparation`, used by 2D, 3D and 5D. The 5D engine in `S5m/🦀️.rs` splits cleanly into a part that knows nothing of 5D and a part that is schema.

Independent of 5D (moves to the framework unchanged):
- The preparation struct shell: flight, diagnostic, message ledger, output diff, inverse row vector with its factory retirement, the retirement of the output, `decision_phase`/`inverse_phase`/`decision_done`/`inverse_done`/`closing`, cursor and `at`.
- The whole close ladder: `begin_close*`, `close_demand`, `close_work_demand`, `close_reply`, `requires_original_birth/control`, `terminal_is_empty`, the `slot!` macro and the `field_close`/`poll_close`/`owner_close` helpers, the route constants.
- The quote and turn arithmetic: `fixed`, `nested`, `child`, `paid`, `stalled`, `progress`, the `inner = body - 1` and `child_max = max - 1` rule that fixed the 4096-byte stall, the one-short grant admission, work quotes as `advance_work_demand + 1`.
- The phase machine itself: scan one row per turn, same-check, one funded `try_reserve_exact(1)` skeleton, then a chain of (advance, take) slot pairs, then the three diagnostic turns (start, advance, take), and the inverse chain with the same pair structure. The two local macros `advance!` and `take!` are generic over slot name, route and source.
- The slot type set as a closed list of generic parameters: text, optional text, whole row of a type. A slot is `RetainedFieldPreparation<T>`; the framework can offer a tuple or a typed slot bank instead of five named fields.
- The decision vocabulary: `Dup::{Fatal,Noop}`, refusal reasons and their severities, `Admitted`/`Refused` assembly, `take_decision`, `take_inverse`.

Dependent on 5D (stays in the schema crate, a trait the framework asks for):
- The table set (`Table`: document, parts, volumes, fasteners, compat) and its row/key types: the closure `found(command, base, cursor) -> Option<bool>`, `id_at`, the key of a row (id string, or the compat pair).
- The diff shape: `start` builds a diff with one insertion, removal or modification row of the schema's own delta type (`Puzzle5dPartsDelta` and its insertion/removal/modification structs), and the `put_*` closures that write a cloned text or row into that skeleton.
- The command shape: the `source` accessors that project into the command (`m.project(disc, ...)`), the inverse skeleton per leaf (`inverse(command, base, at)`), and the `put_inverse` closures into the inverse command.
- The base row access: `part_ref`/`volume_ref`/`fastener_ref` projections and their discriminators.
- The list of leaves and the `spec(command)` dispatch.

Consequence for the framework trait: `trait RowSchema { type Command; type Base; type Diff; fn spec(&Command) -> Option<&'static LeafSpec<Self>>; }` and `LeafSpec<Self>` holding exactly the fields of today's `Spec` and `InsSpec`; `LeafSpec` is plain data of function pointers plus two `&'static [u8]` chains. The rows of the three dimensions that differ today (2D node table, 3D object/volume tables, 5D five tables) are only different `LeafSpec` values. What it cannot hold yet: the growing cascade (several rows per command) and the nested modification (a row inside a part patch); both are a second chain kind (a loop over a base scan) that the framework type should have before the shape is frozen, so the 11 remaining 5D leaves are the right test of the interface.

## Step 5: the 11 missing edit types and the generated package (m5d12)

### Count from source (41 edit types of `Puzzle5dMutation`)

| State | Count | Types |
|---|---|---|
| Compiled and run | 0 | nothing of the mutation leaves has compiled yet (m5d12-1 and m5d12-2 are queued behind r5d12-3 in the nat lane) |
| Written, never compiled | 35 | the 30 of Step 4 (engine `🧳️retained/🦀️.rs`, leaves `🧱️leaves/🦀️.rs`) plus 5 new: `DeletePart`, `RemovePartGrip`, `AddPartGrip`, `ReplacePartGrip`, `ReplaceKindCatalogs` (file `🪜️listed/🦀️.rs`) |
| Missing | 6 | `DragSelection2d`, `DragSelection3d`, `RotateSelection3d`, `ScaleSelection3d` (blocked, see below), `SpliceSceneRows`, `SpliceSceneRowBatch` (not written) |

### Generated package (no mount in the live 5D crate)

- Generator `m5d12-mkpkg.py <dir> [listed]`: writes a standalone `Cargo.toml` (own `[workspace]`, absolute path dependencies resolved from the 5D workspace, lib name `semio_s_artifact_puzzle_5d_mut_any_5`), `lib.rs` and `mirror.rs` (copy of the create-part test crate root and mirror with absolute `#[path]` for every module, plus the retained module mounted inside `pub mod mutations`), and for `listed` an `engine.rs` (copy of the real engine with the mount patch applied by exact string replacement, every anchor asserted once), `tests.rs` (real test file with the fixture path swapped) and `cases.json` (made by `gen5d_listed.py` in the scratchpad: the 67 cases plus 21 for the five listed types, with `exactMessages` which also compares level, code and text with the cold outcome).
- `m5d12-pkg`: the 30 only, real files by `#[path]`, nothing patched. Log `m5d12-1.log`.
- `m5d12-pkgx`: the 30 plus `🪜️listed` through the patched engine copy. Log `m5d12-2.log`.
- Lock: `m5d12-lock.sh <dir>` copies nothing; it refreshes the lock of the copied 5D workspace lock offline (`cargo update --workspace --offline`), 93 unchanged entries, no external entry changed.
- Both runs: `NAT_JOBS=4 nat-native-tests.sh <log> 4000 --manifest-path <dir>/Cargo.toml --features testkit --test retained-mutation` (no `--locked`, the wrapper adds it).

### Mount patch of the five listed types (engine, applied only to the generated copy)

1. `#[path] mod listed;` next to `mod leaves;`, field `x:listed::Slots` (+ `x:Default::default()` in `new`), `Self::x_birth_work()?` in `birth_work`.
2. First line of `decision_demand`, `decision_work_demand`, `decide_reply`, `inverse_demand`, `inverse_work_demand`, `inverse_reply`: `if listed::Leaf::of(m.get()).is_some(){return self.x_...}`.
3. Close ladder: `begin_close` calls `x_begin_close`; `close_demand`, `close_work_demand`, `requires_original_birth`, `requires_original_control`, `close_original_birth_step` ask the listed owners right after the diagnostic line; `close_reply` gets one branch `x_close_step`; `terminal_is_empty` adds `x_terminal_is_empty`.

### What the five listed types do

- Refusal and no-op texts with ids use `RetainedDiagnosticSpec::with_parts` (`part-grip "P" not found`, `part "P" not found`, `Grip "G" not found on part "P".`, `Grip "G" already exists on part "P".`) through two extra diagnostic preparations (one and two targets); the fixed texts use the engine diagnostic. Cases with `exactMessages` compare level, code and text with the cold message.
- `AddPartGrip`, `ReplacePartGrip`: scan the part, then its grips (one row per turn), skeleton with exact vector reservations (part modification and grip insertion or modification), part id, grip id, whole-grip clone (`Puzzle5dGrip` slot) and the three optional texts of the patch (grip kind, board kind, label) cloned only when they changed. The scalar patch is computed in the skeleton turn.
- `RemovePartGrip`, `DeletePart`: count scan (one fastener per turn) of the severed fasteners, one `RetainedFieldList<Text,Puzzle5dFastenerRemoval>` for the removal rows (id cloned per row), then one fix pass writes the base index of every removal because the list map only knows the position. The inverse is one `RetainedFieldList<Puzzle5dFastener,Puzzle5dMutation>` filled backwards (cold order: connects in reverse base order, then the add or create row last), a fix pass for `index`, then the tail row is pushed after one exact `try_reserve_exact(1)` and filled by clones.
- `ReplaceKindCatalogs`: one whole-value clone of the optional catalogs, then one compute turn runs `split_and_seed_kind_catalogs` on the clone and compares the handle id and the extra with the base; the inverse is one compute turn with `kind_catalogs_of`.

### Known gaps, all stated

- `protocol` does not re-export `RetainedFieldList` and `RetainedDiagnosticPart` (framework change needed, not made); `🪜️listed` imports them as `protocol::RetainedFieldList` and `protocol::RetainedDiagnosticPart`. If the re-export is not added, `m5d12-2` stops at E0432.
- `RetainedFieldList` has no `close_original_birth_step`; if a list still needs the original birth the listed close step answers a refusal result (never a panic).
- The tail push after a list reserves one more row (`try_reserve_exact(1)`) and may move the finished rows once; the quote is one row of capacity.
- `split_and_seed_kind_catalogs` and `kind_catalogs_of` allocate inside one turn that is quoted by the size of its results only.
- `DeletePart` scans the grips of the part for every fastener (per-turn work grows with the grips of one part, not with the table size).
- The four selection edits are not written: their cold warnings `mutation.partial` join an unbounded id list into one message and name that list as the message target; the diagnostic parts allow eight fixed parts and one target per part, so a funded message needs a joined-id part (framework). Their diff rows also need a map that sees the payload scalars (the list map is a plain `fn(T,usize)->R`), i.e. a fix pass per row as above.
- `SpliceSceneRows` has a cold per-table delta already (removals plus insertions); the funded form needs three table variants of two lists plus the inverse payload lists and a key-uniqueness scan; not written. `SpliceSceneRowBatch` needs the delta fold of dependent splices on a moving base (design in Step 3) and is not written.

### Step 5b: decisions after the coordinator's answers

- Re-exports of `RetainedFieldList` and `RetainedDiagnosticPart` through `protocol`, joined-id diagnostic parts and `close_original_birth_step` of the list come from agent ab8ed10a993a9e1c8; `m5d12-2` was taken out of the queue (script and its flock child by pid) and is queued again when they land. `m5d12-1` (the 30) stays queued.
- Pre-check against the 3D failure list (`m3d13-2.log`: missing `Mutation` impl from a truncated mirror, unresolved modules, one `$(...)?` macro repetition without variable): the 5D package copies the working create-part test crate mirror instead of truncating the real root, and `row_leaf!`/`doc_leaf!` only repeat groups that contain their variables. No equal mistake found; the first real compile still decides.
- Size: product sources of the set today are 145142 bytes in 3 files and 1813 lines (engine 54469, leaves 37408, listed 53265); tests 16.7 KB plus 77.5 KB fixture. Home: the crate that defines the enum, mounted ungated (CORRECTED Dec 13, see Step 6); told af26b3c0f1bd5cac6.
- Splice (not yet written, on purpose: the first compile shows the API mistakes before another 350 lines repeat them). Plan: `SpliceSceneRows` = one `Sp` trait with three table types (parts, fasteners, kind compatibility), phases: static checks (shape, extent, overflow, outside), key-uniqueness scan (inserted row against kept base row or earlier inserted row, one comparison per turn), parts-only disconnect scan (one fastener per turn), then three lists per table (removed rows cloned from `start+k` mapped to removals, inserted rows cloned from the payload mapped to insertions, inverse payload rows cloned from the base range), a fix pass for the indexes (list map sees only the position), inverse row `SpliceSceneRows` with table text clone. Law compares document and inverse, not the diff.
- `SpliceSceneRowBatch`: piece table per table (segments Base(range) or Payload(edit,range), at most 2 per edit plus one, so at most 65 segments reserved once); each edit splits and replaces segments in one bounded turn, keys are validated against the virtual table, the inverse payload of edit k is read through the table as it stands after edits before k; the final per-table diff is read off the segment list. Needs the same lists as above and one segment vector.
- Selections: one place builds the joined text (a funded `Joined` step that appends target ids into one reserved `String` and hands it to the new diagnostic part); everything else (classification, per-member patch rows with a fix pass) is written around it once the diagnostic API is in.
- Crate home (answer of af26b3c0f1bd5cac6): the orphan rule keeps `impl RetainedMutation<Puzzle5dSnapshot> for Puzzle5dMutation` in the crate that defines the enum, so the files are mounted there UNGATED (`mod retained; pub use retained::Puzzle5dMutationPreparation;`; CORRECTION Dec 13: the product's typed_root_retained! needs the impl in normal builds, wasm included, the gate gave E0277 in 2D; only fixtures and test helpers may be gated; the test package mirror keeps its gate only because it is a test package), the host crate is split to keep room (limit 262144 B, 32 files, 4000 lines per config, test config counts gated mods), and carved crates re-export `crate::standards::v1::subsets::any::schema::*` so my module paths stay unchanged.

## Step 6 (Dec 13): count and state after m5d12-9

- Compiled and run: 30 of 41 (package m5d12-pkg). m5d12-9: 4 laws pass (frozen cases incl. undo, body size, halving, cancellation), catalogue law red by design (11 unfunded).
- Written, awaiting compile: 5 of 41 (AddPartGrip, ReplacePartGrip, RemovePartGrip, DeletePart, ReplaceKindCatalogs) in 🪜️listed; ported to the tag API (tag = base row index kept in `x.next` for one push; fix passes removed). Run m5d12-10 on package m5d12-pkgx (3000 MB, queued by main).
- Missing: 6 of 41 (dragSelection2d/3d, rotateSelection3d, scaleSelection3d, spliceSceneRows, spliceSceneRowBatch).
- Fixes: inverse of an empty diff is [] (cold admit_inverse); CHILD_BODY_FLOOR = size_of usize + f64 for every child body (fixed-array prefixes quote zero work below it).
- WIP copy for the engine crate: ready/m5d13-wip.

- Correction (Dec 13): the engine is NOT behind `cfg(any(test, feature="testkit"))`; mount `mod retained;` ungated. Only test helpers are gated. The enum crate mut-any-5 is 153947 B and the engine adds about 144 KB (+25 KB for splice), so it needs about 140 KB relief (plan: T/engine-crates-dec13.md section 5).
- Turn cap of the test: `turn_cap()=16+8*len(fixture json)`, the same rate as the body-size bound over the whole fixture, so a stall is still caught.
