# s3d-brush report

Status: implemented, NOT yet test-verified. The precompute lib does not compile because of another lane's in-progress change in the fill crate (`🪣️fill/⏯️fill-run/🦀️.rs:439`: `labels.index_base(&self.builder.base.objects)` passes a `FixedOwnerVec`; `.as_slice()` fails at const-eval "multi-sub-page owner has no contiguous slice"). I tried and reverted that one-line fix. Re-run: `LANE=perf bash T/native-tests.sh <log> 3000 --manifest-path <precompute>/📦️packages/🦀️rust/Cargo.toml --lib`.

| Item | Before | After |
|---|---|---|
| 2 vortex lookup | O(N*V) scan + String alloc per vortex | `VortexTargetIndex` hash probe on borrowed &str, O(1); rebuilt only on layout change (add/remove/reorder/vortex-id change) |
| 3 clones | kind_catalogs and results deep-cloned per target/readout | catalogs borrowed via Arc scene + shared empty; cache holds `Arc<BrushCollisionFreeResult>`; `brush_candidates` returns Arc; prior taken with try_unwrap |
| 4 sync | deep compare, then between() with two HashMaps | one compare in `between` (index-aligned pairwise, maps only on reorder/add/remove), `is_unchanged` early return, `set_scene_shared` Arc::ptr_eq fast path |
| 5 weights | scene cloned twice, all results dropped | scene edited in place via make_mut (no clone), results dropped only if a weight sign class changes or a joint key appears/disappears (`brush_weights_change_candidates`, in brush crate) |
| 10 dedupe | O(free) any() per push | HashSet of borrowed keys |
| 14 cache | unbounded | evicts vanished targets once len > vortex count + 64 |
| 15 reupload | any + sort | binary_search insert/remove |

Caveat: SceneConfig.kind_catalogs is a schema type (not Arc), so sharing is at scene level. Joint-weight sign analysis ignores float underflow of products.

Tests added (precompute `🧪️tests/🔬️unit/🦀️.rs`, region CostLaws): vortex index (2000x4 resolves, builds counter), per-object invalidation + free equal sync, weight in-place/no-clone + sign flip, Arc-shared readouts, cache bound, sorted reupload set.
Changed existing tests: Arc type in two `brush_candidates` annotations.
