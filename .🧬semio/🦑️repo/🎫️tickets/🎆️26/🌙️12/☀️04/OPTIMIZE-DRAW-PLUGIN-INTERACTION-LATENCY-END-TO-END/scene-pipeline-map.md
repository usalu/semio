# Scene Pipeline Map (2026-12-04)

Paths under `S` = `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene`.

## Claim status versus the November analysis
1. Still true: `S/🎨️paint/📋️prepare/🦀️.rs:139-140` calls `advance_reusing(source, 1, …)` per turn; each turn builds a new ledger and effect (`S/📋️prepare/🦀️.rs:133-165`, `advance_original_scene`). `DocumentVectorJob::advance_original` (`S/📋️prepare/🦀️.rs:461-466`) and `DocumentVectorPreparationJob` (`:533-538`) also step one unit per effect. Only `DocumentRasterJob::advance_original_batch` (`:622`) batches up to 64 units in one effect with `effect.nested_within` and the clock stride.
2. Stroke union: 4-then-16 union waves in `S/🎨️paint/🦀️.rs` ("merging", "unionBirth").
3. Partly stale: paint-key reuse exists (`S/🎨️paint/📋️prepare/🦀️.rs:36-51, 77-81, 120-154`; `S/🧵️mounted/🦀️.rs` `adopt`, `advance_original_reusing`). Color/opacity edits skip repainting paths. The plan (`DocumentVectorJob`) is still rebuilt in full every revision; `reuse_lookup` scans linearly.
4. Stale: `CANVAS_FLATNESS = 0.1/32` (`S/🧵️mounted/🦀️.rs:24`).

## Mounted lifecycle
`prepare` reserves a shell; `reconcile` runs per revision, cancels the superseded candidate and spawns an isolated job `semio.draw.mounted-vector`. `GeometryJob::advance` runs `DocumentVectorJob`, then `ScenePaintJob` reusing the visible shell, then publishes by swapping `visual`. `with_visual` lends the visible `PreparedScene`; `with_query` lends it with admission status (viewer, play-app, gesture owners, trace-pointer-job). `GeometryJob::advance` returns `Running(Some(work))` whenever work changed, so every guest step publishes a Preview payload through the relay.

## Derives
- `PreparedGeometry`: Debug, PartialEq (no Clone). `PaintedPathRegions`: Clone, Debug, PartialEq. `DocumentSceneNode`/`DocumentSceneContent`: Clone, Debug (no PartialEq). None derive Hash.
