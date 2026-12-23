# Kernel commits (C1 to C6, solid for V1, exact curves, sweeps and network)

Nothing in the CAD engine has been compiled or run here (agents run no cargo); the coordinator builds.

## Engine
| Commit | Behaviour | Persists as |
|---|---|---|
| `transform.copy` | n-th copy at n times `spacing` (default `to - from`); `count` 1..256, default 1; one tool request | placement copies sharing topology |
| `transform.rotate` | turns about `center`; `keepOriginal` adds copies | relative turn plus one drag per target |
| `transform.mirror` | reflection in the vertical plane through `start`, `end` | parametric object re-placed; authored topology mirrored as new exact topology |
| `transform.scale1d`, `scale3d` | about `origin`; `axis` any unit vector | per-axis factors when the axis is an own axis of every target, else exact sheared topology |
| `feature.extrudeWireToSolid`, `offsetFaces` | `bothSides` reaches `distance` each way | derived topology |
| `surface.loft` | `sections` records; `ruled` false or absent is smooth; `closed` is a ring without caps | derived topology |
| `surface.sweep1`, `sweep2` | one rail record each, exactly one section record sitting at an end of `rail`/`railA` | derived topology |
| `surface.network` | Coons patch over a closed ring of four or more curves | derived topology |
| curve tools, split, trim, join, explode, fillet, chamfer | exact lines, arcs, B-splines; one object per curve | wire topology (vertices and edges only), identity placement, extent is the box of the curve |
| `extrusion` (extrudeCrv) | exact open sheet per curve | derived topology |
| `rise` | sheared prism, also as an opening tool | derived topology; extent `[w, d, h + abs(rise)]` |

## Curves
- A circle or arc is one analytic circle edge; a line or polyline one line edge per segment; control-point and interpolated curves one B-spline edge.
- Control-point curve: given `degree` and control points, clamped uniform knots; closed is periodic and stores the control points followed by the first `degree` of them again (a reader drops that repeat to get the drawn points).
- Interpolation: degree `min(3, n - 1)`, centripetal parameters, periodic when closed; its control points are the solved ones, not the picked points.
- STEP writes wires as `EDGE_BASED_WIREFRAME_MODEL`; other solid export formats leave curves out.
- Editing a persisted spline by its control points is possible (degree, knots, controls, weights survive the pack); no tool does it yet.

## Slanted `transform.scale1d` axis (confirmed by construction, tests written, not run)
| Target | Result |
|---|---|
| box, cylinder, cut wall | exact sheared topology |
| curve | exact curve; a circle or arc becomes a rational B-spline of the ellipse |
| mesh without authored topology | refused `mesh-cannot-shear` (mirror: `mesh-cannot-mirror`) |

## Network record form (confirmed)
`surface.network` takes one record per picked curve in the short form `{id, edges:[id]}`; only `edges` is read. Geometry comes from the ids, a repeated id counts once. Exactly four curves must form a closed loop. With more, the four sharpest joints are the corners and the curves between two corners form one side; equally sharp fourth and fifth joints are refused `network-corners-ambiguous`.

## Kernel
- `CurvePiece` and `Brep::curve_wire_sync`, `wire_pieces_sync`, `spline_piece_sync`, `extrude_wire_sheet_sync`, `wire_edge_ids` (`⚙️engine/🧵️wire-topology`).
- `merge_representation` also returns free faces and free wires (a bare face can be mirrored).
- `control_point_curve_sync`, `smooth_curve_sync`, `loft_ring_sync`; `sweep::loft_ring`, `sweep::extrude_wire_sheet`; `curve_ops::periodic_parameters`.
- Fixed: non-uniform closed interpolation used the closing chord as the first parameter interval; a mirrored circle or ellipse kept a left-handed frame; a free arc scaled unevenly did not keep its edge range on the new curve's domain.
- Outside the brep module: stdio brep snapshot keeps the whole domain of a closed B-spline edge; STEP writes wires.

## Refusals (rows in `🚫️refusal`, English and German)
`select-to-transform`, `copy-count`, `invalid-spacing`, `invalid-flag`, `positive-factor`, `invalid-axis`, `invalid-direction`, `degree-range`, `curve-needs-points`, `repeated-point`, `loft-needs-closed-curves`, `closed-loft-needs-three`, `loft-sections-differ`, `slope-unsupported`, `corner-needs-straight-ends`, `not-a-wire-record`, `broken-curve`, `sweep-one-section`, `section-off-rail`, `network-needs-four-curves`, `curves-not-closed`, `network-corners-ambiguous`, `mesh-cannot-mirror`, `mesh-cannot-shear`.

## Later: previews for the `command.finish` edits (not started)
Each needs an action commit with targets and parameters, run by the same function as the commit on a throwaway kernel, so preview and result cannot differ.

| Edit | Kernel result | Computed when | Cost and cancellation |
|---|---|---|---|
| split, trim, join, explode, fillet and chamfer of curves | the exact runs of `〰️curves` | on every operand or size change, synchronously | microseconds to low milliseconds; no cancellation needed |
| extrudeCrv | `extrude_wire_sheet_sync` per curve, tessellated | on distance or direction change | cheap; coalesce pointer moves |
| booleans | staged boolean of the kernel, then tessellation | once when both operand sets are complete, never per pointer move | a resumable job with a step budget, progress and cancel; drop it when operands or document revision change |
| fillet and chamfer of solids | blend operation, then tessellation | on release of the radius drag or typed value; during the drag show only the picked edges and the radius | same resumable job |

Operand solids should be cached per object and document revision so that only the changed step is recomputed.

## Area of closed curves
`semio_framework_3d_brep_engine::enclosed_area(&[CurvePiece])`: Green's theorem over the exact pieces; lines and arcs in closed form, B-splines by 8-point Gauss-Legendre per knot span (exact for polynomial ones, 4 slices per span for rational ones). `None` for open, non-planar or empty loops. `exact_measures` uses it, so arc and spline loops now carry the `area` row. A self-crossing loop gives the net signed area.

## Sweeps
| Section and rail | Result |
|---|---|
| arcs, one straight rail square to their planes (sweep1) | exact |
| splines, one straight rail | exact; on a multi-segment or spline rail a station approximation |
| straight edges, full circle rail, section in a meridian plane clear of the axis (sweep1) | exact revolution only for one of the two section windings until the revolve fix below is applied |
| arcs on any other path or with a guide; splines along an open circular rail | refused `sweep-curved-section` |
| any other section on a full circle rail | refused `sweep-circle-rail` |
| any other closed rail, or a closed rail with sweep2 | refused `sweep-closed-rail` |
| open section | refused `face-needs-closed-curve` |

## Unverified
- Compilation of the CAD engine and every test written here.
- Closed-loft ring solid and mirrored cut wall through pack encode and decode (tests exist).
- TypeScript runtime and its tests belong to core-typescript.

## Revolve audit (by reading and `revolve-orientation-check.py`; no Rust edited, nothing built)
`R` = `📐️brep/🛠️operations/➡️sweep/🌀️revolve/🦀️.rs`. Torus and sphere parameters are `u` = turn angle, `v` = angle in the meridian plane.

### Circle and arc sections
| Case | Surface | Trim curves | Face orientation |
|---|---|---|---|
| axis not in the section plane | refused (R106-108), right | - | - |
| section plane turned about the axis | right: frame from the circle centre (R115-117) | as below | as below |
| circle frame aligned (`X` radial, `Y` = axis) | right | right | right |
| any other frame `X = cos(phi) radial + sin(phi) axis`, or clockwise (`s = -1`) | right | WRONG: `v = t` instead of `phi + s t` (R117, R150-154); off by up to two radii | full turn right (R296-312 is geometric) |
| partial angle, disc | right | as above | laterals right by luck (flag false = outward for a convex disc) |
| partial angle, concave arc in a composite profile | right | as above | WRONG: flag is constant false (R117, R267) |
| circle centred on the axis (sphere) | WRONG: `x` = circle frame `x`, may be the axis itself (R112-113); a whole circle covers the sphere twice | `v = t` leaves `[-pi/2, pi/2]` | - |
| axis through the circle | spindle accepted (R110-117), self-intersecting | - | - |

Model: `|surface(pcurve) - curve|` is 0 only for `phi = 0, s = +1`, else 1.41 to 2.0 on `r = 1`.

### Every partial angle, also straight profiles
1. R277 uses the START edge twice; the end coedge's edge is never used. The end cap's edges are used once, the start edges three times: the shell is not closed, and the far side of each lateral is meshed with start-profile points.
2. R240: the end cap is a rotated copy that is not toggled (the prism builder toggles its top), so it faces inward.
3. R232-233: the start cap is flipped from the chord to the end position; beyond half a turn the chord points backwards, so both caps invert. A frame origin on the axis gives a zero chord.
4. R74, R84, R103: cylinder flag from the curve direction alone, annulus and cone never flipped: wrong for half of all windings.
5. R175 (`true_circles` false): annulus rail trim curves run `base + angle -> base` while the rail runs forward.
6. R269-277: rails take `v_at(range.0)` and `range.1` by position, swapped for a reversed coedge.

### Full turn
- R291, R326-328: annulus flag from "radius grows along the curve", ignoring the winding. A clockwise rectangle gives both annuli inward: volume 5.236 instead of 15.708.
- R315: loop order from the slope instead of the face flag.
- R86-103: a line that does not meet the axis (skew) is classified as a cone; no check.

Signed face volumes in the model equal Pappus only for counter-clockwise profiles with the axis through the origin (the cap errors contribute nothing there). Offset axis, quarter turn: 12.42 instead of 3.93. `solid_volume` takes the absolute value, and the existing test asserts `> 0`.

### Who is affected
| User | What they get |
|---|---|
| flow `Revolve` node, procedural generation3d revolve, spatial-kernel `revolve` | partial angle: open shell (validation gate blocks the preview, a direct tessellation shows a torn mesh), wrong volume off-origin; full turn: wrong volume and inward faces for clockwise profiles; arc profiles: trim errors |
| CAD `surface.sweep1` along one arc or circle rail (and every `kernel.sweep` with such a path) | the same; full circle rail right only for one section winding |
| process3d blind rivet sleeve | right: lines only, full turn, counter-clockwise |
| torus primitive | not affected (own constructor) |

### Fix (apply when released)
1. `RevolveJob::new`: require a planar profile for full turns too; negative angle becomes `(-axis, -angle)`; require the axis in the profile plane (`|axis . z| <= 1e-6`, `|(axis_origin - frame.origin) . z| <= 1e-6`) and all edge samples on one side of it, else typed refusal. Store `face_normal = z * (flipped ? -1 : 1)` and `cap = flipped ^ (face_normal . (axis x (centroid - axis_origin)) > 0)`.
2. `setup_partial`: set the start face flag to `cap`; after `transform_face` set the end face flag to `!cap`.
3. `classify`, circle: `x_hat` = radial of the arc's middle point; `phi = atan2(X . axis, X . x_hat)`, `s = sign(Y . (-sin(phi) x_hat + cos(phi) axis))`, `phi -= TAU * round((phi + s * mid) / TAU)`, `v_at(t) = phi + s t`. Sphere uses the same `x_hat` and `v_at`. Line: require `((lo - axis_origin) x dir) . axis_perp = 0` (line and axis coplanar).
4. One geometric flag for every surface and both cases (the R296-312 test with `face_normal`): `F = surface.normal . (tangent * (forward ? 1 : -1) x face_normal) < 0`. Remove `flip` from `RevSurface` and `outward_annulus` as the face flag.
5. `lateral_pcurves(range, t_a, t_b, angle)`: rail `a` at `t_a = forward ? range.0 : range.1`, rail `b` at the other; annulus rail arcs always `(base, base + angle)`.
6. Partial circuit, `lead = !(forward ^ cap ^ F)`, `end_edge` = the end coedge's edge:
   - `lead != forward`: `[(edge, lead), (rail_a, true), (end_edge, !lead), (rail_b, false)]`, curves `[start, a, end, b]`
   - else: `[(edge, lead), (rail_b, true), (end_edge, !lead), (rail_a, false)]`, curves `[start, b, end, a]`
7. Full turn: `reversed = cap ^ F ^ !forward` (replaces R315); annulus loops stay, their face flag is `F`.

The model checks 3 and 6 for all windings and flags: every edge used twice in opposite sense (`forward != flipped`), every face loop counter-clockwise in `(u, v)`.

### Kernel tests (R = 3, r = 1; each asserts `validate_body` empty and `solid_signed_volume > 0`)
| Case | Volume | Area |
|---|---|---|
| full turn of a circle, `phi` in {0, pi/2, pi}, both directions | 59.217626407 | 118.435252813 |
| quarter turn of the disc | 14.804406602 | 35.891998510 (lateral 29.608813203) |
| three quarter turn | 44.413219805 | - |
| quarter turn, outer half disc (arc and line), both windings | 8.449400852 | - |
| quarter turn, inner half disc (concave side), both windings | 6.355005750 | - |
| rectangle `r 2..3, z 0..1`, both windings, angles 2pi, pi/2, -pi/2, 3pi/2, axis at origin and at (7,-4,2) | `15.707963268 * abs(angle) / 2pi` | `2 pi (r1+r2) h + 2 pi (r2^2 - r1^2)` = 62.831853072 at full turn |
| skew line, profile crossing the axis, axis outside the plane | refused | |

## The refused sweeps after a corrected revolve
| Refused today | Becomes exact | Needs |
|---|---|---|
| circle or arc section on an open or full circular rail, section in the meridian plane | yes: torus (sphere) | the fix above; CAD `sweepable` then accepts it |
| straight section on a circular rail, meridian plane | yes | the fix; CAD must also require the meridian plane on OPEN arc rails (today unchecked, silently wrong) |
| arc section on one straight rail that is not square to it | yes, without revolve | restate the arcs as rational B-splines before building the face (`extrude` handles spline edges) |
| section tilted out of the meridian plane, or spline/ellipse section, on a circular rail | no | a surface of revolution of a general profile (NURBS with matching trim curves, or a new `Surface` variant) |
| arcs on a multi-segment, spline or guided rail | no | station sweep is an approximation; exact needs per-segment sweeps with mitres, or a swept surface form |
| other closed rails | no new surface | the station sweep must close onto its first station |

Until the fix lands, CAD sweeps along arc and circle rails are not reliable; refusing them in `sweepable` is the safe interim (not done, no Rust edits during the compile round).

## Revolve fix applied (not built, not run)
Supersedes the "Fix (apply when released)" plan above; one difference: the face flag and the circuit are one function for full and partial turns, and a full turn gives each seam its own edge copy so the leftover profile face no longer makes edges non-manifold.

- `🌀️revolve/🦀️.rs` rewritten: profile must be planar, contain the axis and lie on one side of it; negative angles turn the other way; on-axis edges make no face and are shared by both caps; spindle, crossing and off-plane axis refused before anything changes.
- `revolve-orientation-check.py` section 6 ports the new formula and runs the fixture: 48 cases, 0 failures (edge senses, (u, v) winding, signed volume).
- Tests: `➡️sweep/🧪️tests/🧫️fixtures/revolve-closed-forms/🔣️.json` (48 cases), Rust law in `🔬️unit/🦀️.rs`, manifold-3d oracle `📍️revolve-closed-forms.test.ts`. All volume tests of extrude, loft and sweep now use the signed volume; the holed extrude test had a hole outside its profile and the helical test a profile off its plane, both rewritten.
- CAD `surface.sweep1`: straight and circular sections along circular rails in the meridian plane, arcs on slanted straight rails (restated with `CurvePiece::as_spline`).

### Expectations that change outside CAD
| Fixture | Change |
|---|---|
| procedural `brep-solid/🔣️.json` "revolve a profile that sweeps no volume" | kernel now refuses (axis not in the profile plane) before the `revolve-degenerate` check: brep-solid has to map it |
| procedural half turn and full turn | values already exact; results now match them |
| engine `operation-jobs/🔣️.json` `revolve-offset-face-half-turn` | exact volume 4.71238898, area 20.84955592 (updated); mesh volume and area need a run |
| flow `original-revolve.json` | counts and seam unchanged by reading |

## Mitred parts (not built, not run)
- Record, reader and corners: `PartBox.mitre` in `🖼️display/🦀️.rs` (core-rust). Solid: `prism` in `🏗️construct/🦀️.rs`, one builder for `rise` and `mitre` (plan trapezoid extruded by the height); object origin and extent are the bounding box, topology persists in the object's frame.
- `construct.hosted`: the mitred ends are read from the host's exact topology (upright faces oblique to its axes, spanning its depth, at an end). An opening whose local x range overlaps one is refused `opening-reaches-mitre`. Cylinder and sphere typologies refuse `mitre-unsupported`.
- Tests: closed 4 x 3 m run at all three justifications (11.52, 12.6, 13.68 m3), 45 and 120 degree turns, openings beside and inside a mitre.
- Fixed a wrong expectation in the sloped-part test: the persisted centre is in the object's frame.

## Shape-edit confirmations (not built, not run)
- `extrudeWire` used `direction` but refused the negative distance the tool writes when dragged the other way; now any non-zero distance, and a direction in the profile plane is refused `extrude-upright`.
- `extrudeCrv` used `context.direction`; a zero or malformed one fell back to +Z, now refused `invalid-direction`.
- Fillet and chamfer had their own default (half the shorter curve); removed, a missing or non-positive size is refused `corner-size`.
- Commit cases: flipped and slanted extrusions (volume, area, bounds), fillet and chamfer lengths.

## Revolve refusals outside CAD
- procedural `brep-solid`: a dry admission maps the kernel's off-plane and crossing-axis refusals to `revolve-degenerate` at `face` (not built).
- flow Revolve node: its graph path uses its own annular constructor and never reaches `RevolveJob`; the immediate `evaluate` path and `spatial-kernel` `revolve` pass kernel errors through like every other operation there. Unchanged.
- process3d blind rivet: a valid full turn.

## First test run (native13.4) kernel failures

- Ring sweep and closed mitred loft: `face_handle` used `planar_face_from_wire_sync`, which refuses boundaries that are not parallel to XY. Now `face_from_wire_sync`.
- Openings in mitred walls: the cutter's outside part is a frame 0.01 wide that neither the centroid nor a fixed UV grid hits. Scanline search added, with a boolean unit test.
- Volume -0: the commits test counted shell and face roots as solids. The kernel rightly gives an open shell no volume.
- Compaction stall: `Body::compact` is unbudgeted and now frees slots with `Store::free`. Open: `BodyCompactionJob` (engine retention) still uses the retirement ladder. The stalled cursor was not identified (grant copy 32, release 48, depth 2; a NURBS control net is the suspect).
- Fillet: 8.356 is right, the default radius is half the shorter selected curve (1.5). Oracle and fixture corrected. Chamfer had no default in its spec; added with the same rule.
- Cylinder selection volume: the test used `spatial.shape.primitive.cylinder`, which the shared measures fixture defines as a box.

## Budgeted compaction stall (root cause and fix)

- Cause: `BodyCompactionJob` quotes its demands at body 0 (copy 32, release 48, depth 2). `AuthoringWallet::run_settled` (and any invoked effect) widens the copy grant by the reply handoff, and the job passes the whole copy grant as body hint. At the wider body, `Collection` plans a cold slice of two or more rows (96+ release bytes) against 48 granted, so `ControlledRetirement` returns empty progress forever.
- Owner: a removed payload with a `Vec` of drop-owning rows longer than `COLD_ELEMENT_SCAN` (16), here `Surface::Nurbs` controls (rows of 2 `Pnt3`) or weights.
- Affected: only NURBS surfaces with more than 16 control rows (or more than 64 KiB in total), for example from sampled or smooth curves. Surfaces with 16 rows or fewer (sheared or scaled cylinders, 9 rows) release cold in one quoted step. Plain id lists (`Face.inners`, `Shell.faces`) use the truncation path, which also shrinks correctly. The same held for any controlled retirement, not only compaction.
- Fix: `ControlledCore::admitted_body` (value retirement frontier core). When the grant does not admit the demand at the caller's body hint, the turn uses the minimal quoted body. A larger copy grant can no longer make an admitted minimal quote insufficient.
- One path: `Body::compact` is restored to the retained driver (identical to HEAD); the direct sweep is gone.
- Test: `a_removed_nurbs_surface_compacts_under_exact_and_wide_copy_grants` (topology-compaction), 40 rows, exact grant and copy + 4096, every turn progresses, at most 1000 turns. Values in the reachability fixture under `compaction.nurbs`.
- Not run.

## Checks by reading behind the early stops

- Mitred walls (commits openings, richness fixture and hosted opening): all three failed on the same sliver face `face-36-0`, covered by the scanline search. Expected volumes 2.73 and 2.91 match 3.7*0.3*3 minus the opening. Refusal zones [0,0.3] and [3.7,4] match the accept and refuse rows. The opening from 0.3 puts a cutter face through the mitre's inner vertical edge; the boolean on that degeneracy is unverified.
- Closed loft: "bounds" panic came from the XY-only face builder. Bounds [-2.5,-2.5,0]..[2.5,2.5,1] and volume (25-9)*1 = 16 match the sections.

## Compaction stall with the core fallback parked

- `retirement-grant-fallback.patch` is parked; nothing of mine needs it to compile.
- The stall is closed inside the brep crate instead: `BodyCompactionJob` steps each owner with the body its demand was quoted at (`quoted_body` in `♻️compaction/🦀️.rs`), never the whole copy grant. Other controlled retirements still need the parked core change.

## Opening ending on the inner mitre edge (by reading)

- The cutter face x = 0.3 contains the host edge shared by the mitre face and the inner face. Both face pairs queue that edge on the cutter face; `split_face` had no removal of repeats, so it would draw the edge twice and could produce zero-area rings.
- Fix: `split_face` (arrangement crate) keeps one piece per edge and p-curve position.
- Test: `a_cutter_face_through_an_inner_mitre_edge_cuts_once` (boolean unit tests), both mitre ends, volumes 2.91.
- Not run. Unverified: that the trim clip returns the run lying on the host boundary for at least one of the two pairs (needed for the edge to reach the cutter face at all).

## Loft tessellation hang (mitred closed ruled loft)

Reproduced with a Python port of the old refinement: the frame's flat top grew past 3000 overlapping triangles (area 16.77 instead of 16), the creased outer wall past 2000.

Causes:
- The chordal criterion compared parametric midpoints, so a flat bilinear trapezoid "deviated" by half its twist. Boundary edges are never split, so it could not be met.
- Corner normals on a crease took the neighbouring side's normal (90 degrees, above the 1.4 rad limit).
- The insertion cavity ignored mesh adjacency and star shape, so triangles overlapped; each insertion also scanned and rebuilt the whole mesh, up to 20000 times.

Fix (`brep/💡️queries/🧩tessellation`): deviation along the surface normal; corner normals taken just inside the triangle; refinement on an adjacency mesh with a connected, star-shaped cavity (exactly two triangles per point); point budget `min(4 * boundary + 64 + area / deflection², 20000 - boundary)`, 8 passes; `TessellationReport::unconverged_faces`; repeated boundary samples are dropped.

Also fixed in `sweep/🥞️loft`: lateral pcurves used the edge range as `prange`, wrong for every range other than (0, 1) (arc profiles). Not run.

Tests: fixture `🧪️fixtures/🪴️refinement`, two tests in `🧪️tests/🔒️internal`. The algorithm port passes the fixture limits; the Rust is not compiled.

## Slanted cylinder volume 5 pi instead of 6 pi

Not the quadrature: the snapshot keeps a plane as origin and normal only, so the stretched (non-orthonormal) cap frames came back orthonormal under unchanged p-curves, and the caps decoded as unit disks (pi instead of 2 pi). The same loss affected a uniform scale of curved planar faces. `brep/🛠️operations/🔁️transform` now makes a mapped plane frame orthonormal and maps its p-curves (lines, conics with a parameter shift, NURBS) exactly. New unit test on the stretched cylinder caps. Not compiled.

By hand: det = factor, so 3 pi becomes 6 pi. Lateral surface gives two thirds (4 pi); the top cap gives height times area over 3, which is 2 pi for the ellipse and pi for the decoded unit disk: 5 pi. The unit test runs three directions and two factors.
