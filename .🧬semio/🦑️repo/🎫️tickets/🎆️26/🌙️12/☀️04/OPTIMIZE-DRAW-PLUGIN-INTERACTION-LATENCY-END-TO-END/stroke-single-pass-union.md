# Stroke single-pass union

Status: implemented, TS tests green, Rust tests written but NOT yet run (see "Test results").

## Design
`StrokeOutlineJob` normalizes every primitive polygon (quad, join wedge, cap, seam) to positive area
(`F/◻️2d/🛤️path/🖊️stroke/🦀️.rs` ~l.109-112: `if area<0.0 {reverse}`; zero-area dropped). So no stroke change is needed.
`StrokeCanonicalJob` (`S/🎨️paint/🦀️.rs` l.38-66) now does one `BooleanJob`: phases
`operand -> unionBirth -> canonicalizing -> canonicalCleanup -> canonicalContours -> complete`.
One operand holds every primitive contour, `BooleanFillRule::Nonzero`, `BooleanOperation::Union`.

Limits come from `scaled_union_input` (l.36): edges = points (1..262144), atomic = clamp(32*edges, 65536, 262144),
parameters = 4*atomic, segments = atomic + atomic/4 (all within kernel maxima; no wave fallback).

## Proof of exactness
Each primitive P_i is a simple polygon with positive orientation, so its winding number w_i(x) is 1 inside, 0 outside
(0 on the boundary measure-zero set). The Nonzero winding of the combined contour set is sum_i w_i(x) >= 0, and it is
non-zero iff x lies in at least one P_i, i.e. in the union. The stroke region is by definition that union. QED.
The wave tree computed the same union associatively, so the results are equal as regions (vertex order may differ).
Merging primitives into larger polygons (task fallback) was not needed pending the measured work counts below.

## Removed
Fields current/next/active/combined/seed/retired_children/retired_operands/retired_segments/retired_groups, `first`,
wave_points/wave_contours, phases grouping/merging/waveCleanup/operands/canonicalSourceCleanup, PaintRefused variants
Operands/Segments/Groups/Region. Same removal in the TS mirror (`🟦️.ts` StrokeCanonicalJob, retireStrokeRegions).
Frontier limit is kept via `reserve` on region.points / region.contours.len().

## Tests
- Fixture `✳️any/🧪️tests/🧫️fixtures/🎬️scene/🎨️paint/🖊️stroke/🔣️.json`: 17 language-agnostic cases (ellipse, rectangle
  miter/round/bevel, polyline joins x caps, retrace, self-crossing, pentagram, dashed) with areas from shapely 2.0.7 buffer
  (analytic values cross-checked: rectangle 1920/1906.265/1888, V miter 1018.234, ellipse 2*P*r).
- Rust `S/🎨️paint/🧪️tests/🖊️stroke/🦀️.rs`: orientation test, region-vs-reference test (signed area, i_overlay union area,
  symmetric-difference area vs i_overlay union of the primitives, grant invariance), ellipse work-budget test
  (`BUDGET` is a placeholder `u64::MAX`; set it from the measurement), cancel/retirement test updated to new fields,
  and a temporary `baseline_versus_single_pass` test using a copy of the old wave job in `🧪️tests/🖊️stroke/🕰️wave-baseline/`
  (delete both after measuring). `i_overlay` (dev-dependency only, default-features off, behind the `ReferenceRegion`
  trait in `🔮️reference/🦀️.rs`) added to `drawing/Cargo.toml` and the paint crate's Cargo.toml; Cargo.lock updated by the gate.
- TS `🧪️tests/🔬️unit/🟦️.ts`: new fixture-driven area test; cancel test updated; `retirement/🖊️stroke/🔣️.json` phases updated.

## Work counts
Measured with the temporary wave-tree copy (deleted), same primitives, grant 1, stroke phases only. Both regions are identical:
the symmetric difference of old and new region is 0 for every case, and the signed areas match to 9 digits.

| case | primitives | wave tree cpu | single pass cpu |
| --- | --- | --- | --- |
| ellipse-round-round | 2048 | 2 888 641 | 2 093 325 |
| rectangle-closed-miter | 8 | 5 362 | 4 084 |
| rectangle-closed-round | 8 | 86 943 | 49 549 |
| rectangle-closed-bevel | 8 | 5 154 | 3 531 |
| polyline-miter-butt | 3 | 1 325 | 1 303 |
| polyline-round-butt | 3 | 10 035 | 10 066 |
| polyline-bevel-butt | 3 | 1 257 | 1 231 |
| polyline-round-round | 5 | 105 478 | 53 979 |
| polyline-miter-square | 5 | 3 391 | 2 017 |
| segment-butt | 1 | 375 | 357 |
| segment-round | 3 | 46 922 | 46 307 |
| segment-square | 3 | 1 024 | 984 |
| retraced-round-join | 3 | 21 493 | 20 920 |
| self-crossing-polyline | 5 | 4 364 | 3 314 |
| self-crossing-pentagram | 10 | 12 015 | 11 226 |
| dashed-butt | 4 | 1 747 | 1 699 |
| dashed-round | 12 | 399 372 | 247 445 |

The ellipse budget in the work test is `BUDGET = 2_100_000` (measured 2 093 325, wave tree 2 888 641, minus 28 percent). The wave-tree copy and the
`baseline_versus_single_pass` test are removed. The reference area tolerance for i_overlay (fixed-point snapping, 3e-8 relative on the ellipse) is `REFERENCE_GRID = 1e-6`.

## Test results
- TS: `repo test-file` on the paint unit test: 31 pass, 0 fail (includes the new fixture test).
- Rust: compiled up to the last failing item (private `into_retirement` in the baseline copy, since fixed); not run.
- Plain cargo is refused by the repo compiler ingress, so no fallback exists.

## Direct outline
Status: Rust and TS implemented and verified (see Test results).

### Construction
Per run (dash run, closed or open contour) `StrokeOutlineJob` emits signed rings instead of one quad plus one join/cap per edge. Notation: r = width/2, t_i the unit tangent of segment i, n_i = left normal, R_i the rectangle of segment i (+-r around it, between its end points), v a vertex between segments i and j.
- Open run: one ring = right offset forward, end cap, left offset backward, start cap. Closed run: ring A = right offset forward, ring B = left offset backward (opposite orientations for a convex contour: outer and inner ring).
- At each vertex the outer side (opposite the turn; the right side iff cross >= 0) gets the join exactly as today's wedge: arc points on the same uniform subdivision (round), the miter point if the ratio is within the limit, else a bevel. Caps are the same arc/rectangle points as today's caps. Collinear vertices emit the shared offset point.
- The inner side at v is either direct (the single point q = P + s r (n_i + n_j)/(1 + dot), the intersection of the two inner offset lines) or fallback (offset end of i, then P itself, then offset start of j).

### Proof
1. Chain identity. The positive quad of segment i is right-forward, end side through P, left-backward, start side through P. A positive wedge or cap [P, a, arc..., b] shares its two radial edges P->a and b->P with the neighbouring quad sides with opposite direction. Summing all primitives of a run as 1-chains, every radial edge cancels except the inner spike c_j -> P -> c'_i at each inner side. What remains is exactly the ring(s) above with the fallback inner join. Hence the winding number of the fallback-everywhere ring equals the sum of the winding numbers of today's primitives, at every point (not only for Nonzero equality). Orientation normalization of today's wedges (reverse if area < 0) matches the traversal direction of each side, checked per side above.
2. Direct join. Replacing the spike c_j -> P -> c'_i by c_j -> q -> c'_i (q on both offset segments) subtracts the loop q -> c -> P -> c' -> q from the chain. That loop is a convex kite K_v (right angles at c and c', angle theta at P) traversed with winding +1, so w_new = w_old - 1_{K_v} (mirror symmetric for right turns).
3. K_v lies in R_i and R_{i-1}: K_v is the convex hull of q, c, P, c'. Along segment i its extent is [0, m_v] with m_v = r max(sin theta, tan(theta/2)) (q at tan(theta/2) r, c' at r sin theta); likewise along segment i-1 measured from its end. So if both adjacent segment lengths >= m_v every kite vertex is in both rectangles (lateral offsets are <= r since |cos theta| <= 1). Hence w_old >= 2 on K_v.
4. Several kites. Require L_i >= m_v + m_{v'} for the two vertices v, v' at the ends of every segment i (m is 0 at open ends, infinite for reversals, and the test uses the neighbour's m whether or not it is direct, so the rule is symmetric and local). Then kites of adjacent vertices have disjoint along-segment extents, so they are interior-disjoint. Kites of non-adjacent vertices use disjoint rectangle pairs {v-1, v}. Therefore a point in k kites lies in at least 2k rectangles: w_new = w_old - k >= 2k - k = k >= 1 there, and w_new = w_old outside all kites.
5. Conclusion. w_new >= 0 everywhere, w_new > 0 exactly where w_old > 0 (kites are inside the union and keep w >= 1; elsewhere equal). Nonzero fill of the rings plus the unchanged dot/seam primitives is therefore exactly the union of today's primitives. QED.

### Fallback rule
A vertex is direct iff cross != 0, 1 + dot > 0 and both adjacent segments satisfy L >= m_v + m_neighbour. Otherwise (sharp turns relative to width, short segments, reversals) that vertex keeps the spike through P, which is exact by step 1. Dashes are ordinary runs; zero-dash dots and closed-seam wedges keep today's primitives. Self-crossing paths need no special case: the proof never uses simplicity of the path. `StrokeOutlineJob::reference` keeps today's primitives as the oracle used by the tests.

### Work table
Stroke-union work units (`direct-paint-run3.log`, one boolean pass in both columns; single pass = Nonzero union of today's primitives, direct outline = rings plus fallback). All 24 fixture cases.

| case | primitives (pts) | rings (pts) | direct / fallback vertices | single pass | direct outline | ratio |
|---|---|---|---|---|---|---|
| ellipse-round-round | 2048 (7168) | 2 (3072) | 1024 / 0 | 2,093,324 | 649,312 | 3.22x |
| rectangle-closed-miter | 8 (32) | 2 (16) | 4 / 0 | 4,083 | 1,615 | 2.53x |
| rectangle-closed-round | 8 (280) | 2 (264) | 4 / 0 | 49,548 | 39,511 | 1.25x |
| rectangle-closed-bevel | 8 (28) | 2 (12) | 4 / 0 | 3,530 | 1,200 | 2.94x |
| polyline-miter-butt | 3 (12) | 1 (8) | 1 / 0 | 1,302 | 743 | 1.75x |
| polyline-round-butt | 3 (74) | 1 (70) | 1 / 0 | 10,065 | 9,292 | 1.08x |
| polyline-bevel-butt | 3 (11) | 1 (7) | 1 / 0 | 1,230 | 677 | 1.82x |
| polyline-round-round | 5 (334) | 1 (324) | 1 / 0 | 53,978 | 50,489 | 1.07x |
| polyline-miter-square | 5 (20) | 1 (12) | 1 / 0 | 2,016 | 1,160 | 1.74x |
| segment-butt | 1 (4) | 1 (4) | 0 / 0 | 356 | 357 | 1.00x |
| segment-round | 3 (264) | 1 (258) | 0 / 0 | 46,306 | 38,531 | 1.20x |
| segment-square | 3 (12) | 1 (8) | 0 / 0 | 983 | 756 | 1.30x |
| retraced-round-join | 3 (138) | 1 (136) | 0 / 1 | 20,919 | 19,880 | 1.05x |
| self-crossing-polyline | 5 (20) | 1 (12) | 2 / 0 | 3,313 | 2,080 | 1.59x |
| self-crossing-pentagram | 10 (40) | 2 (20) | 5 / 0 | 11,225 | 6,899 | 1.63x |
| dashed-butt | 4 (16) | 4 (16) | 0 / 0 | 1,698 | 1,699 | 1.00x |
| dashed-round | 12 (1056) | 4 (1032) | 0 / 0 | 247,444 | 190,087 | 1.30x |
| ellipse64-thick-tight-round | 128 (876) | 2 (664) | 42 / 22 | 726,444 | 289,114 | 2.51x |
| polygon24-short-segments-round | 48 (528) | 2 (480) | 0 / 24 | 363,715 | 280,910 | 1.29x |
| polygon24-short-segments-miter | 48 (192) | 2 (144) | 0 / 24 | 283,003 | 209,710 | 1.35x |
| hairpin-round-round | 5 (782) | 1 (774) | 0 / 1 | 151,951 | 120,137 | 1.26x |
| zigzag-short-round | 23 (1860) | 1 (1834) | 0 / 10 | 378,165 | 351,392 | 1.08x |
| spike-thick-round | 5 (1550) | 1 (1542) | 0 / 1 | 321,633 | 273,274 | 1.18x |
| dashed-round-short | 60 (10400) | 20 (10280) | 0 / 0 | 3,532,107 | 2,571,130 | 1.37x |

The ellipse is 3.2x cheaper than the single primitive pass (2,093,324 to 649,312) and 4.4x cheaper than the wave tree measured earlier (2,888,641). It is not 10x: the boolean costs about 211 units per input point, and the exact ring is already minimal (2 points per outer vertex for the arc chord, 1 per inner vertex). The decision is to keep the outline exact (no tolerance-bounded joins, no skipped boolean). Fallback cases keep the cost of the primitive pass or better (never worse than 1.00x on any case; segment-butt and dashed-butt are 357 vs 356 and 1,699 vs 1,698).

### Test results
- Rust paint stroke tests (`direct-paint-run3.log`, 7 passed, 0 failed): region equality on all 24 cases (signed area and i_overlay union against the shapely or analytic areas, symmetric difference 0 against the primitive union within the 1e-6 reference grid, raw ring symmetric difference, grants 1/7/4096), ring/fallback vertex counts (ellipse 1024 direct / 0 fallback; thick tight 64-gon, short-segment polygons, hairpin, zigzag, spike, retrace all take fallback), ellipse budget 649,312 <= 700,000.
- Rust 2d stroke crate (`direct-2d-run2.log`, 7 passed): masks for all fixture rows, retirement fixture (native counts 14 for the changed rows), large crossing stroke now 1 contour (was 9000), work-law funding test, new direct/fallback count test.
- TS: `repo test-file` on the 2d stroke tests 45 pass, on the paint unit tests 31 pass; the retirement fixture TS numbers are now 16, 18, 14, 16, 24, 605, 605. The TS job implements the same rule (`directVertices`, `fallbackVertices`).
- Not covered: the TS retirement fixture is shared with Rust (separate native/typescript numbers); the reference oracle mode `StrokeOutlineJob::reference` exists in Rust only.
- Unrelated failures seen in other runs (`painted_query_neutral_regions_are_granted_and_borrowed`, `painted_scene_pairs_owned_plan_and_complete_indexed_cache`) were already failing in test-run6 and are outside this change.
