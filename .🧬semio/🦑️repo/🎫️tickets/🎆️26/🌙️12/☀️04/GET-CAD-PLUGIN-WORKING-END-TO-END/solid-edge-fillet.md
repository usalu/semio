# Fillet and chamfer of solid edges: design (kernel-commits, 2026-12-22)

Design only. No Rust written, nothing built or run. Code was read on 2026-12-22; the numbers in section 6 come from a Python evaluation of the closed forms.

Paths: `B` = `🧰️framework/🔨️modules/🧊️3d/📐️brep`, `E` = the CAD editor `⚙️engine/🕹️interaction`.

## 1. What the kernel offers

| Piece | Where | State | Use here |
|---|---|---|---|
| Rolling-ball fillet, chamfer, variable fillet | `B/🛠️operations/🎨️blend` | exact analytic surgery, non-destructive, staged (`BlendJob`: one unit per patch, corner, trim, face, shell) | the base |
| Cylinder patch (plane/plane), torus or cone (plane/cylinder cap), sphere or triangle corner | `🩹️blend-patches`, `🔺️blend-corners` | convex only | extend to concave |
| Operations and handles | `BrepOperation::FilletEdges/ChamferEdges`, `fillet_edges_sync` | resumable, cancellable | used as is |
| Offset surfaces and solids | `B/🛠️operations/↔️offset` | analytic for plane, cylinder, cone, sphere, torus | not needed for planar scope: the ball centre line has a closed form |
| Face splitting | `🔺️euler` (`split_face_by_chain`, `…_interior_chain`), `🔀️boolean/🧭️arrangement` | exact | not needed: faces are rebuilt, not split |
| Sewing | `B/🛠️operations/🧵️sew` | tolerance matching | not used: the surgery shares edges by construction; sewing would hide gaps |
| Ellipse curve, NURBS fit certified to 1e-8 | `📈️blend-pcurves`, `conic_end_trim` | exists for cone caps | mitres |

Limits today, each a refusal in English only:
- only convex edges;
- a reached vertex must have exactly 3 edges, with 1 or all 3 selected (so the four top edges of a box are refused);
- faces with holes are refused (a wall with a window cannot be filleted);
- a sphere corner needs one face normal perpendicular to the other two;
- size check `amount < shortest adjacent edge`, which is neither necessary (four parallel edges of a long bar) nor sufficient (two fillets meeting on a narrow face).

There is a second path for flow (`native-registry/.../🧰️box-finish`) with its own constructors. It is not part of this design.

## 2. First scope

In: straight edges between two planar faces; convex and concave; one constant radius (chamfer: one distance) for all picked edges; faces with holes; at each 3-edge vertex:

| Selected there | Faces at the vertex | Result |
|---|---|---|
| 1 | any convex/concave mix | patch cut by the third face's plane (exists for convex) |
| 2 | equal dihedral angle on both edges (every right prism's top) | mitre along the exact ellipse of the two equal cylinders |
| 3 | all convex or all concave, one normal perpendicular to the other two | sphere octant (chamfer: triangle) |

Out, refused: mixed convex/concave with all 3 selected (needs a torus corner), vertices with more than 3 edges, curved edges, variable radius.

Next step: circular edges between a plane and a coaxial cylinder. Convex full circle exists (`cap_patch`, torus); add concave (boss on a plate, bottom of a hole) and arcs ending on planes.

## 3. Algorithm

For edge `e` with outward face normals `m0`, `m1`, unit edge direction `a`, radius `r`:

1. Sense: `s = sign((m0 × m1) · t0)`, `t0` = traversal of `e` on face 0. `s > 0` convex, `s < 0` concave.
2. Axis line: `p - s·r·(m0 + m1)/(1 + m0·m1)`. Setback in each face: `t = r·tan(θ/2)`, `θ` = angle between `m0` and `m1`. Flat (`θ < 1e-3`) is refused.
3. Patch: cylinder of radius `r` about the axis between the two tangency rulings; `flipped` when concave. Chamfer: plane through the two lines at distance `d` in the faces.
4. Corners per the table. Mitre: ellipse in the plane bisecting the two axes; its cylinder p-curves are fitted and certified as for the cone conic.
5. Rebuild every touched face: outer and inner loops, selected edges replaced by tangency lines, third edges shortened, end curves spliced in.
6. Close the shell, then check: every edge used twice with opposite senses, loops counter-clockwise in (u, v), signed volume above zero.

**Largest radius, closed form.** On each face the trimmed polygon's edge lengths are linear in `r`: `L(r) = L - r·(k_start + k_end)`, with `k` from the setback angle at that end. `rMax` = the minimum of `L/(k_start + k_end)` over all face edges with a positive sum, and of the clearance between a moving tangency line and any hole or non-adjacent edge of that face. It is computed once per selection, shown live, and replaces the old adjacent-edge check.

## 4. Refusals

New typed `BlendRefusal` in the kernel, mapped to `E/🚫️refusal`, so the text is localized.

| Code | English | German |
|---|---|---|
| `no-edges` | pick at least one edge | wähle mindestens eine Kante |
| `edge-gone` | a picked edge is no longer part of the solid | eine gewählte Kante gehört nicht mehr zum Körper |
| `corner-size` (exists) | enter a radius or distance greater than zero | gib einen Radius oder Abstand größer als null ein |
| `radius-too-large` | the radius must be at most {max} | der Radius darf höchstens {max} sein |
| `edge-curved` | only straight edges can be rounded yet | bisher lassen sich nur gerade Kanten runden |
| `face-curved` | only edges between flat faces can be rounded yet | bisher lassen sich nur Kanten zwischen ebenen Flächen runden |
| `faces-flat` | the two faces of this edge are level with each other | die beiden Flächen dieser Kante liegen in einer Ebene |
| `corner-mixed` | a corner with inward and outward edges cannot be rounded yet | eine Ecke mit inneren und äußeren Kanten lässt sich noch nicht runden |
| `corner-unequal` | these two edges meet at different angles: add the third edge or drop one | diese beiden Kanten treffen unter verschiedenen Winkeln zusammen: nimm die dritte Kante dazu oder eine weg |
| `corner-skewed` | this corner is too skewed to round all three edges | diese Ecke ist zu schief, um alle drei Kanten zu runden |
| `corner-crowded` | more than three edges meet at a corner | in einer Ecke treffen mehr als drei Kanten zusammen |

A refusal names the offending edge so the preview can mark it.

## 5. Resumable steps (at most 2 ms)

One plan unit each: extract the solid; build the adjacency maps (edge to faces, vertex to edges, replacing the O(vertices × faces) `vertex_star` scan); classify one edge; `rMax` of one face; then the existing units (patch, corner, trim, vertex, carried edge, seam, face, patch face, corner face); validate one face; commit. A fitted mitre p-curve is one unit per cylinder. A slice runs units until 2000 µs have passed, checking the clock between units. Faces with very many holes are split into one unit per loop. Cancel drops the job; the input solid is never touched.

Preview follows `interaction-result-previews.md`: action `solid.fillet` / `solid.chamfer` with `plan(request) -> ResultJob`, one short latest-wins command per slice, last result drawn stale, commit applies the cached outcome, one undo step. Measured rows: `volume`, `volumeChange` (signed), `parts` = 1, `maxRadius`, `edges` (count). `maxRadius` is set even when the current radius is refused.

Persistence: the result is computed exact topology (like a boolean); the object keeps id, placement and attributes. Its box extent must be recomputed, and reload, mirror and STEP export must keep the cylinders and spheres (test: encode, decode, measure).

## 6. Test values

Box `a, b, c = 4, 3, 2`, `r = 0.5`; `A = r²(1 - π/4)`, `cm = r(10 - 3π)/(12 - 3π)` (centroid of the removed corner section).

| Case | Volume | Area |
|---|---|---|
| one edge of length `a`: `abc - A·a` | 23.785398 | 51.034292 |
| four vertical edges: `abc - 4A·c` | 23.570796 | 49.853982 |
| four top edges, mitred: `abc - A·2(a+b) + 8A·cm` | 23.296829 | 48.853982 |
| twelve edges, `x,y,z` = sizes minus `2r`: `xyz + 2r(xy+xz+yz) + πr²(x+y+z) + 4πr³/3` | 22.235988 | 43.991149 |
| concave: L prism `(0,0)(4,0)(4,2)(2,2)(2,4)(0,4)`, height 1, inner edge: `12 + A·1` | 12.053650 | 39.892699 |

Twelve-edge area: `2(xy+xz+yz) + 2πr(x+y+z) + 4πr²`. The same law reproduces the existing 2 m fixture (7.804696, 21.894513).

Chamfer: one edge `abc - d²a/2`; four vertical `abc - 2d²c`.

Each case also asserts: signed volume, face counts, closed oriented shell, every blend surface of the expected kind and radius, tangency (patch normal equals face normal on the tangency line), and the same after encode/decode.

**OpenCASCADE comparison** (`cadquery-ocp`, test only; `BRepFilletAPI_MakeFillet` / `MakeChamfer`, `GProp`): the five cases above; a non-square prism with 60° and 120° walls, one and three edges; a box with a through hole in a filleted face; a concave step with two edges meeting; radius at `rMax - 1e-3` (both succeed) and `rMax + 1e-3` (ours refuses). Compare volume and area to 1e-6 relative, face count where both kernels split alike.

## 7. Interaction

Tools `solid.filletEdges` and `solid.chamferEdges`, beside the curve tools `edit.fillet` / `edit.chamfer`, one commit action each.

1. `edges`: click toggles an edge; selecting a face adds its boundary; `Tab` extends to the tangent chain (edges continuing with the same tangent through a vertex: collinear runs now, lines and arcs later). Hover marks the edge. `f` or Enter continues.
2. `size`: typed radius, or drag from the edge. The row shows "Largest radius 0.50" / "Größter Radius 0.50" from `maxRadius`; a larger value turns the edge and row to `error` and keeps the last valid preview. `f` commits, `u` returns, `x` cancels.

Parameters: `edges: [{object, point}]`, `radius` or `distance`. `point` is the edge midpoint in the object frame; the action resolves it to the one edge within 1e-6 and refuses `edge-gone` otherwise. This survives reload, where kernel edge ids are not promised. All picked edges must belong to one solid (several solids: one result each, later).

## 8. Order of work

| # | Step | Owner |
|---|---|---|
| 1 | schema, fixtures, OpenCASCADE oracle | oracle |
| 2 | typed refusals, adjacency maps, `rMax` | kernel-commits |
| 3 | concave, holes, mitres | kernel-commits |
| 4 | `solid.fillet` / `solid.chamfer` jobs, edge resolution | kernel-commits |
| 5 | solid edge picking and marking, result preview | core-rust |
| 6 | two tool assets, EN/DE | shape-edit |

## 9. Unverified

- Whether the CAD viewport picks edges of computed solids today: `ModelEntityKind::Edge` and `SpatialPickKind` exist; a path from a picked mesh polyline to a kernel edge was not read. This gates step 5.
- Whether `validate_body` accepts a flipped cylinder patch and fitted ellipse p-curves unchanged.
- Kernel unit times; "sub-millisecond" for a 12-edge box is the module's own statement.
