# 202: point loops (kernel3d-production-gaps 2.3, 2.4, 2.5)

On top of stacks B+C+D. Unapplied; not in `apply-k.sh`. Apply with `patch -p1 -F0`. No Rust compiled or run; `rustfmt` (nightly-2026-07-20) parses the Rust files.

## Changed

| Row | Before | After |
|---|---|---|
| 2.3 | `make_polyline_wire` and faces from points refused doubled corners | Used once (`PointRun`), notice `curve.repeated-points-merged` with the count. New `make_polyline_wire_fit`. Rectangle and regular polygon still refuse a size too small to build. |
| 2.4 | Approximate refused a degree not below the control count and more controls than points, on both paths | Both paths lower them: `curve.spline-degree-reduced`, new `curve.spline-controls-reduced`. Fewer than 2 controls stays refused. The direct operator now forwards the notices. |
| 2.5 | Five or more points off their plane refused | Within `PLANE_SNAP`: flattened (as before). Farther: ear clipping along the loop's normal gives n-2 plane triangles sharing edges, published as one **shell**, notice `surface.face-triangulated`. Stepped (64 corners, ears or faces per unit). |

`make_planar_face_from_points` (one face only) still refuses a loop that needs triangles. `make_planar_face_from_points_fit` returns `PointsFace` and a list of adjustments.

Row 2.4 as written was partly out of date: retained interpolation already lowers the degree like the direct one, and retained refusals fall back to the direct operator (170). The divergence-free state is now covered by law rows.

## Tests

- `🔣️one-step-law.json` (+4 rows, direct = retained: notices, area or length, kind; the retained fit refuses more than eight samples under certified routes, so that case is not in this law) read by `📣️retained-notices.rs`; `📣️one-step-law.test.ts` (Three).
- Engine constructor fixture: three former refusals are now adjustments, two added; Rust law and Three oracle (triangle areas, projected cover, spline length).
- generation3d `originalApproximation`: two former refusals now have pinned answers (read by `📐️original-faces.rs` and its Three oracle).
- Run in Node with a small `bun:test` stand-in (no bun here): one-step law and the least-squares oracle pass; the constructor oracle passes except `flat helix clockwise over three turns`, which also fails without this patch.

## Open

- generation3d's own widget checks are unchanged and still refuse: doubled polyline or face corners, points off their plane, interpolate or approximate degree and count (`🧬️schema/💡️inferences/📐️geometry/〰️brep-curve`, `🏳️brep-surface`, their fixtures and `construction-support` oracle).
- A shell from 2.5 is not a face: operators that take one face (extrude, offset) refuse it.
- A warped loop whose vector area is zero (possible for a symmetric figure eight in space) is still `surface.face-degenerate`.
- Ear clipping forces a corner when a loop crosses itself in projection; the triangles may then overlap.
