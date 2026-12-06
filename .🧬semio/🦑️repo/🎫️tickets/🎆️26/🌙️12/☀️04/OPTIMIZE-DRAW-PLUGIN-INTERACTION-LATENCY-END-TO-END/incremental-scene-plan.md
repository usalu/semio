# Incremental Scene Plan (2026-12-04)

Paths under `S` = `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene`.

## What the document model offers (checked)
- No per-layer revision, no touched-layer record reaches the mounted job. `reconcile` receives only a `SnapshotRead` of the new revision; the previous snapshot is returned to its registry when its job retires.
- `PagedList` is an owned `Vec<Page>` tree: no `Arc` pages, no pointer identity, no structural sharing across revisions.
- Layer types derive `PartialEq`, so change detection is by value. The previous scene retains no source, so the previous revision is represented by per-root keys stored beside its visual.

## Design
1. **Keys** (`S/🔑️keys/🦀️.rs`). `SceneKeyScan` scans the new snapshot one root (or one 4096-sample asset chunk) per step, outside any funded effect, and produces `SceneKeys`: per root a `RootKey { id, geometry, style, layers, assets }`, the resolved Boolean operand edges between roots, one digest over all assets, and a refusal flag (duplicate identity, unresolved operand, depth, node or reference limit).
   - `geometry` digests everything that decides painted geometry and picking: structure, ids, visible, locked, `opacity > 0`, transforms, fill rule, fill presence, stroke width/cap/join/dash, path/shape/text/operand/trace/image sources. `style` digests colors, gradients, stroke color, opacity and blend. Names reach neither (they reach no plan field).
   - The digest streams exact bit patterns and `Debug` text of small enums into a 128-bit mixer, so a new model field is included automatically.
2. **Delta** (`scene_delta`). Compares the visible scene's keys with the new keys. The rebuilt set is every root whose key differs plus the closure over Boolean operand edges of both revisions (the resolved result of a Boolean depends on its operands). Refused (full rebuild as before): different root count or ids, changed assets, refused keys, an image or trace among the rebuilt roots, or a changed node count of a rebuilt root. Result: `SceneDelta { roots, geometry }`, `geometry` meaning some rebuilt root changed its geometry key.
3. **Restricted preparation** (`DocumentVectorJob::restrict`). The whole pipeline (plan nodes, segment copies, tracing, text shaping, Boolean resolution) runs over `SceneRootSubset`, an inline 1024-bit root mask over the real snapshot with no assets. `DrawingSceneSource::root_origin` keeps `source_path[0]` the real root index. No heap, no new owners, so every funded law still applies.
4. **Patch** (`PreparedScene::patch_roots`, `ScenePaintJob::patch_into`). The rebuilt nodes (and, only when `geometry`, their repainted regions from a normal `ScenePaintJob` over the small plan) are swapped in place into the complete previous scene. Validation precedes any swap: run lengths, kept-geometry equality (`same_geometry`), limits. Counts are recomputed from the replaced runs. The replaced nodes/regions stay in the candidate job and retire through the existing funded ladders (`ScenePlanCloseJob`, `ScenePaintRetirement`), so superseded-scene retirement is unchanged.
5. **Mounted** (`S/🧵️mounted/🦀️.rs`). New `State` fields: `scan`, `keys`, `delta`, `decided`, `staged`, `alias`. Order per candidate: scan, decide against the visible shell, then either the full pipeline as before or the restricted one. A style-only revision (`geometry == false`) stages the small plan and skips painting entirely. At publication the visible `PreparedScene` moves (O(1)) into the candidate, is patched, and the registry switches as before. Stamp, flatness and snapshot-authority checks are unchanged; a failed patch fails the candidate like `reuse-lost` (`drawing.geometry.patch-lost`).
6. **Pointer-down**. When every rebuilt root keeps its geometry key, `decide` sets `alias = new identity` on the visible state; `with_query` then reports the old scene `Ready` for the new revision (`source` = new identity) right after the scan, so a click no longer waits for any rebuild. Opacity crossing zero, visibility and locks are in the geometry key because picking reads them.

## Cost
- Style-only change: scan O(document) cheap CPU (hashing, no funded units), plan units O(changed root), paint units 0.
- Geometry change: plan and paint units O(changed roots plus their Boolean component).
- Documents with images or traces, structural changes (add, delete, reorder) and changed assets still rebuild fully; adding a root needs a funded vector growth and is the next step.

## Honest limits
- Change detection is not event-sourced (see the checked facts above); it is by value and scales with document size as a bounded scan (about 1 cpu unit per layer, per 64 asset samples). The test asserts that funded plan and paint units do not depend on the document size; the scan is not counted as funded work.
- Third-party validation of the digest is not available (no equivalent library); equivalence is validated against the full rebuild of the same revision.

## Tests
`S/🎨️paint/📋️prepare/🧪️tests/🩹️patch/🦀️.rs` with `✳️any/🧪️tests/🧫️fixtures/🎬️scene/🩹️patch/🔣️.json` (language-agnostic cases: colour, opacity, blend, opacity to zero, geometry, visibility, lock, rename, unchanged, Boolean component). Each case on 1 and 200 layers: delta equals the expected roots and geometry flag, the patched scene equals a full rebuild (nodes, geometry, counts, flatness), patch units equal across both sizes and are far below the full rebuild of the large document.

## Verification status
- Full build of scene, paint and mounted compiled (log `🗑️generated/incremental-scene-plan-test-2.log`).
- Test binary run directly: `a_revision_that_changes_the_root_set_or_an_operand_component_is_planned_exactly` passed (patched scene equals full rebuild for a Boolean component, root-set change refused). The size test failed only because the shared fixture stock was exhausted while painting 200 layers ("Finite test stock cannot admit selected close"); the test now uses its own larger stock. The rerun (`🗑️generated/incremental-scene-plan-test-3.log`, `test -p semio-s-artifact-draw-drawing-scene-paint patch`) was still queued in `door.capacity`/cpu-picker when this report was written.
- All 15 mounted tests and `painted_scene_pairs_owned_plan_and_complete_indexed_cache` fail in this tree for reasons outside this change: the first panic is `store root retirement requires its borrowed producer` (framework `arc-custody` root factory) at store close, and a 16-byte unfunded release in the vector fixture's turn heap check. No baseline run was possible (no earlier test binary, no git baseline build), so whether they passed before is unverified; the failures sit in code this change does not touch. The mounted glue (scan, decide, alias, patch publication) is compiled but not yet exercised by a passing runtime test.
