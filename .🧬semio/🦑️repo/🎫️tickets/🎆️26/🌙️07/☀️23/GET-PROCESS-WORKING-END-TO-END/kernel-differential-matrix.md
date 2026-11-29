# Boolean differential matrix (`boolean_differential_matrix_matches_manifold_oracle`)

## Result

| | baseline (`fb-k8`) | iteration 1 | iteration 2 | iteration 3 (now) |
|---|---|---|---|---|
| failed cases | 118 of 258 | 69 | 46 | 34 |
| timeouts | 18 | 0 | 0 | 0 |
| matrix wall time | 676 s (dev profile) | 20 s | 20 s | 18 s (opt-level 2) |

Runner: `kernel2-run.sh` and `kernel2-daemon.sh` (one capacity grant, jobs dropped into `🗑️generated/k2-queue/*.job`). Separate target dir, `CARGO_PROFILE_DEV_OPT_LEVEL=2`, `-j 2`, from the `🧰️framework` workspace root.

Suites on the final tree, all green apart from the matrix: boolean unit crate 22, construction 20, curve 73, intersect 43, sweep 15, validation 30 (compiles again, see below), analysis `analysis-queries` 24, boolean lib laws 3 of 4. `semio-framework-3d-brep-representation` lib tests do not compile: its arena tests call `owner.step(effect)` while `♻️retirement/🎮️controlled/🦀️.rs` (modified at 13:01 on 29 Nov by another worker) now takes `step(body, effect)`; that is in-flight work outside this ticket and was left alone.

## The `observe_tessellation_system` break

Cause: 19 test files imported `semio_os_store_test_support::observe_tessellation_system`, a function that exists only in `semio_framework_3d_testing_support` (`🧊️3d/🧪️tests/🧰️support`); the store crate never had it (git history confirms). The files were untouched for three days (mtime 26 Nov 17:28), so not in-flight work. Fixed at the root: all 19 imports now name `semio_framework_3d_testing_support`, and the two packages that lacked the dev-dependency (the 3d crate and the brep engine tests) gained it. Verified: the validation lib tests compile and pass (30). The mesh tessellation tests live in the large `semio-framework-3d` crate, which compiled in the same run.

## Per class (baseline, now)

| Class | baseline | now | Iteration 3 change |
|---|---|---|---|
| Timeouts, closed loops, shell count, cone classification, same-parameter, missing p-curve | 18, 12, 7, 24, 5, 2 | 0 | (iterations 1 and 2) |
| Revolved family | 16 | 3 (`revolved-cones-box-half`) + 3 (`revolved-cones-sphere`) | `outer_boundary_curves` now includes hole loops, so a clip endpoint snaps onto the inner circle of an annulus (the clip had stopped 0.0165 short on the 16-gon hole polygon, so the planar annuli were never split); `revolved-box-half` and `revolved-box-slot` pass |
| Non-manifold, unclosed, partial coplanar overlap | 28 | 14 | `loops_coincide` compared only vertex positions, so the crescent and the lens beside it (same two corners) were declared coincident; it now compares start vertices and edge midpoints both ways. `boundary_subedge` now picks, among edges spanning two endpoints, the one through the imprint's midpoint, and a run along a boundary is split at the boundary vertices it passes (a closed circle with its seam vertex inside the run had no single edge to reuse). Pcurves on a reused edge are refit when they do not land on the edge at the same fractional parameter. `cylinder-cylinder-parallel` and `cylinder-box-chord-flush-caps` pass |
| Cone through apex | 3 | 3 (different error) | `plane_cone_through_apex`: a plane through the apex and steeper than the cone cuts two exact rulings (law `plane_through_the_cone_axis_cuts_two_rulings`); the boolean then stops at `a traced boundary does not close` because the clip's trim test flips a few hundredths short of the apex, which the new `snap_runs_to_vertices` only partly repairs |
| Other classes | unchanged | unchanged | inner boundary in no region 9, missing entity 3, tessellation 3, volume 2 |

Remaining 34 (ids without fuse/cut/intersect): inner boundary in no region: cylinder-box-tangent, cylinder-cylinder-cross-equal, revolved-cones-sphere; missing entity: cylinder-box-stacked; non-manifold, unclosed or empty-expected: cylinder-cylinder-stacked, prism-sphere-reflex-corner, revolved-cones-box-half, sphere-box-touching-point, sphere-cone-offset, torus-box-quarter; planar-map closure: cone-box-half-through-apex; tessellation: hexagon-sphere-bumps, torus-cylinder-through-tube; volume: cone-cylinder-stacked, sphere-cylinder-skew.

## Designs still open

1. Overlapping collinear imprint pieces: before `split_face`, merge pending pieces of one face that lie on the same carrier with overlapping parameter ranges into their union (and split both at the union's ends), so the planar map sees each stretch once.
2. Imprint along a face boundary that two operands share only partly (`cylinder-cylinder-parallel`, `-stacked`, `chord-flush-caps`): coplanar partial overlap of caps needs a dedicated planar overlay of the two coplanar faces (arrangement of both boundaries in the common plane) instead of relying on each pair's curve imprint.
3. Steinmetz and tangent crossings (`cross-equal`, `cylinder-box-tangent`, `revolved-cones-sphere`): split both ellipses at their mutual crossings before imprint so every node has even valence; for tangent contacts keep the contact point as a vertex without a curve.
4. Stacked tangent (`cylinder-box-stacked`): a circle inscribed in a face touching its four edges at points; imprint the inscribed circle as a hole attached at the four contact vertices (split the circle there) rather than as a closed curve.
5. Tessellation of trimmed spheres with several holes (`hexagon-sphere-bumps`): exact mass is right, so the fix belongs in the tessellator's treatment of sphere faces with many inner loops.

## Laws added (all iterations)

- intersect: `general_marching_traces_each_closed_loop_once_and_closes_it`, `plane_parallel_to_the_torus_axis_off_its_center_cuts_one_closed_oval`, `plane_through_the_cone_axis_cuts_two_rulings`.
- boolean lib: `traced_sphere_cylinder_curve_agrees_with_both_supports_and_pcurves` (2e-8), `revolved_tube_is_valid_and_has_the_analytic_volume_and_area`.
- curve: `bezier_chain_closest_parameter_matches_dense_sampling`.
- analysis (now wired, `--test analysis-queries`, repaired the stale `prism_boundary` import and its dev-dependency): `two_disjoint_lumps_in_one_shell_record_count_as_two_closed_shells_of_genus_zero`.
- the differential matrix with the `manifold-3d` oracle.

## Changed files

See `🗑️generated/rebuild-request-kernel2.txt`.
