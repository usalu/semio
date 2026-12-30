# 🔶️ BREP primitive, curve, surface and sweep fixes

`B` = `🧰️framework/🔨️modules/🧊️3d/📐️brep`, `E` = `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep`. No Rust was compiled or run.

## Findings (audit top-15 numbering)

| # | Verdict | Evidence / change |
|---|---|---|
| 3 helix zero axis/turns | Confirmed | `HelixWireRecipe::new` used Z for a zero axis and accepted 0 turns. Cold now refuses zero axis, zero turns, radius ≤ 0, flat helix over more than one turn, too many spans. Retained: diff D1. |
| 4 pipe/sweep placement | **Fast paths rejected, general path confirmed** | Caller contract: unguided sweep moves the profile *from where it lies*; the path supplies motion only (pinned by `E/🧪️tests/🔬️unit/🔣️original-straight-sweeps.json`, CAD `sweep1`, both fast paths). The station path was the outlier: it moved the profile's plane origin (often a corner) to the path start with arbitrary roll. Now it sweeps in place (also resolves audit F13 for unguided sweeps) and refuses a path starting in the profile plane. Guided sweeps and helical sweeps unchanged. |
| 6 approximate clamp / lost error | Confirmed | Cold refuses `degree < 1`, `controlPoints ≤ degree` or `> points`; `Brep::approximate_curve_fit_sync` returns the fit error. The operator has no error output channel yet. Retained: D2. |
| 7 cold sizes | Confirmed | line / circle / ellipse now use the retained rules. |
| 8 planar face | Confirmed | Planarity and degeneracy refused; `expect` in `make_planar_face_from_wire` replaced, stale members refused; a repeated closing point is dropped. The `expect` in `plane_at` is crate-private with constant normals: left. |
| 9 duplicate polyline points | Confirmed | `make_polyline_wire` refuses neighbours within tolerance. Retained: D3. |
| 10 fractional sides (and F28) | Confirmed | `sides`, `degree`, `controlPoints`, `rows`, `degreeU/V` read through a checked whole-number reader; polygon capped at 65536. |
| 11 interpolate degree clamp | Confirmed | Cold refuses degree 0 or ≥ points, and repeated neighbouring points (singular system). `interpolate_surface_grid` also clamps degree (not in scope of the finding, left). Retained: D2. |
| 12 cold/retained divergence | Confirmed, not fixable in owned paths | Retained thicken/loft/revolve/helical planners are narrower (typed refusals, not wrong results) and live in native-registry. Wrong-result divergences: D1–D3. |
| 1 planarFaceWire XY only | **Rejected** | Intentional, documented in EN+DE: generation3d `🗂️catalogue/🔣️brep-surface.json` (“parallel to the XY plane”), fixture code `wire-not-xy-parallel`, engine `🧭️session-laws` asserts the refusal. Any-plane filling is the separate `faceFromWire`. No change. |
| 2 helix polyline | Confirmed | Cold returns a curve: quintic B-spline, pointwise error ≤ 1e-7 (bound `r·h⁶/46080`), ≥ 4 spans per turn. Retained still emits the 32-chord wire: D1. `OpQuality` of `helix_curve` left `ExactAnalytic` (the packaged descriptor pins summaries); it should become `ApproximateBRep` with that descriptor. |
| 13 circle/ellipse on general paths | Confirmed and fixed | The copied profile's conic edges become exact rational splines before sweeping (sweep, pipe, helical). Path sampling keeps ≥ 2 stations per knot span. |
| 14 tests / oracle | Confirmed | New fixtures and three.js / manifold-3d oracles below; the helical test now checks volume against area × helix length. |
| F12 doc | Confirmed | Sweep header no longer claims sampled paths are exact. |
| F15 step cap | Confirmed | Helical sweep refuses more than 24 000 stations. |
| booleans #10 | Mostly already fixed | `operations/transform` already refuses unrepresentable scales (also the 1e6 extent truncation) with EN+DE, and engine callers guard. Remaining `expect` in `Curve3::transformed_via_nurbs` now falls back to the exact coarse rational spline. |

## Files changed

- `B/📸️representation/➰️curve/🦀️.rs`, new `➰️curve/🌀️helix/🦀️.rs`
- `B/🛠️operations/🧱️primitives/🦀️.rs`, new `🧱️primitives/🚫️refusal/🦀️.rs` (`PrimitiveRefusal`, EN+DE)
- `B/🛠️operations/➡️sweep/{🦀️.rs,🧮️sweep-machinery/🦀️.rs,🐍️frame/🦀️.rs}`
- `B/⚙️engine/🧱️primitive-and-curve-constructors/🦀️.rs`
- `E/🔶️primitives-curves-surfaces-and-sweeps/🦀️.rs`
- Tests: `B/⚙️engine/🧱️primitive-and-curve-constructors/🧪️tests/{🧫️fixtures/🔣️.json,🔬️unit/🦀️.rs,🔬️unit/🟦️.ts}`, `B/🛠️operations/➡️sweep/🧪️tests/{🧫️fixtures/🔣️placement.json,🔬️unit/🦀️.rs,🔬️placement/🟦️.ts}`

## Diffs needed in files I do not own

**D0 — fixtures that change (required, they fail otherwise)**

1. `B/⚙️engine/🧪️tests/🧫️fixtures/⏱️operation-jobs/🔣️.json`, case `sweep-square-bent-path`: the profile is now swept where it lies. `expect.volume` and `exact.volume` `0.0944974746830583`, `expect.area` and `exact.area` `1.991164624099763`. Derived by an independent Python model of the station sweep that reproduces the old values to 1e-15 (volume) and 2e-13 (area); confirm with the Rust run.
2. generation3d `🧫️fixtures/💡️inferences/📐️geometry/〰️brep-curve/🔣️.json`, case `one turn of a helix`: `kind` `curve`, `length` `6.362265131567328`, start/end/bbox unchanged.

**D1 — retained helix** (`B/⚙️engine/📮️native-publication`, `E/〰️analytic-curves`)

```rust
pub fn plan_prepared_analytic_curve(&mut self, curve: Curve3) -> AnalyticPublication { self.native.plan_prepared_analytic_curve(curve) }
```

and replace the `Self::Helix` arm so it applies the refusals of `Brep::helix_curve_sync` (best: move them into one function beside `helix_nurbs`), builds `helix_nurbs(&frame, radius, pitch, turns)` and publishes it on channel `curve`. Then delete `HelixWireRecipe` / `PolygonWireRecipe::Helix`, and re-pin `originalHelix` (lengths become `|turns|·hypot(2πr, pitch)`) and `E/🧪️tests/🔬️unit/📐️original-faces.rs::original_helix_keeps_the_cold_wire_pitch_and_handedness`.

**D2 — retained spline fit** (`B/⚙️engine/🧠️native-registry/🧮️spline-construction/🪡️grid-fit/➿️curve/🦀️.rs`, `CurveSplineBuild::new`): remove `controls.clamp(2, count)` and `degree.clamp(1, controls - 1)`; refuse `degree == 0 || degree >= controls` and `controls > count` with the `PrimitiveRefusal::SplineDegree` / `SplineControls` text. `E/〰️analytic-curves` must refuse fractional `degree` / `controlPoints` instead of `as usize`. The `originalApproximation` rows `(3,3,0)`, `(8,7,99)`, `(5,6,3)` pin the clamping and must be re-pinned as refusals.

**D3 — retained polyline / planar face**: `PolygonWireRecipe::Polyline` admission must refuse neighbouring points within `Tol::DEFAULT` (the check runs where listed points are read), with the `curve.points-coincide` text.

## Tests

Rust (need a verdict):

- `semio-framework-3d-brep-curve` (helix module, `transformed`)
- `semio-framework-3d-brep-construction` (refusals, polyline, planar face)
- `semio-framework-3d-brep-sweep`: `swept_profiles_keep_their_place_and_match_the_oracle_fixture`, `helical_sweeps_match_the_analytic_tube_volume`, `a_path_starting_in_the_profile_plane_is_refused`, plus the existing guided/fast-path tests
- `semio-framework-3d-brep-engine`: `primitive_and_curve_constructors::tests` (4 tests)
- `semio-framework-3d-brep-engine-tests` (`operation-jobs` needs D0.1; `session-laws`)
- Flow brep extension package (`E`) and its `🔬️unit` tests
- generation3d `brep-curve` (needs D0.2), `brep-surface`, `brep-solid`

TypeScript:

Neither new TypeScript test has a verdict:

- `B/⚙️engine/🧱️primitive-and-curve-constructors/🧪️tests/🔬️unit/🟦️.ts`
- `B/🛠️operations/➡️sweep/🧪️tests/🔬️placement/🟦️.ts`

One run through `one-local-run.py` with both files, `20261222T140056184Z-88741-rxj0d5`, ended with exit 75 and ran nothing: no sealed kernel snapshot, promotion in flight. A retry was stopped unfinished to hand over promptly. No fleet run was started. The fixture numbers come from analytic formulas and the Python model named in D0.1.

`B/🛠️operations/➡️sweep/🧪️tests/🔬️unit/🦀️.rs` lost `helical_sweep_length_matches_analytic_helix`; `helical_sweeps_match_the_analytic_tube_volume` replaces it.

## Regression repair: short splines and profiles in the path plane

Nothing compiled or run; expected sweep volumes come from an independent Python port of the TypeScript station model.

- Interpolation (cold `interpolate_curve_fit_sync` and retained `CurveSplineBuild`): repeated neighbouring points count once, the degree becomes `min(degree, distinct-1)`. Refused: degree 0, fewer than 2 distinct points (`curve.spline-points`), non-finite points. The fitted curve's knots state the degree; cold also returns `PrimitiveAdjustment` (EN+DE).
- Unguided sweep whose start tangent lies in the profile plane (`➡️sweep/🧭️orientation/🦀️.rs`, `TurnedSweepJob`): the profile turns about its area centroid and slides along the tangent into the plane through the path start, with HEAD's station axes. A profile centred on the start gives HEAD's result. Also covers single line and arc paths (refused at HEAD too). `sweep.profile-along-path` is gone. `SweepJob::adjustment()` reports the turn.
- No self-intersection check exists for any general sweep; none was added.

Open:
- No operator channel carries adjustments. Proposal: outputs `degree` on `brep.curve.interpolate` and `notice` (code, en, de) on the interpolate and sweep operators; this changes the packaged component descriptor.
- Retained straight sweep (`⚙️engine/🧠️native-registry/🛤️straight-sweep`) still refuses a line path in the profile plane, as at HEAD.
- `brep.curve.approximate` with 3 points and the default 4 control points is still refused.

Verdicts needed: `semio-framework-3d-brep-{curve,construction,sweep,engine,spline-construction}`, flow brep extension, and `🔬️unit/🟦️.ts` / `🔬️placement/🟦️.ts`.
