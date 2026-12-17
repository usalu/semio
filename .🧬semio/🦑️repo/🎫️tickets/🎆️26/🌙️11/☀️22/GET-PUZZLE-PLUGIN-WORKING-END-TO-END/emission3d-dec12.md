# emission3d (2026-12-12): Puzzle3dDiff retained router and Puzzle3dSnapshot projection

S3 = `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any`.

## What exists now
- `impl RetainedDiff<Puzzle3dSnapshot> for Puzzle3dDiff { type Apply = Puzzle3dDiffApply }`, router in `S3/🧬️schema/🔺️diff/🧳️retained/🧭️router/🦀️.rs` (included from `🧳️retained/🦀️.rs`), re-exported from the diff crate as `Puzzle3dDiffApply`.
- Field order: domain, meta, objects, attractions, target volumes, references (preflight and commit); closes run in reverse.
- `domain` is a plain scalar the diff replaces: the whole `Puzzle3dDiff` is a row patch over `Puzzle3dSnapshot` with the single funded field `domain` (`retained_domain_fields`), applied by the framework `RetainedPatchDiffApply`.
- Nested lists are no longer refused: `Puzzle3dObjectPatch.vortices` and `Puzzle3dMetaPatch.kind_compatibility` use the framework `retained_row_patch!(... nested{field: Delta => Row, Vec<Row>})` (`ListNest`). The three refusing wrappers of retained3d-1 (`Puzzle3dMetaApply`, `Puzzle3dObjectApply`, `Puzzle3dObjectsApply`) are deleted.
- `artifact` and `schema` in a diff are refused in preflight as `UnsupportedOwner`: no 3D mutation writes them (checked all 37 `Puzzle3dMutation` leaves; `ChangeDomain` is the only top-level scalar writer, and it writes `domain`). `artifact` replaces the whole snapshot and only an inverse of an import could carry it.
- `Puzzle3dSnapshot` derives `RetainedClone`, `SnapshotProjection` (`by_value_projection`, so `Output = Self`) and `retire_owned(cold_ceiling = 4096)`; `Puzzle3dMeta` derives `SnapshotProjection`; manual `SnapshotProjection` for `Puzzle3dObjectAnchor` and `Puzzle3dCompatSpecificity` (copy scalars, same shape as 2D).

## Not lifted into the framework (follow-up)
The router is the 2D router with a different field table (generated from the 2D text, only the field-specific arms differ). It was not lifted because a generic `retained_diff_router!` needs a field table with per-field projections as closures (macro hygiene) and the 2D file must stay untouched this ticket. Follow-up: add the macro beside `TypedRootDiffApply` in `🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained`, then migrate 2D, 3D and 5D onto it and delete the three copies. Also: 2D still carries its own `nested_list_patch_apply!` and `🏘️nodes` owner; the framework `ListNest` covers both (the 3D nest laws run on `Vec`; 2D uses `PagedList`, which `ListNest` tests also cover).

## Laws (language-agnostic fixture `S3/🧬️schema/🔺️diff/🧪️tests/🧬️retained/🧫️fixtures/🧭️router.json`)
Every field alone, combined, delete with cascade, refused removes (object, nested vortex, kind pair, reference after admitted fields), empty diff; each funded case equals the cold apply and the JSON oracle, one-short grants change nothing (preflight and commit), heap equals receipt in `drive`, cancel before every turn closes to empty. Test target `retained-diff` of crate `semio-s-artifact-puzzle-3d-diff-retained-tests`.

## Retained mutations 3D (step 3 counterpart, owner: mutation lane)

S3 = `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any`. Written, NOT mounted, NOT compiled (no run has touched it): `S3/🧬️schema/🧬️mutations/🧳️retained/{🦀️.rs,📐️rows/🦀️.rs,➕️inserts/🦀️.rs,➖️removes/🦀️.rs,🪺️nested/🦀️.rs,🧪️tests/{🦀️.rs,🔣️.json}}`. Funded: 33 of 38 (A 22, B 5, C 4, E 2). Not funded, still `UnsupportedOwner`: D (delete-object, remove-object-vortex) and F (drag-, rotate-, scale-selection), see below.

### Inventory: 38 edit types of `Puzzle3dMutation` (S3/🧬️schema/🧬️mutations/🦀️.rs lines 38-75) by diff shape

| Shape | Count | Edit types | Diff built |
|---|---|---|---|
| A. patch one addressed row by id, scalar or one cloned value | 22 | objects 9: move-object, rotate-object, scale-object, change-object-anchor, -hidden, -locked, change-object-kind, edit-object-label, change-object-mesh; target volumes 5: move, rotate, scale, hidden, locked; references 5: move, resize, hidden, locked, replace-reference-source; replace-attraction-geometry (8 scalars, per-field patch); change-domain (root `domain` field); replace-kind-catalogs (`meta.kind_catalogs` field) | `objects` / `target_volumes` / `references` / `attractions` `.modified[1]{id,patch}`; `domain`; `meta` patch. Verdicts: target-missing error, no-op warning with empty diff. No invariant check in these 3D diffs. |
| B. insert one row (index clamped, duplicate id fatal) | 5 | create-object, create-target-volume, create-reference, connect-vortices, connect-kind-compatibility | `X.inserted[1]{index,row}` |
| C. remove one row by id | 4 | delete-reference, delete-target-volume, disconnect-vortices, disconnect-kind-compatibility | `X.removed[1]{id,index}` |
| D. remove with cascade over attractions | 2 | delete-object (removal + attractions touching its vortices), remove-object-vortex (nested vortex removal + cascade) | `removed` + `attractions.removed[n]` |
| E. nested vortex patch | 2 | add-object-vortex (object patch with vortices insertion), replace-object-vortex (nested vortex patch) | `objects.modified[1]{id,patch{vortices}}` |
| F. selection | 3 | drag-, rotate-, scale-selection | multi-row `objects`/`target_volumes` patches plus follow solving |
| Total | 38 | | |

Cold inverses: shape A is the same leaf with base values; B is the dual removal; C and D are the dual insertion plus restore rows; E the dual nested edit; F the per-row restoring moves.

### What the 2D code covers

The 2D code funds shape A for nodes only (9 of its 36 leaves); there is no 2D create, delete, nested or cascade code to copy (the earlier claim of 36 funded 2D leaves is wrong). The 3D engine therefore generalises the 2D one:

- `Spec` per leaf carries `mode` (Target, Fresh{fatal}, Single), `count`, `is_at`, `place`, `invalid`, `check` (Go, Same, Missing), `open` (reserves the diff rows exactly, quoted as `open_bytes`), `skeleton` (pushes the inverse row), and two static lists of typed clone steps `dfills` (diff) and `ifills` (inverse).
- A `Step` names one field slot (`n`), where the value is read (`source(m,b,at)` as a `RetainedCloneRef` projection of the command or the base snapshot), where the clone is written (`put(out,m,b,at,value)`) and an optional `when` guard (skips a step, e.g. replace-object-vortex clones kind and label only when they differ).
- Slot types with their per-preparation counts (diff and inverse share the arrays, so ordinals are unique across both): Text 4, OptText 3, ReferenceSource 2, OptKindCatalogs 2, Object 1, TargetVolume 1, Reference 1, Vortex 2. A consumed field cursor is not terminal until it is closed, so every step owns a slot; the close ladder closes every slot in array order.
- Per turn: one decision phase (invalid, scan one row, check, open, then per step an advance turn and a take turn, then the diagnostic turns) and the same for the inverse (reserve, then per step advance and take).
- Leaves by module: `📐️rows` A (existing 18 plus replace-attraction-geometry, replace-reference-source, change-domain, replace-kind-catalogs), `➕️inserts` B, `➖️removes` C, `🪺️nested` E.

Not written: shape D (2 leaves) and shape F (3 leaves). D needs one clone slot per cascaded attraction (unbounded count, so the field preparations would need a quoted, closable vector of preparations that the framework does not offer), F needs the follow solver (BFS over attractions with several allocating collections) as a quoted stepwise machine. Until then these 5 leaves answer `UnsupportedOwner` from their demand, and the test `every_catalogue_kind_has_a_funded_leaf_and_a_frozen_case` names them.

Deviations from the cold path: refusal and no-op messages are static generic texts (funded diagnostics take `&'static str`); codes, levels and counts match the cold path, the texts with ids do not. The scan, the same-check and the nested vortex lookups each count as one work unit per turn although the nested lookup walks one object's vortices.

Body arithmetic is the fixed one: child-advance phases charge 1 byte and pass `body-1`; only phases that move a row header charge it, with the real size (`Spec.row_bytes`, `size_of::<Puzzle3dMutation>()`); a child step that reports no progress while not ready is an error (`stalled`).

### Mount lines (for the 3D mutations carve; nothing applied)

The module expects, at the level of `Puzzle3dMutation`: `Puzzle3dMutation`, `Puzzle3dSnapshot`, `Puzzle3dDiff` and the 33 payload structs (every funded variant's payload) visible to `super`, plus the diff crate's delta, insertion, removal, modification and patch types and the model crate's row types (named in the `use` lines of the shape modules). The engine file declares `mod rows` with `#[macro_use]` first, then `mod inserts`, `mod removes`, `mod nested_rows`; the shape modules use the `src!` and `collection!` macros from `📐️rows`. Mount inside the module that holds the enum:

```
#[path = "<up to S3>/🧬️schema/🧬️mutations/🧳️retained/🦀️.rs"]
mod retained;
pub use retained::Puzzle3dMutationPreparation;
```

Test package manifest additions (test package that already depends on the mutations carve): dev-dependency `semio-framework-value-clone-source-testing` (path as in the 2D mutations crate), `semio-s-artifact-puzzle-3d-diff`, `serde_json`, `serde` with the testing feature that enables `Serialize`/`Deserialize` on the mutation and the snapshot, and
```
[[test]]
name = "retained-mutation"
path = "<up to S3>/🧬️schema/🧬️mutations/🧳️retained/🧪️tests/🦀️.rs"
```
`Cargo.lock` needs the one new edge `semio-framework-value-clone-source-testing` in that package's list (hand edit, sorted, as done for 2D). The tests import `semio_s_artifact_puzzle_3d_mutations::{Puzzle3dMutation,Puzzle3dMutationPreparation,Puzzle3dSnapshot}` and `semio_s_artifact_puzzle_3d_diff::Puzzle3dDiff`; adjust to the real crate names at mount time.

### Unproven

Everything in S3 retained: no compile, no run. Fixture JSON field names (`newOrigin`, `widthWorld`, scale as `{"uniform":..}`) are guessed from the Rust names and must be checked by the first run.

## Step 6 patch for 3D (unmounted text; every assumption marked [A]). S3E = `S3/✏️editor`
Preconditions that do not exist yet: [A] all 38 `Puzzle3dMutation` leaves funded (today 18 of 38; the other 20 answer `UnsupportedOwner`, mounting before that would turn 20 working edits into refusals, so mount is BLOCKED until the mutation lane finishes shapes B-F and the four unfunded shape-A leaves); [A] `Puzzle3dPlaySnapshot` gets the same adapter as 2D (`SharedTypedRoot` impl with `typed`, `typed_mut` (None when `value`/`derived` filled), `from_shared_typed`, `forget_derived`; `semio_framework_value::shared_typed_root_projection!(Puzzle3dPlaySnapshot)`; `protocol::typed_root_retained!(Puzzle3dPlaySnapshot; diff Puzzle3dDiff; mutation Puzzle3dMutation)`), in the 3D play snapshot authority file (none of `SharedTypedRoot|typed_root_retained|shared_typed_root_projection` occurs in S3 today); [A] `Puzzle3dMutation: ArtifactCanonicalJsonTree` (the 2D mutation derives `CanonicalJsonTree`; check 3D's derive at `S3/🧬️schema/🧬️mutations/🦀️.rs`).

### S3E/📬️store-preparation/🦀️.rs: new full content (the file stays; it is `#[path]`-mounted at `S3E/🦀️.rs:237-239` with `use self::store_preparation::*;`)
```rust
//! 📬️ Store preparation: the one-item publication factories of the Config lane and of the Artifact lane.

use super::*;
use std::sync::Arc;
use store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory;

//#region 📬️StorePreparation
/// 📦️ Fixed 32 KiB envelope one retained `Puzzle3dConfig` commit may occupy; the same bound the replaced preparation enforced.
const PUZZLE3D_CONFIG_STORE_MAXIMUM_BYTES: usize = 32_768;

/// 🎚️ Config lane: the bounded cold route like playbook and 2D. `maximum_bytes` is the replaced envelope constant, `mutation_bytes` and `snapshot_bytes` are the canonical JSON lengths the replaced `puzzle3d_config_store_mutation_bytes` and `puzzle3d_config_store_bounded_bytes` measured (`to_json_string(..).len()`), and `heap_quote` is `ColdHeapQuote::reference`, four clones of base plus mutation plus one 4096 byte page.
pub(super) fn puzzle3d_config_store_preparation_factory() -> Arc<dyn ArtifactStoreOneItemPreparationFactory<Puzzle3dConfig, Puzzle3dConfigMutation>> {
    store::bounded_cold_mutation_apply_preparation_factory::<Puzzle3dConfig, Puzzle3dConfigMutation>(store::ColdPreparationBounds {
        maximum_bytes: PUZZLE3D_CONFIG_STORE_MAXIMUM_BYTES,
        mutation_bytes: |mutation| to_json_string(mutation).len(),
        snapshot_bytes: |snapshot| to_json_string(snapshot).len(),
        heap_quote: |snapshot, mutation| store::ColdHeapQuote::reference(to_json_string(snapshot).len(), to_json_string(mutation).len()),
    })
}

/// 🧩️ Artifact lane: the generic funded route over the retained `Puzzle3dDiff` and `Puzzle3dMutation` leaves.
pub(super) fn puzzle3d_artifact_store_preparation_factory() -> Arc<dyn ArtifactStoreOneItemPreparationFactory<Puzzle3dPlaySnapshot, Puzzle3dMutation>> {
    store::mutation_apply_preparation_factory::<Puzzle3dPlaySnapshot, Puzzle3dMutation>()
}

/// 🔌️ Standalone path of `build_artifact_store_one_item_preparation_factory`: the old factory answered `operation_wire_source` itself; the owners path gets it from `owners.operation_wire.source`.
pub(super) fn puzzle3d_standalone_artifact_store_preparation_factory() -> Arc<dyn ArtifactStoreOneItemPreparationFactory<Puzzle3dPlaySnapshot, Puzzle3dMutation>> {
    store::operation_wire_preparation_factory(puzzle3d_artifact_store_preparation_factory(), semio_s_artifact_puzzle_3d_mutations::io::binary::mutations::prepared_operation_wire_source, |_| None)
}
//#endregion 📬️StorePreparation
```
[A] The 3D old factory also overrode `operation_wire_source`: verify at S3E/📬️store-preparation lines 227-275 before deleting (read-only check not done for 3D beyond the owners path). `to_json_string` comes from `S3E/🦀️.rs:118` via `use super::*`.

### Edits in S3E/🧩️play-app/🦀️.rs
- Line 26 (`puzzle3d_document_semantic_birth`): `factory_arc_birth_bytes::<Puzzle3dArtifactStorePreparationFactory>()` -> `factory_arc_birth_bytes::<store::PagedOneItemPreparationFactory<Puzzle3dPlaySnapshot, Puzzle3dMutation, store::MutationApplyEdit<Puzzle3dPlaySnapshot, Puzzle3dMutation>>>()`.
- Line 79: `Some(puzzle3d_config_store_preparation_factory())`.
- Line 83: `Some(puzzle3d_standalone_artifact_store_preparation_factory())`.
- Line 97: `(puzzle3d_artifact_store_preparation_factory(), Arc::new(Puzzle3dHistoryPreparation::default()))`.
- Line 100 `owners.operation_wire.source = semio_s_artifact_puzzle_3d_mutations::io::binary::mutations::prepared_operation_wire_source;` stays.

### Delete (all in S3E/📬️store-preparation/🦀️.rs, replaced by the block above)
`Puzzle3dConfigStorePreparation` (struct, lines 8-15, `impl` 47-105, trait impl 106-161), `Puzzle3dConfigStorePreparationFactory` (17-18, 162-214), `puzzle3d_config_store_bounded_bytes` (25-31), `puzzle3d_config_store_mutation_bytes` (42-45), `Puzzle3dArtifactStorePreparationFactory` (215-216, 227-275), `Puzzle3dArtifactStorePreparation` (218-226, 276-386 including `advance_prepared` and the cold `inverse`/`apply_diff_cold`/`prepare_one_item` calls), every `OneItemOwners` use (lines 9, 201, 219, 272). Dangling check: `S3E/🧪️tests/🔬️unit/🎛️dispatch-and-operation-laws/🦀️.rs:21` only names `Puzzle3dArtifactStorePreparationFactory` in a doc comment (reword it to the new function). No other S3 reference to the deleted names (rg over S3).
### Then
Build the 3D editor lib, run the 3D mutation-latency law and `editor-gestures` (the 8-turn law), the 3D apply-sharing tests, and the 3D import/history tests that load documents. Expect the emission law for 3D to appear only when someone adds a heap-observer law for 3D (none exists, per `funded-kits-audit.md`).

## 3D typed-root adapter and resolved [A] items (unmounted text, written against the CURRENT 2D `S2/✏️editor/📸️snapshot/🌱️play-snapshot-authority/🦀️.rs`)
P3 = `S3/✏️editor/📸️snapshot/🌱️play-snapshot-authority-and-codecs/🦀️.rs`. Nothing below is compiled; nothing in P3 or any Cargo.toml was edited.

### 1. Retirement seed: 3D drops nothing unreceipted
2D needed its seed fixed because `derived` (the `OnceLock<Arc<Puzzle2dDerivedForms>>` cache, 352 bytes) was dropped by `into_inner()` without a receipt. 3D has exactly two fields, `typed: Arc<Puzzle3dSnapshot>` and `value: OnceLock<Arc<DslValue>>` (P3:8-9), and the seed at P3:158-163 already moves both into `ArcLease` fields (`typed` always, `value.into_inner().map(ArcLease::new)`). No cache is dropped bare, so the seed and its `RetirementCursor` type stay as they are. 3D needs no `Puzzle3dDerivedForms`. (5D: same result, see `emission5d-dec12.md`.)
The 3D `RetireOwned` also overrides `retirement_cold_bytes` / `retirement_cold_release` (P3:165-176); the 2D file has no such override. The trait still declares them (`rg` in the framework), and `S3/✏️editor/📸️snapshot/🧪️tests/🔬️play-pack/🦀️.rs:80-92` (`play_snapshot_retires_cold_only_while_its_typed_authority_is_shared`, with `🧫️fixtures/❄️cold-play-snapshot.json`) pins it. Decision for the mount: delete both overrides, that test and the fixture together with the cold route (same as 2D, which already dropped them), not before.

### 2. Edits to P3 (existing file, so text only)
a) Insert before `//#endregion 🔖️PlaySnapshot` (P3:155), after the last `SemanticMutation` impl:
```rust
/// 🔗️ The play root shares one typed authority and caches its host view, so it clones deep through the shared-root cursor and projects through the owned-field projection.
impl semio_framework_value::retained_clone::SharedTypedRoot for Puzzle3dPlaySnapshot {
    type Typed = Puzzle3dSnapshot;
    fn typed(&self) -> &Puzzle3dSnapshot { Puzzle3dPlaySnapshot::typed(self) }
    fn typed_mut(&mut self) -> Option<&mut Puzzle3dSnapshot> {
        if self.value.get().is_some() { return None; }
        std::sync::Arc::get_mut(&mut self.typed)
    }
    fn from_shared_typed(typed: std::sync::Arc<Puzzle3dSnapshot>) -> Self { Self { typed, value: std::sync::OnceLock::new() } }
    fn forget_derived(&mut self) { self.value = std::sync::OnceLock::new(); }
}
semio_framework_value::shared_typed_root_projection!(Puzzle3dPlaySnapshot);
protocol::typed_root_retained!(Puzzle3dPlaySnapshot; diff Puzzle3dDiff; mutation Puzzle3dMutation);
```
b) Append at the end of P3 (after `//#endregion 🧪️TestSerde`):
```rust
#[cfg(test)]
#[path = "🧪️shared-root.rs"]
mod shared_root_tests;
```
c) `S3/✏️editor/📸️snapshot/📦️packages/🦀️rust/Cargo.toml`, add under `[dev-dependencies]` (13 `../`, the same depth as `✏️editor/🪟️window/📦️packages/🦀️rust` which already carries the first line):
```toml
semio-framework-value-clone-source-testing = { path = "../../../../../../../../../../../../../🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🔗️source/🧪️testing/📦️packages/🦀️rust" }
semio-framework-value-testing-allocator = { path = "../../../../../../../../../../../../../🧰️framework/🔨️modules/🌱️value/🧪️testing/💾️allocator/📦️packages/🦀️rust" }
```
`semio_framework_value::__private::snapshot_projection` is a plain `pub mod __private` of the value crate (`🌱️value/📦️packages/🦀️rust/🦀️.rs:42`), no feature needed. `Cargo.lock` of the 3D workspace will go stale (two new dev edges), so the locked runner will refuse until the coordinator refreshes it.
Why each line is sound: `Puzzle3dSnapshot` derives `RetainedClone` (`S3/🧬️schema/📸️snapshot/🦀️.rs:16`), which `SharedTypedRoot::Typed` requires; the macro supplies `RetainedClone for Puzzle3dPlaySnapshot` (`SharedRootCursor`) so no other impl exists (rg: none in S3); `typed` as an associated fn shadows nothing because the inherent `typed()` (P3:30) is called by path, as in 2D; `Puzzle3dDiff`/`Puzzle3dMutation` are already imported in the snapshot crate root (`S3/✏️editor/📸️snapshot/🦀️.rs:13-14`); `protocol` is the crate alias there.
Why `typed_mut` checks only `value`: it is the only cache (3D has no `derived`); clone shares the `value` cell Arc (P3:62-69), so an in-place edit with a live cell would leave every clone serving the old document, which is what the check prevents.

### 3. Tests that go with it (written as new files, included by nothing until edit b) is applied)
- `P3-dir/🧪️shared-root.rs` and `P3-dir/shared-root.json` (new, in the same dir as P3). Reuses the framework law `🌱️value/📽️projection/🧪️tests/shared-root-laws.rs` through `RootLaw` exactly like 2D: clone cancels on the original source, at each cut, inside the typed pages, publishes a unique deep root and retires it. Plus two own tests:
  - `play_root_typed_access_needs_an_empty_view_and_an_unshared_arc` walks all four cases: shared+filled, shared+empty, unique+empty (writes through `typed_mut`), unique+filled, then back to unique+empty after `forget_derived`.
  - `an_edit_on_a_base_with_a_filled_view_publishes_an_empty_root_and_leaves_the_base_filled`: the post is built with `from_shared_typed` (what the shared-root cursor does), has an empty cell, its `value()` equals the edited document's value and differs from the base's, and the base's filled cell and value are untouched.
- NOT verified: nothing was compiled or run. The `cuts` / `deepCuts` in `shared-root.json` are copied from 2D (40 objects x 3 vortices as the analogue of 40 nodes x 3 handles); the law asserts `advances == cut`, so if a 3D clone needs fewer advance turns than a cut, that cut fails and the list must be calibrated from the first run (not weakened: lower the cut to the real turn count). The 3D snapshot JSON shape (`objects`, `vortices`, `attractions`, `anchor: "derived"`) is copied from `S3/✏️editor/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json`; whether `serde_json::from_value` accepts the generated 40 objects is unverified.
- The through-apply law (a funded `Puzzle3dDiff` applied to a populated base, JSON oracle plus cold apply) cannot exist before the 3D leaves are funded (sc12-3d-1); at mount time add the store-level law from the 2D plan to the 3D store tests.

### 4. [A] items resolved by reading
1. `operation_wire_source` override (old 3D factory, `S3/✏️editor/📬️store-preparation/🦀️.rs:227-230`): it returns `semio_s_artifact_puzzle_3d_mutations::io::binary::mutations::prepared_operation_wire_source(operation)` (defined `S3/🚪️io/💾️binary/🧬️mutations/🦀️.rs:92`, signature `fn(&Puzzle3dMutation) -> Option<ArtifactPreparedOperationSource<'_>>`). The owners path sets the very same function into `owners.operation_wire.source` (`S3/✏️editor/🧩️play-app/🦀️.rs:99`) and the readers fall back to that store-wide source (found for 2D, same framework code). So on the owners path the override is redundant and line 99 stays; only the standalone `build_artifact_store_one_item_preparation_factory` path (play-app:83) has no owners and needs the decorator `store::operation_wire_preparation_factory(inner, prepared_operation_wire_source, |_| None)` already written in the patch above. The second argument is the source fn, the third the schema fn; the old 3D factory defined no schema override (the old file defines only `operation_wire_source`, P3-old lines 228-229, verified by grep), hence `|_| None`.
2. `Puzzle3dMutation: ArtifactCanonicalJsonTree`: yes. `S3/🧬️schema/🧬️mutations/🦀️.rs:31` derives `semio_framework_value::CanonicalJsonTree` on the enum. The Config side: `Puzzle3dConfigMutation` derives `CanonicalJsonTree` and `RetireOwned` (`S3/✏️editor/🎚️config/🦀️.rs:128`) and implements `Mutation` (543) and `ColdMutation` (573), which `bounded_cold_mutation_apply_preparation_factory` needs.
3. Adapter bounds for `mutation_apply_preparation_factory::<Puzzle3dPlaySnapshot, Puzzle3dMutation>()`: `S: SnapshotProjection<Output = S>` is given by `shared_typed_root_projection!`; `M: RetainedMutation<S>` is given by `typed_root_retained!` provided `Puzzle3dMutation` implements `Mutation<Puzzle3dSnapshot>` (it does, forwarded at P3:96-150) and its leaves implement `RetainedMutationLeaf` (sc12-3d-1; 18 of 38 today, so mount stays blocked); `M: ArtifactCanonicalJsonTree` per item 2.
4. Mount checks that stay open: the compile of all three items together, and the 3D history preparation `Puzzle3dHistoryPreparation` (a `ColdMutationApplyFactory`, play-app:97) is a cold route that must go with the 3D cold removal, it is not covered here.

## Funded slot list

`RetainedFieldList<T,R>` in `🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/🪡️field/📚️list/🦀️.rs`, mounted in `🪡️field/🦀️.rs` (`pub mod list`, `pub use list::RetainedFieldList`), laws in `🪡️field/📦️packages/🦀️rust/tests/{list.rs,list.json}` (5 of 5 green in the fast lane, log `🗑️generated/m3d12-list-9.log`; run with `m3d12-crate.sh`, which is `im12-ret.sh` plus `--manifest-path "$MANIFEST"` because the field package belongs to the framework workspace, not the root one).

What it is: `expected` rows are cloned one element at a time through ONE reusable `RetainedFieldPreparation<T>` slot; each finished clone is mapped by a caller-supplied `fn(T,usize)->R` into a row of the `Vec<R>` the diff wants. `T: RetainedClone`, `R: RetireOwned`. The caller selects the sources: before every clone turn it passes the reference of the next chosen element (projected by its real index), so a filtered subset (the attractions that touch an object) needs no filtered view; a counting scan gives `expected` first, and a bounded scan per turn gives the next index. Reverse order for inverses: the caller passes the indices from the end; `map` receives the position.

Interface (all methods are plain; the owner wraps them in its own `conclude` like the field operations):
- `new(expected)`; `birth_work()` (embedded slot birth, sum it into the owner's birth work); `len()`, `expected()`, `needs_source()`, `is_done()`, `take_rows()` (no allocation).
- `demand(src,body,max)` and `work_demand(src,body,max)`: the next turn's quote; `src` is `Some(ref)` exactly when `needs_source()`.
- `advance_reply(src,body,max,effect,reply,recover,original,map)`: one turn. States: reserve (one exact `try_reserve_exact`, capacity `expected*size_of::<R>()` quoted and receipted), clone (child turns), take (moves the value into the reserved vector, no allocation), settle (begin close of the slot, close it, then replace it by a fresh slot). Own `Flight`; routes 1 to 3 are internal.
- `begin_close()`, `close_demand(body)`, `close_work_demand(body)`, `close_reply(original,body,effect,reply,recover)`, `requires_original_birth()`, `requires_original_control()`, `terminal_is_empty()`: closes the slot in flight first, then retires the finished rows as one owner through `RetainedCloneClose`. A cancelled list closes to empty at any turn; Drop asserts `terminal_is_empty()`.
- Per-turn work does not depend on `expected` (law `work_per_turn_does_not_depend_on_the_count`). Counts 0,1,2,63,64,65,200 (200 rows of `String` exceed one 4096-byte page), lengths 0 to 5000, bodies 1 to 4097, one-short grants change nothing, cancel before every turn, nested owner element `Vec<String>`.
- Not yet used: `begin_close_folded_demand/paid` of the field preparation (saves one turn per element); the settle state still runs begin and close in separate turns.
- Mount from another crate: the list file reads `Done,Flight,Reply,conclude,native_child,retained_routed,RetainedFieldPreparation` and `value` from `super::lib`; define `mod lib` in the parent as in `🪡️field/🦀️.rs`.

### Stepwise cascade and follow solver design (3D, not yet written)

Cascades (delete-object, remove-object-vortex), with `RetainedFieldList` and the cold diff and inverse as oracle:
1. Count scan: one attraction per turn (1 work unit) counts those whose `attracting` or `attracted` equals `"{object}:{vortex}"` for the object's vortices (delete-object) or for the one vortex (remove-object-vortex). `n` and the ascending base indices are then known; the scan is repeated per list push to find the next index (one attraction per turn).
2. Diff: one `RetainedFieldList<Text,Puzzle3dAttractionRemoval>` over the attraction ids (map: id and base index into the removal, base order = the cold canonical order), plus the existing single removal (object) or the nested vortex removal; the list's rows become `attractions.removed` by one move.
3. Inverse (cold order: connects in reverse base order, then the create or add row last): one `RetainedFieldList<Puzzle3dAttraction,Puzzle3dMutation>` filled in reverse (indices from the end), map builds `ConnectVortices{... index:Some(base index)}` from the cloned attraction (moves, no extra allocation); then the object or vortex clone fill as before, pushed last into the same row vector, so the row vector's reservation is `n+1` rows (the list reserves `n`; the last row needs the engine's own reserve: reserve `n+1` by constructing the list with `expected=n+1` and a final element mapped from the object clone).
4. Preparation fields needed: the two lists and one scan cursor; close ladder gets the two lists after the field slots. Refusals and no-ops unchanged (target-missing, empty diff).
Open points: `Puzzle3dAttractionRemoval` and `Puzzle3dMutation` must be `RetireOwned` for `R` (the mutation enum retires through a factory today, see `row_close`), so the inverse rows may need the factory-based retirement of the rows vector as the engine does now, passed to the list instead of `owner_close`.

Follow solver (drag, rotate, scale selection): the cold solver is a breadth-first search over attractions with a visited set, a frontier queue, a pose map and result vectors; its per-expansion step (`puzzle3d_attraction_child_pose`, `derive_attraction_params`) is a pure function of one attraction and one parent pose, so it can run one expansion per turn. Missing in the framework: a bounded keyed map for the visited set and the pose map (the retained ordered map exists but is a cloned-map engine, not a scratch map), and an exact-capacity queue. Plan: scratch `Vec<Pose>` (one entry per object and volume, index = position in the base row order, so lookup by id is the existing bounded scan) and `Vec<u8>` visited flags, both reserved exactly once; frontier as a `Vec<usize>` of row indices of capacity `n_rows`, head index in a counter; every turn expands one frontier entry against one attraction (an expansion over m attractions takes m turns); port resolution by `strip_prefix` comparisons as in the cold helper. All scratch vectors are `RetireOwned` POD and retire through `RetainedCloneClose`. The cold solver is the oracle; the missing piece to confirm before writing is whether `puzzle3d_attraction_child_pose` takes owned `Puzzle3dPose` clones (a pose holds `[f64;3]` and a quaternion, no heap; `Puzzle3dScale` is Copy), which my earlier reading says it does.


## Diagnostic message parts

Crate `semio-framework-replication-retained`, module `diagnostic` (⚠️diagnostic/🦀️.rs). A diagnostic message is a short fixed sequence of parts; a static message is one part (one implementation).

- `RetainedDiagnosticPart::Text(&'static str)` and `RetainedDiagnosticPart::Target(usize)`; `Target(i)` is the text of target `i` of the N targets (Original `CloneRef<String>`, `Literal`, `Unsigned` as before).
- `RetainedDiagnosticSpec{level,code,message:RetainedDiagnosticMessage}`; build it only through the const fns `RetainedDiagnosticSpec::fixed(level,code,"text")` (one static part) or `RetainedDiagnosticSpec::with_parts(level,code,&[Text("Entity \""),Target(0),Text("\" not found")])`. At most `RETAINED_DIAGNOSTIC_PARTS` (8) parts, checked at const evaluation; `start` refuses a `Target(i)` with `i >= N` and a static text sum above `MUTATION_MESSAGE_ENTRY_BYTES` (4096).
- Quote: the allocation step quotes capacity = sum of all part lengths (target lengths from the funded targets), refused with OwnershipLimit if above 4096; then each step writes one bounded piece (min of remaining part, body, 2048, work units) on UTF-8 boundaries; empty parts are skipped for free; cancel and close are possible at any turn (the text slot closes like the code slot).
- Callers migrated from the old struct literal `RetainedDiagnosticSpec{level,code,message:"x"}` to `::fixed(level,code,"x")` (layout, idml, drawing, energy, 2d/3d/5d plugin files).
- Laws: `🧪️tests/🧩️parts/🦀️.rs` with fixture `🧫️fixtures/🔣️.json`: equality with `format!` for id in front, in the middle, twice, two ids, empty id, empty edges, multi-byte id, id longer than one page, single static part; one-short grants (items, copy, capacity, depth) change nothing; cancel and close at every turn; work per turn at most the granted units; overflow and a missing target are refused.

### Diagnostic message parts: text targets, target lists, count and joined parts

Full signatures: `diagnostic-list-api-dec13.md`. One example per form:

- Text target (any text source, e.g. a 2D `PagedUtf8` id): `RetainedDiagnosticTarget::Text(TextReadView::from_str("é-id"))` in the `[targets; N]` array; one exact reservation of `view.len()`, windows of at most min(body, 2048) bytes, each moving at least one whole character.
- Variable target list: `let mut ids=RetainedDiagnosticList::new(n); while !ids.is_done(){ids.advance_into(ids.needs_source().then(||views[ids.len()]),body,max,effect,reply)?}` then `prep.start_list(spec,total,&mut ids,grant)?` on a `RetainedDiagnosticPreparation::<0>`.
- Count part: `RetainedDiagnosticPart::ListCount` prints the decimal `ids.len()` (`"3"`).
- Total part: `RetainedDiagnosticPart::TotalCount` prints the decimal caller-given `total` (`"10"`).
- Joined part: `RetainedDiagnosticPart::ListJoined` prints the ids joined by `, ` (`"a, b, c"`); this part lifts the 4096-byte message bound.
- Cold form `"{} of {} target(s) skipped ({reason}): {}"`: `[ListCount,Text(" of "),TotalCount,Text(" target(s) skipped ("),Text(reason),Text("): "),ListJoined]`; the row's `target` is the id list (`.at(ids)`).
- Laws: `⚠️diagnostic/🧪️tests/📋️targets` with fixture `🧫️fixtures/🔣️.json` (oracle `format!`/`join`; counts 0,1,2,64,65,200; id lengths 0,1,2048,4096; one-short grants; cancel at every turn, long cases sampled; body 1,3,4096; multi-byte across a chunk border).
