# Interactions gaps

## 1. brepjs/OCCT oracle extended (RUN, 41 of 41 pass, one vitest worker)
Command (log `🗑️generated/gaps-brep-3.log`): `vitest run --config 🧪️tests/🎚️config/🟦️.ts --maxWorkers=1 --no-file-parallelism <brepjs suite>` from `✏️s/🧑‍💻dev/📐️cad`.
Same fixture `🧾️interaction-commits/🔣️.json`. New tests in `✏️s/🧑‍💻dev/📐️cad/🧪️tests/🔮️spatial-kernel/🧱️brepjs/🧪️tests/🧪️semio-tech-cad-js-brepjs/🧾️interaction-commits/🟦️.ts`:
- fillet, chamfer: the 2D corner is expressed as a vertical edge of an extruded 4x5 prism (OCCT fillet/chamfer, r=2). Path length equals fixture 5+pi (2e-3) and 5+2*sqrt2; swept area equals 20-r^2(1-pi/4) and 20-2.
- split of a box: OCCT's WASM has no `BRepAlgoAPI_Splitter` (`split` returns SPLIT_FAILED), so it is two intersections with half spaces: 2 solids, V=8, z-bounds 0..2, cut at z=1.
- split and trim of a polyline: crossing found by OCCT `section` of a lifted ruled sheet, pieces measured with `measureDistance`. 3 bars, L=7, trim keeps 2 bars, L=5, bounds from x=2.
- join: 3 edges in one wire, L=6, bounds 2x2. explode: 2 bars L=7; box has 6 faces, area 6.
- anchor: hit point has distance 0 to the host box, marker box has the fixture extent and centre. This only checks consistency.
- sweep2: `guidedSweep(profile, railA, [railB])`, V=5, size 1x1x5.
No disagreement with the product, so nothing needed a product fix. The facade `✏️s/🔌️plugins/📐️cad/⚙️engine/🧱️brepjs/🟦️.ts` and its public entry gained `chamfer`, `fillet`, `guidedSweep`, `section`.
Honest limits: split/trim of curves and the anchor are only partially independent (OCCT supplies the crossing and distances, not the piece topology).

## 2. Kernel `volume` of a lofted solid (fix written, NOT compiled, NOT run)
Root cause (read, not measured):
- Loft side faces are `Surface::Nurbs` (`🛠️operations/➡️sweep/🥞️loft/🦀️.rs` `lateral`, lines ~103-170) with NURBS edge curves and straight UV pcurves.
- `loop_volume_moments` and `loop_area` (`💡️queries/📏mass-properties/🔁️loop-areas-and-volume-moments/🦀️.rs`) called `loop_uv_polygon` (coarse_pcurves=false). `coedge_sample_count` (`🗺️uv-polygons/🦀️.rs`) then returns 32 samples per NURBS coedge: about 125 collinear vertices per face. Ear clipping makes many sliver triangles.
- `loop_moments` (`🧮️moment-quadrature-and-triangulation/🦀️.rs`) refines until all 14 moment components meet the budget. The inertia components are degree 8 on a bilinear patch, so each sliver is quartered up to `ADAPTIVE_MAX_DEPTH` 6 (up to 4^6 leaves, 30 NURBS derivative evaluations each) although volume alone is exact with the degree-4 rule. The engine test comment `⚙️engine/🧪️tests/⏱️operation-jobs/🦀️.rs:220` already says exact integration costs seconds per solid in debug.
Fix: new `loop_moments_of(.., wanted)` (unwanted components get an infinite budget); volume asks `[VOL]`, centre of mass `[VOL,MX,MY,MZ]`, area `[AREA]`; both use `loop_uv_polygon_with(.., true)` (3 samples per straight pcurve). Other callers keep `loop_moments` (all 14).
Test: `🛠️operations/➡️sweep/🧪️tests/🔬️unit/🦀️.rs` `loft_of_unequal_squares_measures_its_prismatoid_volume_within_a_time_budget` (4x4 at z=0 to offset 2x2 at z=3, V=28 within 1e-6, under 5 s).
Commands sent to lane A owner aa7a78b702f44b378:
- `cargo test -j 3 -p semio-framework-3d-brep-sweep --lib loft_of_unequal_squares_measures_its_prismatoid_volume_within_a_time_budget`
- `cargo test -j 3 -p semio-framework-3d-brep-sweep --lib`
- `cargo test -j 3 -p semio-framework-3d-brep-queries --lib`
Open: the cause is by reading; if the test is still slow, profile `face_moments`. After green, drop `volumeBy: mesh` from the loft/sweep fixture cases.

## 3. Split/trim of derived solids: implemented through the kernel boolean (NOT compiled, NOT run in Rust)
Coordinator's smaller route taken. Evaluation before the change: kernel `Brep::split` (`SplitJob`, `🛠️operations/🔀️boolean/⏱️jobs/🦀️.rs:116-230`) sorts tessellation triangles by centroid, never clips and builds no cap, then falls back to a convex hull (:172-176): wrong for non-convex or curved solids. The certified path (`⚙️engine/🧠️native-registry/🧊️solid-publication/🦀️.rs:270-277`, `✂️plane-split/🦀️.rs:38-43`) accepts only box/cylinder/cone because derived solids carry no `SolidProvenance`. The boolean engine (`boolean_solid`, `intersect_surface_surface` with `general_marching` for plane x NURBS, imprint/classify) takes any solid operand.
Change (interaction `🔀️solids/🦀️.rs`): `cut_solids` now intersects the piece with two slabs from `half_space` (convex hull of 8 corners via `convex_hull_sync`, one face exactly in the plane, extent 2x the piece diagonal plus distance to the plane). Trim keeps one side as before. A kernel refusal comes back as the kernel's own typed message (`error.to_string()`). `kernel.split` is no longer used by the interaction.
Fixture: 5 new `edit.split`/`edit.trim` cases with a new optional `prelude` (interactions that build the operand first; harness `🧪️tests/🧾️commits/🦀️.rs` `drive`/`run_case`): split of a boolean union (V=15), of an extrusion (V=24), of a loft (V=28, volumeBy mesh); trim of the extrusion (V=18, bounds z 1..4) and of the loft (V=392/27, mesh). Python oracle `🐍️.py` updated (`--check` passes, 68 cases). OCCT counterpart (brepjs, same fixture, half-space intersections): 42 of 42 vitest pass, so OCCT's booleans handle all three operand kinds. OCCT bounds of the loft pieces are loose (bspline bounding box), so the loft cases compare volumes only.
Open (needs lane A): whether the framework boolean accepts loft NURBS faces against a planar slab. If it refuses, `every_interaction_commits_the_result_its_fixture_declares` fails on the loft cases with the kernel reason; that reason is then the documented answer and the next fix is in `⏳️resumable-boolean-job`/`✂️scoping-and-clip-curves`. Commands sent to aa7a78b702f44b378: `cargo test -j 3 -p semio-s-artifact-cad-cad-interaction --lib every_interaction_commits_the_result_its_fixture_declares` and the oracle `--check`.
The certified path (session/flow `plan_plane_split`) is unchanged and still box/cylinder/cone only.

## Files changed
- `✏️s/🔌️plugins/📐️cad/⚙️engine/🧱️brepjs/🟦️.ts` and `✏️s/🔌️plugins/📐️cad/⚙️engine/📦️packages/🟦️typescript/🧱️brepjs/🟦️.ts` (4 added exports)
- brepjs interaction-commits test (`🧾️interaction-commits/🟦️.ts`)
- interaction: `🔀️solids/🦀️.rs`, `🧪️tests/🧾️commits/🦀️.rs`, fixture `🔣️.json`, oracle `🐍️.py`
- kernel: `🧮️moment-quadrature-and-triangulation/🦀️.rs`, `🔁️loop-areas-and-volume-moments/🦀️.rs`, mass-properties `🦀️.rs` (import), sweep unit tests `🦀️.rs`
