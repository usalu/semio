# Reconstruction accuracy on the synthetic orbit, 2026-12-22

## Test

`✏️editor/🧵️reconstruction-session/🧪️tests/🎯️accuracy/🦀️.rs`, thresholds in `🧫️fixtures/🎯️accuracy.json`. It drives `ReconstructionRunJob` (the product entry point) over the 36 committed frames and compares with `🔮️ground-truth.json` after a similarity alignment of the camera centres.

- `example`: the parameters and calibration stored in the synthetic-orbit example.
- `default`: the parameters of a new document, no calibration.
- Independent check: `🐍️accuracy-oracle.ts` (three.js, mathjs) rescored both dumps: 13 of 13 measures agree for each.
- Builds are unoptimised (test profile), so times are far above a release or wasm build and only comparable with each other.

Run (repo root): `sh "T/🐍️cargo-multi-test.sh" semio-s-artifact-remodel-remodeling-session reconstruction_session::tests::accuracy --nocapture`. Oracle: `bun "T/🐍️accuracy-oracle.ts" <dump.json>` with `REMODEL_ACCURACY_DUMP=<prefix>` set on the test run.

## Thresholds

320x240, focal 272 px, cube of half extent 1 seen from about 3.4: one pixel is about 0.011 units and 0.21°.

## Before and after the keypoint coordinate fix

Keypoints of pyramid levels above 0 reached geometry in level coordinates. "Before" is the run compiled before that fix; it panicked at job retirement before the surface measures were printed.

| Measure | Bound | example before | example after | default before | default after |
|---|---|---|---|---|---|
| registered cameras | 36 | 36 | 36 | 36 | 36 |
| rotation error median / max (deg) | max 0.5 | 1.64 / 2.65 | 0.605 / **1.289** | 2.11 / 3.89 | 0.755 / **1.444** |
| camera centre RMSE / max | RMSE 0.03 | 0.070 / 0.131 | 0.0198 / 0.039 | 0.042 / 0.136 | **0.0389** / 0.061 |
| reprojection RMS (px) | 1.0 | 0.80 | 0.705 | 7.56 | **7.78** |
| focal (px, truth 272) | | 272 | 272 | 320 | 269.2 |
| sparse points | | not printed | 2964 (8368 obs.) | not printed | 1206 (5087 obs.) |
| sparse to surface median / p90 | 0.011 / 0.033 | | **0.0193 / 0.0662** | | **0.0151 / 0.0337** |
| dense points | | | 9457 | | 21738 |
| dense to surface median / p90 | 0.022 / 0.055 | | 0.0195 / 0.0428 | | 0.0168 / 0.0362 |
| mesh vertices / triangles | non-empty | | 6656 / 8834 | | 135388 / 181836 |
| mesh to surface median / p90 | 0.033 / 0.1 | | **0.1135 / 0.287** | | 0.0178 / 0.0593 |
| completeness within 0.1 (visible faces) | 0.9 | | 0.9145 | | 0.9994 |
| boundary / non-manifold edges | 0 / 0 | | **3840** / 0 | | **76388** / 0 |

Bold marks a missed bound. No threshold was changed.

## Time and memory per stage (after the fix)

| Stage | example time | example peak heap | default time | default peak heap |
|---|---|---|---|---|
| Ingest | 9.7 s | 11.5 MiB | 8.2 s | 14.3 MiB |
| ExtractingFeatures | 2.4 s | 11.9 MiB | 1.9 s | 15.5 MiB |
| MatchingFeatures | 49.0 s | 23.4 MiB | 51.2 s | 27.3 MiB |
| EstimatingPoses | 4.8 s | 28.2 MiB | 4.8 s | 30.2 MiB |
| BundleAdjusting | 420 s | 71.7 MiB | 727 s | 48.5 MiB |
| DenseStereo (with fusion and surface) | 65 s | 71.7 MiB | 1161 s | 133.6 MiB |
| Products | 0.4 s | 18.9 MiB | 10.9 s | 167.0 MiB |

Heap is what the test thread requested and still holds.

## About the very long "turns"

The full-orbit test steps the job with `INTERACTIVE_LANE_FUEL` (2 000 000 units) and **no deadline**, and counts a turn until the job delivers an outcome. So one turn can run for minutes (420 s to 1052 s above). This says nothing about interactivity: in the product the scheduler also sets a deadline. `no_turn_of_a_short_run_exceeds_the_interactive_ceiling` checks that on a short run (deadline = the fixture's 2 ms target, every step must return within the 8 ms ceiling).

## Cause of the remaining pose and sparse point error

Measured with `🐍️accuracy-causes.ts` on the example dump: an independent bundle adjustment (TypeScript) over variants of the engine's own observations and of ideal ones.

Observation noise under the ground truth cameras: median 0.356 px, 10.0 % above 1 px, 1.6 % above 2 px; it grows with track length (length 2: 1 % above 1 px; length 4 and more: 22 %). Corners sit on marker disc edges and slide as the view changes.

| Variant | rotation max (deg) | sparse median / p90 |
|---|---|---|
| engine solution | 1.29 | 0.0193 / 0.0662 |
| ideal observations | 0.000 | 0.000 / 0.000 |
| ideal, integer positions on the octave grid | 0.18 | 0.0059 / 0.023 |
| Cauchy 0.5 px instead of Huber 2 px | 0.90 | 0.0163 / 0.064 |
| principal point 159.5 / 119.5 | 1.18 | 0.0195 / 0.067 |
| plain subpixel refinement (`cornerSubPix`) | 1.18 to 1.32 | 0.020 to 0.022 / 0.074 to 0.084 (worse) |
| affine patch alignment to the track's middle observation, 23x23 | 0.70 | 0.0087 / 0.026 |
| the same + principal point + Cauchy 0.5 px | **0.255** | **0.0058 / 0.022** |

So every pose and sparse bound is reachable on the engine's own matches.

Ranked causes: (1) observation positions drift between views, (2) loss and pruning too lenient (Huber 2 px, prune at 6 px), (3) half a pixel of principal point convention. Not causes: early stop (200 iterations give the same), small triangulation angles (no track below 2°), integer positions alone.

Window and level choice, keeping the detected position when the alignment fails (rows: with Huber 2 / with Cauchy 0.5 + principal point):

| Policy | rotation max | sparse median / p90 |
|---|---|---|
| base level, no correlation gate | 0.96 / 0.27 | 0.0118 / 0.037 and 0.0070 / 0.031 |
| base level, correlation gate 0.8 (implemented) | 0.99 / 0.27 | 0.0117 / 0.036 and 0.0071 / 0.032 |
| reference octave, gate 0.8 | 1.06 / 0.25 | 0.0126 / 0.042 and 0.0063 / 0.039 |

The window is taken on the full image, not on the reference's pyramid level, because the level variant misses the p90 bound (0.039 against 0.033).

## Implemented here (cause 1)

- `⚙️engine/🌟️feature/🪟️patch-alignment/🦀️.rs`: affine Lucas-Kanade with gain and bias, 23x23 window, reach, area-ratio and correlation (0.8) gates.
- Fixture `🌟️feature/🧪️tests/🧫️fixtures/🪟️patch-alignment.json`, law `🧪️tests/🪟️patch-alignment/🦀️.rs`, independent oracle `🐍️patch-alignment-oracle.ts` (mathjs): 5 of 5 views, position error at most 0.0073 px.
- `⚙️engine/🏭️reconstruction/🎯️track-alignment-stage/🦀️.rs`: runs inside MatchingFeatures after track building. One unit is 4096 pixels of luma, 8 reference patches or one alignment. Resident: one gray frame and the patches of tracks that still have views ahead (about 2 KiB each). A failed alignment keeps the detected position; no observation or track is dropped. There is no per-observation uncertainty in the engine, so those positions rely on the robust loss of the bundle adjustment.

## After causes 1 to 3 (measured 18:07 to 18:40)

Session test binary built at 17:57 (unoptimised): alignment stage, the bundle adjustment changes and the pixel convention change that were live then. The oracle rescored the example dump: 13 of 13 measures agree.

| Measure | Bound | example, keypoint fix only | example, now |
|---|---|---|---|
| registered cameras | 36 | 36 | 36 |
| rotation error median / max (deg) | max 0.5 | 0.605 / 1.289 | 0.193 / 0.281 |
| camera centre RMSE / max | RMSE 0.03 | 0.0198 / 0.039 | 0.0069 / 0.012 |
| reprojection RMS (px) | 1.0 | 0.705 | 0.454 |
| sparse points (observations) | | 2964 (8368) | 2981 (8325) |
| sparse to surface median / p90 | 0.011 / 0.033 | 0.0193 / 0.0662 | 0.0069 / 0.0308 |
| dense points | | 9457 | 10158 |
| dense to surface median / p90 | 0.022 / 0.055 | 0.0195 / 0.0428 | 0.0121 / 0.0310 |
| mesh vertices / triangles | non-empty | 6656 / 8834 | 6644 / 6752 |
| mesh to surface median / p90 | 0.033 / 0.1 | 0.1135 / 0.287 | 0.0225 / **0.201** |
| completeness | 0.9 | 0.9145 | 0.9367 |
| boundary / non-manifold edges | 0 / 0 | 3840 / 0 | **5248** / 0 |

Stage times (example, now): Ingest 13.7 s, ExtractingFeatures 3.6 s, MatchingFeatures with alignment 65.6 s (before alignment 49.0 s), EstimatingPoses 43.5 s, everything from bundle adjustment to meshing is in the DenseStereo row of that log (516.7 s), Products 0.7 s. The machine ran other builds at the same time. Peak heap 29.6 MiB (before 71.7 MiB).

The stage rows of the test attribute a turn to the stage it started in, so a long turn that spans several stages hides the later ones; `RunDriver` turns are unbounded here (no deadline).

### Default parameters after causes 1 to 3 (same 17:57 binary, scored by the run itself and the oracle)

| Measure | Bound | default, keypoint fix only | default, now |
|---|---|---|---|
| registered cameras | 36 | 36 | 36 |
| focal length (truth 272 px) | | 269.2 | 273.5 |
| rotation error median / max (deg) | max 0.5 | 0.755 / 1.444 | 0.181 / 0.423 |
| camera centre RMSE / max | RMSE 0.03 | 0.0389 / 0.061 | 0.0079 / 0.0133 |
| reprojection RMS (px) | 1.0 | 7.78 | **6.14** |
| sparse points (observations) | | 1206 (5087) | 1166 (4821) |
| sparse to surface median / p90 | 0.011 / 0.033 | 0.0151 / 0.0337 | 0.0044 / 0.0141 |
| dense points | | 21738 | 23485 |
| dense to surface median / p90 | 0.022 / 0.055 | 0.0168 / 0.0362 | 0.0074 / 0.0207 |
| mesh vertices / triangles | non-empty | 135388 / 181836 | 118173 / 156644 |
| mesh to surface median / p90 | 0.033 / 0.1 | 0.0178 / 0.0593 | 0.0107 / 0.0293 |
| completeness | 0.9 | 0.9994 | 0.9981 |
| boundary / non-manifold edges, counted by vertex index | 0 / 0 | 76388 / 0 | **68796** / 0 |
| boundary edges, vertices welded by position | 0 | | **2960** |

Stage rows (default): Ingest 11.8 s, ExtractingFeatures 1.9 s, MatchingFeatures 68.9 s, EstimatingPoses 5.9 s, BundleAdjusting 1223 s, DenseStereo and everything after it 856 s, Products 12.7 s. Peak heap 159.6 MiB. Longest single turn without a deadline: 1220 s (bundle), 856 s (dense). Unoptimised build.

### The 6.14 px

Outliers only, and computed correctly (refined focal and distortion, photo pixels): median 0.12 px, p95 0.80 px, 20 of 4821 above 4 px, RMS of the rest 0.37 px. Triangulation and the cleanup looked only at the first 8 observations of a track while the result published all of them; 27 of 1166 tracks are longer than 8 and the bad observations sit beyond that window (one track 110 to 146 px off in frames 29 to 35). Fix: a strict cleanup (tolerance at most 6) examines the whole track and trims it; lenient cleanups are unchanged so that loop closure survives. Law: `a_strict_cleanup_removes_outliers_beyond_the_triangulation_window` with `🧫️fixtures/🪢️long-tracks.json` (sfm crate, 33 passed, 0 failed, 1 ignored). The effect on the default profile is not measured yet.

### The boundary edges

1. The atlas unwrap duplicates vertices along UV seams. Counting edges by vertex index called every seam open. Welding identical positions: example 5248 to 0 (closed), default 68796 to 2960 (one shell, no non-manifold edge). The test and the oracle (three.js `mergeVertices`) now weld before counting.
2. The other 2960 are one rim around the face no camera sees. Hole fill skipped it (loop limit 512) and interactive pipelines also skip the close fallback. Fix: with `guarantee_watertight` the hole fill has no loop limit. Not measured yet.

### Example mesh p90

0.201 against 0.1 on the 17:57 binary. Surface changes landed after it; not measured yet.

### Turn lengths under an interactive deadline

The first turn check gave the run a clock that never moved, so no deadline could expire; its numbers (longest 121.8 s in pose estimation, short orbit) only show that one engine unit can be that long in an unoptimised build. The test now uses a wall clock and has not been run since.
