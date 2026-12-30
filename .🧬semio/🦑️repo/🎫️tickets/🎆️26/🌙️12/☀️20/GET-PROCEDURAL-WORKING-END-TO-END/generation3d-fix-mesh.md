# 🔺️ Fixes: polygon, geometry and mesh kernel (audit findings 3, 4, 8, 9, 10, 11, 12)

All Rust below is **uncompiled and unrun** (no cargo allowed). Paths are relative to `🧰️framework/🔨️modules`.

## Verdict per finding (confirmed in code)

| # | Verdict | Evidence | Fix |
|---|---|---|---|
| 3 | confirmed, and wider than reported | `triangulate_polygon` fanned on zero normal/area/scale, guard overflow and stall. The stepped tessellation job (`🧊️3d/🥽️mesh/🧩️tessellation/⏱️normal`) had the same fan fallback. | `triangulate_polygon` returns `MeshResult`; only a collinear (area-free) polygon is fanned; self-intersection and stall are refused. The job checks collinearity on stall/degeneracy (new phases 13–15) and refuses otherwise. Ears now ignore vertices coincident with the ear's corners, in both. |
| 4 | confirmed | `find_closest_bridge` was nearest-pair without visibility. | Deleted. Holed faces go through the geometry triangulator (Eberly visibility bridge) via `mesh-engine::face_triangulation`. |
| 8 | partly | `TriMesh::welded/unwelded` filled missing normals with `[0,0,0]`: confirmed, now derived from adjacent triangles. No `Vec3::Z` fallback exists in my folders: that one is `📐️brep/💡️queries/🧩tessellation/🧊️face-meshing` l.45, **not mine, not fixed**. |
| 9 | confirmed, plus a second silent path | `triangulate` broke out with partial triangles, and force-clipped non-ears on stall. | `Triangulation` gained `refusal: Option<TriangulationRefusal>` (English and German). Inputs are validated (crossings, holes outside/overlapping, zero area) and the result's area is checked; a refusal means **no** triangles. Signature unchanged, so no outside caller breaks. Solid and roof builders return an empty mesh on refusal. |
| 10 | confirmed | `mesh_from_obj` fanned every n-gon. | Exact face triangulation; strictly convex faces keep the old fan; area-free faces are dropped; self-intersecting faces are an error. |
| 11 | confirmed | Both the job and the journal gesture stopped with `Ok`. | Both return `MeshRefusal::DecimationShortfall` (as `MeshKernelError::InvalidInput`), source unchanged. A Python replica of the candidate rules shows the cube fixtures (0.875, 0.75, 0.5) still reach their targets. |
| 12 | confirmed | Sync methods pass `\|_\| true`; the job's `finish_with_progress` was crate-private. | `MeshModelingJob::finish_with_progress(&mut self, …)` is public: every `*_job` is now a cancellable, progress-reporting sync path, and counts stay readable. Trait signatures unchanged. |

## Files changed

- `📐️geometry`: `🔺️triangulation/🦀️.rs` (+ `🧪️tests/🔬️unit`), `🕸️mesh/🦀️.rs` (+ tests), `🏠️roof/🦀️.rs`, `🧪️tests/🏙️aec-oracles/🟦️.ts`, fixtures `🔺️triangulation` (one case added), new `🚫️triangulation-refusals`, `🧭️derived-normals`.
- `🏗️mesh-engine`: new `🔺️face-triangulation/🦀️.rs` and fixture `🧪️tests/🧫️fixtures/🔺️face-triangulation`; `🦀️.rs`, `🚪️io/📝️text/🦀️.rs`, `📦️packages/🦀️rust/{Cargo.toml,📋️project.json}` (new dependency `semio-framework-geometry-solids`), `🧪️tests/🔬️obj/🦀️.rs`, `🧪️tests/🔬️unit/🟦️.ts`.
- `🧊️3d/🥽️mesh`: `📄️document/{🦀️.rs,🔺️polygon-triangulation,🕸️halfedge-mesh-operations,⏱️tessellation-job-and-obj-export}`, `🧩️tessellation/⏱️normal`, `🎨️surface`, `📝️journal/🏗️gestures/{🦀️.rs,🔳️subdivide,🪶️decimate}`, `🛠️modeling/{📉️bevel-and-decimate,🧵️modeling-job}`, `🧬️contract`, `🧪️tests/🔬️unit/🦀️.rs`, new `🧪️tests/🔬️polygon-kernel/🟦️.ts` and fixture `🧫️fixtures/🔺️polygon-kernel`.

## Needs outside my folders

1. `Cargo.lock` of every workspace containing `semio-framework-mesh-engine` needs the new edge (`repo dependencies lock`) before any `--locked` build.
2. `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/🥽️mesh/📇️registration/🦀️.rs` l.172, text is now wrong:

```diff
-            "decimate" => "Approximate mesh simplification by shortest-edge collapse with winding and manifold checks; may stop before the target ratio.",
+            "decimate" => "Approximate mesh simplification by shortest-edge collapse with winding and manifold checks; refuses a target ratio it cannot reach.",
```

3. German text for the two new refusals in `generation3d …/📐️geometry/🧱️mesh-support/🦀️.rs` (today the English detail is shown inside the German sentence). Insert before the generic `InvalidInput` arm; import `MeshRefusal` and `TriangulationRefusal` from `semio_framework_3d::mesh`:

```diff
+        MeshKernelError::InvalidInput(detail) if let Some((english, german)) = std::iter::once(MeshRefusal::DecimationShortfall.messages()).chain(TriangulationRefusal::ALL.into_iter().map(TriangulationRefusal::messages)).find(|(english, _)| english == detail) => WidgetFault::new(MESH_KERNEL, english, german),
```

   (Needs `if let` guards; on an older toolchain use a helper returning `Option` and `.is_some()`.) A stalled tessellation arrives as `Retained` and needs the same lookup on its detail.
4. BIM callers of `triangulate` (`🖌️render/🌡️envelope`, `💡️inferences/🌡️energy-envelope`, `🖼️view-linework/🏛️vertical`) compile unchanged but should surface `refusal` instead of drawing nothing. Holes crossing or overlapping an outline now yield nothing where they yielded wrong triangles.

## Open, noticed, not changed

- The **stepped** tessellation job still triangulates a self-intersecting polygon with non-zero area if clipping does not stall (an exact check needs an O(n²) phase that changes the pinned turn counts). `triangulate_polygon`, hole triangulation and OBJ import do refuse it.
- Decimation accepts a "pillow" collapse (two coincident opposite faces) in a multi-component mesh: the link condition is incomplete.
- `TriMesh::welded` still keeps the first normal at a merged position (documented).

## Tests

Run `20261222T140700504Z-21193-23v5k3` (local, via `one-local-run.py`, snapshot `sha256:9f068816ed51`), exit 0:

- `📐️geometry/🧪️tests/🏙️aec-oracles/🟦️.ts`: 35 pass, 0 fail
- `🏗️mesh-engine/🧪️tests/🔬️unit/🟦️.ts`: 4 pass, 0 fail
- `🧊️3d/🥽️mesh/🧪️tests/🔬️polygon-kernel/🟦️.ts`: 3 pass, 0 fail

One `repo fleet run test-file` attempt (`20261222T140103352Z-89202-vhud1r`) found no worker (`unavailable`) and ran no test. No Rust was compiled or run.

## Still needing a verdict

Rust test files: `📐️geometry/{🔺️triangulation,🕸️mesh,🏠️roof}/🧪️tests/🔬️unit/🦀️.rs`, `📐️geometry/🧪️tests/🏙️aec-oracles/🦀️.rs`, `🏗️mesh-engine/🧪️tests/{🔬️obj,🔬️unit}/🦀️.rs`, `🧊️3d/🥽️mesh/🧪️tests/{🔬️unit,🔬️modeling,🔬️jobs}/🦀️.rs`, `🧊️3d/🥽️mesh/🧪️tests/🔬️tessellation/**`, `🧊️3d/🥽️mesh/{🎨️surface,🔎️quality}/🧪️tests/🔬️unit/🦀️.rs`, `🧊️3d/🥽️mesh/📝️journal/🧪️tests/🔬️unit/🦀️.rs` (kernel/journal parity).

Cargo packages (build and test): `semio-framework-geometry-solids`, `semio-framework-geometry`, `semio-framework-mesh-engine` (tests `obj_codec`, `mesh_engine`), `semio-framework-3d-mesh-contract`, `semio-framework-3d-mesh-document`, the mesh surface, journal, modeling crates, `semio-framework-3d`, `semio-framework-3d-mesh-tests` (`mesh-api`, `mesh-modeling`, `mesh-jobs`, `mesh-surface`, `mesh-quality`). Dependents: the BIM plugin, lowpoly, flow brep extension, generation3d (mesh-repair decimate laws, triangulate widgets).

New Rust tests: `defective_ring_sets_are_refused_without_triangles`, `every_refusal_speaks_english_and_german`, `missing_normals_are_derived_from_the_adjacent_triangles`, `faces_are_triangulated_exactly_or_refused`, `obj_polygons_cover_exactly_their_outline`, `faces_tessellate_exactly_or_are_refused_by_job_and_triangulator`, `hole_bridges_stay_visible`, `decimation_that_cannot_reach_its_target_is_refused`, `retained_jobs_finish_with_cancellation_and_keep_their_counts`. The geometry unit and `aec-oracles` Rust tests read the extended triangulation fixture.
