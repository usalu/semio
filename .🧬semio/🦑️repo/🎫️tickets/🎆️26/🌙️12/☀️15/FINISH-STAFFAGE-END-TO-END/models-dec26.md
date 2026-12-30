# Staffage model checks, 26 December

The two drawing failures recorded in the 24 December handoff no longer reproduce. The later reports in the 23 December collection ticket document the corrected bathtub hull naming and length (reports/turned-paint-order.md) and replacement polygon union (reports/polygon-union.md). I left the current authored assets and engine intact.

## View preparation

Run model-views-dec26.mjs here with Node 24 through repo terminal. All 1,872 views produced drawable items and a complete depth order without a duplicate or missing index. This covers elevation, front and plan for all six styles and four scales of each named pose.

| Asset | Poses | Views |
| --- | ---: | ---: |
| reclaimed-cast-iron-bathtub | 7 | 504 |
| person-pushing-bicycle | 19 | 1,368 |

## Occlusion measurement

I ran 🧰️turned-paint-order/area.ts from the 23 December ticket with Node 24 on the current catalog. It compares paint order to the nearest 3D surface on a 320-cell grid. These percentages measure surface appearance disagreement. They do not measure shape accuracy or certify animation playback.

- reclaimed-cast-iron-bathtub --styles futuristic --poses reinstalled,filled,bathing gave the same front results for all three poses. At 1:50, 1:100, 1:200 and 1:500 the percentages were 0.8, 1.2, 2.5 and 0.8 respectively. Plan and elevation read 0.0 throughout. The 21.8% regression at 1:50 is absent.
- person-pushing-bicycle --styles realistic --scales 50 completed all 57 views, including all ten walking fronts, without PolygonUnionError. The walking fronts showed 6.3–10.6% disagreement. The largest front disagreement across all poses was 10.8% during parking. This residual calls for separate visual inspection if closer occlusion fidelity is required. The old report did not name the individual three failing poses.

No clip frames or additional assets were assessed in this check.

## Turned view latency and detail route

The 2D detail view does this work on the UI thread. Under 🎯️targets/⚛️react/🔨️modules the route is 🔬️detail (Viewer at line 177) → 🎛️viewer (Stage at 334) → 🎛️viewer/🗺️stage (StaffageFigure at 188) → 🧍️figure (DrawnFigure, figureFrame at 236 and inlineSvg at 244 in React useMemo). 🧮️pipeline/figureFrame evaluates the selected drawing on demand and builds the scene synchronously. A memoized state can be reused. 🖼️previews/🚦️live uses retainDrawing when the clock has a positive draw budget. That worker pool does not serve this detail path. The model viewpoint has a separate ModelFace path.

On this shared Mac, Node 24.22.3, model-timing-dec26.mjs applied the engine's turnedBone predicate to drawable non-ground items. The table covers all turned named-pose views among the 1,872 checked above. For each, the test measured three depthOrder calls with shapes already evaluated. Median, p95 and worst are across per-view medians, in milliseconds.

| Asset | Views | Median | p95 | Worst | Largest single call | Worst view |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Bathtub | 190 | 5.4 | 26.5 | 46.6 | 59.1 | Retro 1:50 footed-key front |
| Bicycle | 480 | 11.0 | 30.7 | 109.7 | 193.1 | Realistic 1:50 parking-raises-wheel front |

The separate eager evaluate call hit 952 ms on realistic 1:50 parking-settles. This was an isolated wall-clock sample of all projections. The detail page uses evaluateDrawing with deferred projections.

For a closer approximation, detail-timing-dec26.mjs takes arguments of the form asset/style/50/pose/front. Each sample covers figureFrame and inlineSvg with light-solid and a fresh asset identity, excluding data loading, React, DOM and browser paint. Five measured trials followed one warm-up per row.

| Front at 1:50 | Median ms | Maximum ms |
| --- | ---: | ---: |
| Retro bathtub, footed-key | 87.4 | 90.6 |
| Futuristic bathtub, reinstalled | 12.9 | 18.5 |
| Realistic bicycle, walk-heel-strike-l | 13.7 | 39.9 |
| Realistic bicycle, parking-raises-wheel | 60.8 | 93.6 |
| Realistic bicycle, parking-settles | 55.8 | 84.3 |

These are separate runs under changing machine load. The maxima are observations, not upper bounds or additive costs. The slower frames exceed 50 ms even without browser paint. Interaction can stall during a cache miss. This test does not measure live browser frame rate, clip interpolation, flicker or 3D rendering.
