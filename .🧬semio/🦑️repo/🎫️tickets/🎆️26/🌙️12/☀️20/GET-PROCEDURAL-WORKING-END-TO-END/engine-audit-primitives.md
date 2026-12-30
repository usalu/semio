# 🔍️ Engine audit: brep primitives, curves, surfaces and sweeps (read-only)

Scope: the 30 registered operators of the primitives, curves, surfaces and sweeps group. Read-only; no builds, tests or git writes were run. Only code read is cited. Anything not read is marked **unverified**.

## Path abbreviations

- **ENG** = `🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/`
- **OPS** = `🧰️framework/🔨️modules/🧊️3d/📐️brep/🛠️operations/`
- **REP** = `🧰️framework/🔨️modules/🧊️3d/📐️brep/📸️representation/`
- **EXT** = `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/`
- **REG** = `EXT` + `🧾️register-operators/`
- **PRIM** = `ENG` + `🧱️primitive-and-curve-constructors/🦀️.rs` (cold kernel constructors, `*_sync`)
- **KIMPL** = `ENG` + `🔌️brep-kernel-implementation/🦀️.rs` (BrepKernel trait delegation)
- **JOBS-OP** = `ENG` + `⏱️operation-jobs/🦀️.rs` (planning arms, `run_single`, `cancel`)
- **RET** = `EXT` + `〰️analytic-curves/🦀️.rs` (retained/"original" dispatch, `GeometryOperation`)
- **NREG** = `ENG` + `🧠️native-registry/` (retained planners)
- **EXTPRIM** = `EXT` + `🔶️primitives-curves-surfaces-and-sweeps/🦀️.rs`

## Method

- Declared I/O taken from `REG` (`🧊️schemas-primitives-and-curves`, `🪡️surfaces-and-sweeps`).
- Two implementations exist per operator. `evaluate` uses the cold kernel (`KIMPL` → `PRIM`, `JOBS-OP`). `step_plan` uses the retained path (`RET` → `NREG`). Both are compared.
- Tests: the count is the number of files that reference the operator id, not a test count. No third-party oracle exists for any in-scope operator (checked: no oracle/OCCT/truck/nalgebra dependency in EXT or OPS tests; the only oracle hits are a mesh contract and an IO test, both out of scope).

## Operator table

| # | Operator (id) | Declared I/O | Cold `evaluate` | Retained `step_plan` | Degenerate / refusals | Tests (files referencing id) | Oracle | Verdict |
|---|---|---|---|---|---|---|---|---|
| 1 | `brep.prim3d.box` | width, depth, height → solid | `box_prim_sync` → `make_box` → `SolidPrimitive::validate` (`🧊️analytic-solids/🦀️.rs` 91–131) | `plan_solid_primitive` | zero/neg/NaN refused; absolute `1e-7` floor | 19 | none | OK, unit-dependent floor (F18) |
| 2 | `brep.prim3d.sphere` | radius → solid | same `validate` | same | refused if invalid | 6 | none | OK |
| 3 | `brep.prim3d.cylinder` | radius, height → solid | same | same | refused | 12 | none | OK |
| 4 | `brep.prim3d.cone` | radius, height → solid | same; angle guard `116–122` redundant | same | refused | 6 | none | OK |
| 5 | `brep.prim3d.torus` | major, minor → solid | same; requires `major > minor` | same | horn/spindle refused (explicit) | 4 | none | OK; full torus only |
| 6 | `brep.prim3d.convexHull` | points → solid | `ConvexHullJob` (`primitives/🦀️.rs` 747–753); <4 or coplanar refused | retained `ConvexHull` job | NaN not rejected; absolute `TOL=1e-10` (744), degeneracy `1e-12` (694, 711); doc promises soup fallback (256–258) not present (509) | 2 | none | wrong-result risk (F21) |
| 7 | `brep.curve.line` | start, end → curve | `line_curve_sync` (`PRIM` 32–34): **no length check**, zero-length accepted | `plan_analytic_curve` checks length ≤1e-9 (`〰️analytic-publication` ~157–176) | cold accepts degenerate | 7 | none | wrong-result cold (F6) |
| 8 | `brep.curve.circle` | center, normal, radius → curve | `circle_curve_sync` (`PRIM` 35–38): only frame check, **radius unchecked** | positive radius enforced | zero/neg radius accepted cold | 10 | none | wrong-result cold (F6) |
| 9 | `brep.curve.arc` | center, normal, radius, startAngle, endAngle → curve | `arc_curve_sync` (`PRIM` 39–45) via `analytic_arc_recipe` (`〰️analytic-publication/🦀️.rs` 140–146): radius>0, end>start | `plan_analytic_arc` (189) same recipe | reversed interval refused (not reversed); **no upper bound** on sweep angle (unverified) | 4 | none | OK; missing-useful (F24) |
| 10 | `brep.curve.ellipse` | center, normal, semiMajor, semiMinor → curve | `ellipse_curve_sync` (`PRIM` 46–49): **no positivity check** | positive enforced | negative axes accepted cold | 6 | none | wrong-result cold (F6) |
| 11 | `brep.curve.polyline` | points → wire | `polyline_wire_sync` (`PRIM` 50–57) closes on first==last; `make_polyline_wire` (`OPS/🧱️primitives/🦀️.rs` 519–536) **no zero-length/duplicate check** | `PolygonWireRecipe::Polyline` admit = true (`🛤️wire-recipe` 75) | duplicate points → zero-length edges silently | 5 | none | wrong-result (F20b) |
| 12 | `brep.curve.rectangle` | width, height → wire | `make_rectangle_wire` (`primitives` 540–544) `require_positive` | same check | refused | 4 | none | OK |
| 13 | `brep.curve.polygon` | radius, sides → wire | `sides as usize` (`EXTPRIM` 104): **fraction truncated silently** (3.7→3); `sides<3` refused (`primitives` 550) | `sides.fract()` check (RET 374) | silent truncation cold | 3 | none | wrong-result silent (F7) |
| 14 | `brep.curve.interpolate` | points, degree → curve | `interpolate_curve_sync` (`PRIM` 68–75): n<2 refused; `interpolate_curve` (`REP/➰️curve/✂️curve-ops` 630–644) **clamps degree silently** to n−1; duplicates unchecked (unverified) | `plan_interpolated_curve` → `CurveSplineBuild::interpolation` (validation unverified) | degree silently ignored | 3 | none | missing-promised (F5) |
| 15 | `brep.curve.approximate` | points, degree, controlPoints → curve | `approximate_curve_sync` (`PRIM` 76–84): **controlPoints silently clamped** to [2,n] (81); fit error `_err` discarded (82) | `plan_approximated_curve` → `CurveSplineBuild::approximation` (unverified) | silent clamp + discarded error | 3 | none | wrong-result silent (F4) |
| 16 | `brep.curve.helix` | origin, axis, radius, pitch, turns → **curve** | `helix_curve_sync` (`PRIM` 85–91) returns a **polyline wire** of 32 chords/turn (`🛤️wire-recipe` `segments = turns*32`, max 8) | `Helix` → `plan_polygon_wire` → `Wire(_, "curve")` (RET 362–365) | zero axis silently → Z (wire-recipe 24); turns=0 accepted → identical points (F3) | 3 | none | wrong-result / missing-promised (F2, F3) |
| 17 | `brep.surf.plane` | origin, normal → surface | `plane_surface_sync` (`PRIM` 92–95) | surface | zero normal refused (explicit) | 5 | none | OK |
| 18 | `brep.surf.planarFace` | points → face | `planar_face_from_points_sync` (`PRIM` 96–101) → `make_planar_face_from_points` (`primitives` 564–571): Newell normal only; **no planarity check**; `expect` in `make_planar_face_from_wire` (625) | retained counts vertices only (RET 592–598) | non-planar points accepted cold | 7 | none | wrong-result (F20) |
| 19 | `brep.surf.planarFaceWire` | wire → face | `planar_face_from_wire_sync` (`PRIM` 102–104) calls `boundary_face_sync(wire, **true**)`; `JOBS-OP` 40–41 refuses any plane not parallel to XY | `PlanarConicFace`: `xy_only = matches!(…PlanarConicFace)` (RET 601) | **any non-XY planar wire refused** on both paths | 4 | none | missing-promised (F1) |
| 20 | `brep.surf.nurbsGrid` | points (flat), rows, degreeU, degreeV → surface | `nurbs_surface_from_grid_sync` (`PRIM` 105–112); `points_to_grid` (`OPREG` 146–155) explicit errors for rows=0 / non-divisible; `rows as usize` truncates (EXTPRIM 205) | same | degrees validated only by `interpolate_surface_grid` returning None (unverified) | 3 | none | OK |
| 21 | `brep.surf.coons` | 4 boundary polylines → surface | `coons_patch_sync` (`PRIM` 113–130): exactly 4 curves, ≥2 pts; degree=min(n−1,3); corner tolerance **hard-coded 1e-6** (128) | `source.len()!=5` (RET ~`nested_boundary_list`) | incompatible parametrisations refused (explicit) | 3 | none | OK; units (F18) |
| 22 | `brep.surf.offset` (`faceOut`) | face, distance → face | `OffsetFaceJob` (`OPS/↔️offset/⏱️jobs/🦀️.rs` 298–313): **no zero check** (accepted, identity); planes/cyl/sphere/cone exact; **torus refused** by `offset_point_map` (`↔️offset/🦀️.rs` ~246–280, `_ => None`); NURBS normal fallback `Vec3::Z` (`↔️offset/🦀️.rs` 125); NURBS boundary not exact (doc 229–233) | `plan_polygon_face_offset` or `plan_conic_face_offset` (RET 583–591): narrower | silent Z fallback (F16); torus refusal (F17) | 4 | none | wrong-result (F16), missing-useful (F17) |
| 23 | `brep.surf.thicken` | face, thickness → solid | `ThickenJob` (`⏱️jobs/🦀️.rs` 502–504): `abs ≤1e-15` refused; general faces | `plan_planar_thickening` (`NREG/🧱️planar-thickening` 18–25): **plane-only** | cold and retained diverge (F23) | 3 | none | missing-useful / divergence |
| 24 | `brep.solid.extrude` (`ExtrudeCurve`, wire+vector) | wire, vector → solid | `extrude_wire_sync` → `ExtrudeWireJob` (`OPS/➡️sweep/🦀️.rs` 109–115): **closed planar wire only** (explicit); zero vector refused by `require_positive` | `plan_circular_extrusion` / planar-profile route (`NREG/🧱️planar-thickening` 27–40) | open wire refused (documented gap, sweep 134–136) | 7 | none | OK with refusals |
| 25 | `brep.sweep.extrude` (`ExtrudeFace`) | face, vector → solid | `EXTPRIM` 252–271: zero vector refused (262–265); `ExtrudeJob::new` (sweep 50–59) rejects profile-plane-parallel direction | `plan_circular_extrusion` (`NREG/🧊️solid-publication` 198) | oblique circle refused (`🧮️sweep-machinery` 143), ellipse refused (149) | 7 | none | OK; missing-useful (F10) |
| 26 | `brep.sweep.revolve` | face, axisOrigin, axisDirection, angle(default 2π) → solid | `RevolveJob::new` (`OPS/➡️sweep/🌀️revolve/🦀️.rs` 206–219): zero angle refused (208); `|angle|≥2π−1e-9` **silently full** (211, doc 204–205) | `plan_circular_revolution` (`NREG/🔄️circular-revolution` 48–61): **live circular face only** | on-axis edge (68), apex cone (99), ellipse (119), NURBS profile (120) refused | 4 | none | missing-useful (F11) |
| 27 | `brep.sweep.loft` | profiles (list), smooth → solid | `LoftJob` (`OPS/➡️sweep/🥞️loft/🦀️.rs` 76–98): N profiles; same loop/edge structure required (90, 97); knot harmonisation refused (135); `smooth` threshold `≥0.5` (EXTPRIM 286) | `loft_profiles` **requires exactly 2** (RET 1976–1988); `plan_exact_loft` only translated lines or coaxial circles (`NREG/🥞️two-profile-loft` 11–158) | 3+ profiles refused on retained; cold refuses NURBS harmonisation | 4 | none | divergence (F23), missing-useful |
| 28 | `brep.sweep.sweep` (`SweepJob::pipe`, no guide) | profile, path → solid | `SweepJob::pipe` (`sweep` 331–360): **line fast path** (335–351) and **circle fast path** (352–355) do **not move profile to path start** (F8); general path → `StationSweepJob` samples edges at 4–32 stations (`frame.rs` 29; sweep 231) = piecewise approximation; circle/ellipse profiles refused (`sweep-machinery` 331) | straight line rail only, profile line-polygon or axial circle (`NREG/🛤️straight-sweep` 16–20, 80–89) | circle profile along any non-line path refused | 2 | none | wrong-result (F8), missing-useful (F10) |
| 29 | `brep.sweep.pipe` (`guide`) | profile, path, guide → solid | `SweepJob::pipe` with guide → Stations (`GUIDE` phase, sweep 267–271); same fast-path caveat when guide absent | straight line rail, **constant guide direction** (`straight-sweep` 58) | same as 28 | 3 | none | wrong-result (F8); missing-useful |
| 30 | `brep.sweep.helical` | profile, axisOrigin, axisDirection, radius, pitch, turns → solid | `SweepJob::helical` (sweep 363–365) → `StationSweepJob::helical`: steps = `ceil(|turns|·24)` with **no cap** (209); planar profile only (208); circle profile refused (331) | closed, centred circular profile only (`NREG/🔄️circular-revolution` 37–42) | turns=0 refused (204–206); circle-profile spring impossible | 3 | none | missing-useful (F10, F15); test does not assert (F14) |

## Findings

Severity: **wrong-result** (returns geometry that does not match the declared operation, or accepts degenerate input silently), **missing-promised** (declared or documented behaviour not delivered), **missing-useful** (absent capability a modeller needs).

### F1 — wrong-result / missing-promised: `planarFaceWire` only accepts XY-parallel wires
- Evidence: `PRIM` 102–104 (`boundary_face_sync(wire, true)`); `JOBS-OP` 40–41 (refusal `"profile boundary must lie in a plane parallel to XY"`); `RET` 601 (`xy_only` for `PlanarConicFace`).
- Fix: pass `xy_only = false` on both paths; the general `make_planar_face_from_wire` already accepts any plane.

### F2 — wrong-result / missing-promised: `helix` declares a curve but returns a polyline
- Evidence: output `out_curve("HelixCurve")` (`REG/🧊️schemas-primitives-and-curves` 223) vs `polyline_wire_sync` (`PRIM` 85–91); 32 chords/turn (`🛤️wire-recipe` `segments`, `max(8)`); retained `Wire(_, "curve")` (RET 365).
- Fix: build an exact rational NURBS helix (or `Curve3` helix) and emit a curve; keep sampling only as an explicit tessellation operator.

### F3 — wrong-result: helix silently accepts a zero axis and zero turns
- Evidence: `🛤️wire-recipe/🦀️.rs` 24 (`normalized().unwrap_or(Vec3::Z)`); `new` checks finiteness only (≈ lines 19–22), so turns=0 yields identical points and a degenerate closed wire.
- Fix: refuse zero axis and `|turns| ≤ 1e-12`, as `helical_sweep` already does (`sweep` 204–207).

### F4 — wrong-result (silent): `approximate` clamps `controlPoints` and drops the fit error
- Evidence: `PRIM` 81 (`clamp(2, controls.len())`), `PRIM` 82 (`(nurbs, _err)`).
- Fix: refuse out-of-range counts; return or report the fit error.

### F5 — missing-promised: `interpolate` ignores the degree above n−1
- Evidence: `REP/➰️curve/✂️curve-ops/🦀️.rs` 630–644 (`degree.max(1)`, `p.min(n - 1)`).
- Fix: refuse requested degree > n−1 with a typed error.

### F6 — wrong-result (cold path): zero/negative sizes accepted by line, circle, ellipse
- Evidence: `PRIM` 32–38 and 46–49 (no positivity check); retained path does check (`〰️analytic-publication` `plan_analytic_curve` ~157–176).
- Fix: route the cold constructors through the same validation as the retained path (single implementation).

### F7 — wrong-result (silent): `polygon` truncates `sides`
- Evidence: `EXTPRIM` 104 (`as usize`); retained enforces integer (RET 374).
- Fix: validate integrality and range on the cold path too.

### F8 — wrong-result: pipe/sweep fast paths do not place the profile at the path start
- Evidence: `OPS/➡️sweep/🦀️.rs` 335–351 (line: `ExtrudeJob` from profile's own position, `len` only); 352–355 (circle: `RevolveJob` about axis, profile not moved). Only the Stations path aligns the profile (ALIGN 272–284). Test `sweep_circle_along_line_is_a_cylinder` (`🧪️tests/🔬️unit/🦀️.rs` 264–290) places the profile at the path start, so the defect is untested. **Unverified**: whether callers always pre-place the profile.
- Fix: align the profile to the path's first station on every fast path, and add a test with an offset profile.

### F9 — missing-useful (retained): retained Sweep/Pipe accepts only straight rails
- Evidence: `NREG/🛤️straight-sweep/🦀️.rs` 16–20 ("require open one-edge line wires"), 58 (constant guide direction).
- Fix: retained path should call the general `SweepJob` or refuse with the same boundary the cold path has.

### F10 — missing-useful: circular and elliptical profiles refused on the general path
- Evidence: `OPS/➡️sweep/🧮️sweep-machinery/🦀️.rs` 331 (general path refuses circle/ellipse), 143 (oblique circle extrude), 149 (ellipse extrude). Consequence: pipe along a spline and a circular-profile helical spring are impossible.
- Fix: implement certified pcurves for circle/ellipse profiles along a general station (rational sweep or swept NURBS).

### F11 — missing-useful: revolve refuses on-axis, apex and NURBS/ellipse profiles
- Evidence: `OPS/➡️sweep/🌀️revolve/🦀️.rs` 68, 99, 119, 120.
- Fix: handle on-axis edges as degenerate poles and implement NURBS surfaces of revolution.

### F12 — missing-promised: sweep documented as "exact", but general paths are sampled
- Evidence: `OPS/➡️sweep/🦀️.rs` header 1–7 ("no sampled section counts") vs `🐍️frame/🦀️.rs` 29 and call at sweep 231 (`(4, 32)` samples per edge, RMF stations).
- Fix: correct the docs or replace stations with an exact swept surface.

### F13 — wrong-result (unverified): profile roll is discarded without a guide
- Evidence: sweep 239–240 (`r0 = tangent.any_orthogonal()`), aligned at 278. The user's in-plane orientation is replaced by an arbitrary orthogonal.
- Fix: derive the initial normal from the profile's own frame when no guide is given.

### F14 — missing-promised: helical sweep test does not test the length
- Evidence: `🧪️tests/🔬️unit/🦀️.rs` 343–356: asserts `helix_len > 0.0` and `volume > 0`; `helix_len` is computed from the formula and never compared to the solid.
- Fix: compare the swept volume/area to the analytic helix result within tolerance.

### F15 — missing-useful (robustness): helical step count has no cap
- Evidence: sweep 209 (`ceil(|turns|·24)`, `max(2)`, no upper bound); helix recipe `max(8)` with `try_reserve_exact` only (PRIM 87–88).
- Fix: cap step count and refuse above it with a typed error.

### F16 — wrong-result: NURBS offset falls back to the Z normal silently
- Evidence: `OPS/↔️offset/🦀️.rs` 125 (`original.normal(u, v).unwrap_or(Vec3::Z)`).
- Fix: refuse when the normal is undefined (as `normal_with_pole_fallback` already does at 542–549).

### F17 — wrong-result (documented) / missing-useful: NURBS and torus offset
- Evidence: NURBS trim curves are kept in the same parameter domain, so the boundary is no longer on the offset surface (`↔️offset/🦀️.rs` 229–233). Torus faces have a closed-form offset (`offset_surface`, Torus arm) but `offset_point_map` returns `None` for tori, so `offset_face` refuses them (`⏱️jobs/🦀️.rs` 330).
- Fix: rebuild boundaries by projection onto the offset surface for NURBS; add a torus point map.

### F18 — units / tolerances: absolute tolerances, no unit scaling
- Evidence: `Tol::DEFAULT` linear `1e-7` (`REP/📏️tolerance/🦀️.rs`); used by `require_positive` (`primitives` 45–51), `validate` (analytic-solids 92), polygon, rectangle. Other hard-coded floors: `1e-15` (`⏱️jobs` 416, 503), `1e-12` (`primitives` 694, 711), `1e-6` (`PRIM` 128), `1e-9` (`🧱️primitives` 606). A 1 µm box is refused in any unit system.
- Fix: a per-document length scale in the session; derive every tolerance from it.

### F19 — degenerate input accepted: zero-length line, zero-radius circle (cold)
- See F6. Evidence: `PRIM` 32–38.

### F20 — wrong-result: planar face from points has no planarity check
- Evidence: `OPS/🧱️primitives/🦀️.rs` 564–571 (Newell normal only, no test that every point lies on the plane); `expect` on `Frame3::from_normal` at 625 and `plane_at` at 69 (panic path for external callers).
- Fix: check planarity within tolerance and return a typed error; replace `expect` with `?`.

### F20b — wrong-result: polyline accepts duplicate points (zero-length edges)
- Evidence: `OPS/🧱️primitives/🦀️.rs` 519–536; retained `wire-recipe` 75 (`Polyline => true`).
- Fix: reject consecutive duplicates in both paths.

### F21 — wrong-result risk: convex hull tolerances and NaN handling
- Evidence: `OPS/🧱️primitives/🦀️.rs` 744 (`TOL=1e-10`), 694 and 711 (`≤1e-12` degeneracy), 837 (dedupe with `>=`, so NaN distances are not rejected; unverified path). The doc at 256–258 promises a triangle-soup fallback that is absent from `make_convex_hull` (509).
- Fix: validate finiteness up front; scale tolerances; remove the stale doc.

### F22 — doc drift / unverified: stale "fallback" claim
- See F21.

### F23 — divergence: cold and retained paths accept different inputs
- Evidence: thicken (cold general faces vs `planar-thickening` 18–25 plane-only); loft (cold N profiles vs `loft_profiles` exactly 2, RET 1976–1988); revolve (cold any edge vs `circular-revolution` 61 live circular); helix/helical (cold any planar profile vs circular centred, 37–42); offset (cold general vs `plan_polygon_face_offset` / `plan_conic_face_offset`, RET 583–591).
- Fix: one implementation per operator, with the retained path as a progress wrapper over the same staged job.

### F24 — missing-useful: arc cannot run clockwise
- Evidence: `〰️analytic-publication/🦀️.rs` 140–146 (`end-start<=1e-15` refused); no upper bound on sweep angle (unverified).
- Fix: normalise reversed intervals and cap sweep angle at 2π with explicit semantics.

### F25 — missing-useful: cancellation and progress on the cold path
- Evidence: `JOBS-OP` 534–545 (`run_single` drives `step_operation_job_sync(&mut job, usize::MAX)`, the cold path cannot be cancelled mid-run); `cancel` at 104–110 only affects the staged job, not `evaluate`.
- Fix: cold `evaluate` for expensive operators should use the staged job with bounded budgets.

### F26 — missing-useful: no third-party oracle for any in-scope operator
- Evidence: no oracle dependency in EXT or OPS (see Method). CLAUDE.md requires one per feature.
- Fix: add a language-agnostic fixture (JSON cases) checked against an independent implementation (for example a Python reference using numerical quadrature).

### F27 — missing-useful (test quality): debug tests left in suite
- Evidence: `OPS/↔️offset/🧪️tests/🔬️unit/🦀️.rs` 7 (`debug_plain_cylinder_volume`), 164 (`debug_offset_cylinder2`).
- Fix: convert to asserted tests or delete.

### F28 — missing-useful: integer parameters truncate silently across the extension
- Evidence: `as usize` on `count`, `degree`, `controlPoints`, `rows`, `sides`, `degreeU/V` (`EXTPRIM` 104, 119, 135–136, 204–208). Negative or NaN values saturate to 0.
- Fix: a single checked integer reader that refuses non-integers and out-of-range values.

## Missing capabilities for a parametric solid modeller

- Curve operators: trim, extend, split, join, reverse, project onto surface, offset curve, conic (general), spiral, spline with tangents on both ends.
- Surface operators (standalone, not solid-producing): extrusion surface, revolution surface, two-rail sweep, loft with guide curves and tangency.
- Sweep modifiers: twist, scale along path, variable-radius pipe, section rotation control.
- Primitive variants: capped/uncapped, partial sphere/torus/cylinder angles, hemisphere, wedge, pyramid, n-gon prism, capsule, ellipsoid, centred or corner anchors.
- Profile types: circle/ellipse/NURBS on general paths and helices (F10), oblique circle extrusion (F10).
- Exact analytic helix (F2) and exact swept surfaces on general paths (F12).
- Unit-aware tolerances (F18) and a document-wide length scale.
- Parametric regeneration with stable topology naming: **unverified** whether `OpRecorder` labels meet this; not audited here.

## Top 15 findings (summary)

1. F1 planarFaceWire refuses non-XY planes on both paths (missing-promised).
2. F2 helix declares a curve but returns a 32-chord polyline (wrong-result).
3. F3 helix silently uses Z for a zero axis and accepts zero turns (wrong-result).
4. F8 pipe/sweep fast paths do not move the profile to the path start (wrong-result, unverified caller contract).
5. F16 NURBS offset silently falls back to Z normal (wrong-result).
6. F4 approximate silently clamps controlPoints and drops fit error (wrong-result).
7. F6 cold line/circle/ellipse accept zero or negative sizes (wrong-result).
8. F20 planar face from points has no planarity check (wrong-result).
9. F20b polyline accepts duplicate points (wrong-result).
10. F7 polygon silently truncates fractional sides (wrong-result).
11. F5 interpolate silently ignores degree above n−1 (missing-promised).
12. F23 cold and retained paths accept different inputs for thicken, loft, revolve, helix, offset (divergence).
13. F10 circle/ellipse profiles refused on general paths and helices (missing-useful).
14. F14 helical test asserts only length > 0; F26 no third-party oracle anywhere (missing-promised).
15. F18 absolute tolerances with no unit scaling (missing-useful).

## Unverified items

- Whether the runtime calls `evaluate` or `step_plan` for each operator.
- Behaviour of `CurveSplineBuild::interpolation`/`approximation` and `interpolate_surface_grid` on degenerate input.
- Whether `any_orthogonal` is deterministic across platforms (F13).
- Upper bound on arc sweep angle (F24).
- Tests were not run; all test statements are from reading source.
