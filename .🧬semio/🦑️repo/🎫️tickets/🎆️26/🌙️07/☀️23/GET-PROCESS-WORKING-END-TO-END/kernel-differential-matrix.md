# Boolean differential matrix (`boolean_differential_matrix_matches_manifold_oracle`)

## Result

| | baseline | it. 1 | it. 2 | it. 3 | it. 4 | it. 5 | iteration 6 (now) |
|---|---|---|---|---|---|---|---|
| failed cases | 118 of 258 | 69 | 46 | 34 | 20 | 10 | 0 |
| timeouts | 18 | 0 | 0 | 0 | 0 | 0 | 0 |
| matrix wall time | 676 s (dev) | 20 s | 20 s | 18 s | 26 s | 33 s | 42 s (opt-level 2, 4 threads) |

Suites on the final tree, all green: boolean lib 8 of 8 (the matrix, the repeated-subtraction oracle and three new laws included), boolean unit crate 23; the other crates (construction 20, curve 73, intersect 43, polynomial 18, representation 33, sweep 15, validation 30, analysis 24) are untouched by iteration 6 and stay as measured in iteration 5.

## What iteration 6 changed (the matrix is fully green: 258 of 258)

Each of the ten remaining cases was a root cause, none a tolerance:

- Tangential touches were imprints (`cylinder-box-tangent`, 3): a circle that merely touches a face edge is inside the trim closure over the chord `2·sqrt(2·tol/κ)` and produced an edge of that length (1.4e-3) the stitch could not seal. A clip run is now dropped when it fails the trim test at `tol / 8` at both its quarter points (a tangent touch is `tol / 4` away there, a run along or across a face is far inside that); a run split by the periodic seam is tested as one. The tangent LINE contact was already imprinted; the stitch's wedge pairing around it tied (cylinder and plane wedges lie in the same direction), so equal-direction wedges are ordered by the side their material turns to.
- Touches of a circle imprinted along one face's edge (`cylinder-box-stacked`, 3): `boundary_touch_parameters` returned nothing as soon as the circle ran along ANY boundary, so the circle inscribed in the box top (touching its four sides) reached the planar map with no node at the four contacts. A face whose boundary the circle runs along (two adjacent samples within tolerance) is now left out and the touches against the other face's boundary are kept. Their parameters are located by bisection on the sign change of the tangent turn instead of a golden-section search on the distance (which is flat to second order and pins them only to 1e-8, rotating the arc's tangent by that much against the edge it touches). A plane circle's p-curve is the exact conic over the circle's own parameter (`planar_conic_pcurve`), and the planar map orders halves that leave a node in the same direction by curvature (the one curving most to the left is the face on that side), so the circle's arcs and the edges tangent to them close the four corner faces and the disk.
- Shallow clip crossings (`sphere-cone-offset`, 3): the endpoint snap onto a trim boundary alternated projections, contracting by `cos²` of the crossing angle per step; the sphere's section and the cone's base circle cross at 14 degrees, eight steps left 6e-4 of error, the vertex missed the base circle by 1.6e-4 and the arc stopped short as a spur. The snap is now Gauss-Newton on the two curve parameters (quadratic).
- Apex loop through a negative chart direction (`cone-cylinder-stacked`, 1): the cone base circle re-fitted onto the cylinder's edge ran from `u = 0` to `-2π`, so the mass polygon's apex jump landed one period too far and the cone lateral integrated twice. A fitted full-period p-curve is lifted into the chart window `[0, 2π]` like every primitive's boundary.
- `boundary_vertex_at` now finds the vertex and the host edge in every loop of the face (a bore rim is an inner loop), which the wider touches reached (`repeated-subtraction` cone/cylinder drills).
- New laws (boolean lib): `a_plane_circle_has_an_exact_pcurve_over_its_own_parameter`, `a_circle_touching_a_line_is_located_to_the_last_digit`, `circles_crossing_at_a_shallow_angle_meet_to_rounding`. The matrix runner accepts a comma-separated `KB1_ONLY`.

## What iteration 5 changed

- Sphere-cylinder skew volume (0.22 percent): systematic cause found and fixed, not a tolerance. `coedge_sample_count` gave every NURBS edge a fixed 32 polygon points, but a traced intersection curve is a chain of hundreds of Bezier spans, so the boundary polygon of the exact mass integration cut corners. It is now two points per control (at least 32). `sphere-cylinder-skew-intersect` passes with the original 0.2 percent tolerance.
- Torus-cylinder tessellation: the test compared an inscribed mesh against the exact volume with a flat 3 percent. An inscribed mesh at chord deflection `d` can lose at most `d` of thickness over its area, so its volume differs by at most `d · area`; the bound is now `max(3 percent, d · area / volume)`, derived from the geometry and the deflection (a thin lens, area 17.7 for volume 1.14, loses 3.4 percent at d = 0.01).
- Non-manifold or coplanar overlap: `separate_contact_lumps` also sews coincident closed edges (two stacked equal cylinders left their shared circle as two edges); a face that touches a solid at a single point (the sphere resting on a box face) is no longer classified `OnBoundary` from one sample, several spread points vote; an imprint along a periodic seam is cut by the seam's carrier curve instead of an edge id that later splits retire; the planar map's pending pieces are re-pointed when an existing boundary edge is cut in two (`EdgeSplit`, from `attach_to_boundary` and from `boundary_vertex_at`), which cured the stale edge reference of `torus-box-quarter`, `prism-sphere-reflex-corner` and the cone-cylinder cases; a closed circle that touches a face boundary is split at its touch points on the boundary edge it runs along.
- Fixed: `cylinder-cylinder-stacked`, `sphere-box-touching-point`, `sphere-cylinder-skew`, `torus-cylinder-through-tube`, `torus-box-quarter`, `prism-sphere-reflex-corner`, `cone-cylinder-stacked`.

## Remaining

None in the matrix.

## Designs still open

1. Overlapping collinear imprint pieces: no remaining case needs it (the cone duplicates were the marching curves of a plane through the apex, now exact rulings); `split_crossing_pieces` already skips curves that run together, so a union-merge would go beside it if one appears.
2. Imprint along a face boundary that two operands share only partly (`cylinder-cylinder-parallel`, `-stacked`, `chord-flush-caps`): coplanar partial overlap of caps needs a dedicated planar overlay of the two coplanar faces (arrangement of both boundaries in the common plane) instead of relying on each pair's curve imprint.
5. Tessellation of trimmed spheres with several holes (`hexagon-sphere-bumps`): exact mass is right, so the fix belongs in the tessellator's treatment of sphere faces with many inner loops.

## Laws added (all iterations)

- boolean lib: `cone_lateral_trim_accepts_every_interior_point_down_to_the_apex`.
- intersect: `general_marching_traces_each_closed_loop_once_and_closes_it`, `plane_parallel_to_the_torus_axis_off_its_center_cuts_one_closed_oval`, `plane_through_the_cone_axis_cuts_two_rulings`.
- boolean lib: `traced_sphere_cylinder_curve_agrees_with_both_supports_and_pcurves` (2e-8), `revolved_tube_is_valid_and_has_the_analytic_volume_and_area`.
- curve: `bezier_chain_closest_parameter_matches_dense_sampling`.
- analysis (now wired, `--test analysis-queries`, repaired the stale `prism_boundary` import and its dev-dependency): `two_disjoint_lumps_in_one_shell_record_count_as_two_closed_shells_of_genus_zero`.
- the differential matrix with the `manifold-3d` oracle.

## Changed files

See `🗑️generated/rebuild-request-kernel2.txt`.
