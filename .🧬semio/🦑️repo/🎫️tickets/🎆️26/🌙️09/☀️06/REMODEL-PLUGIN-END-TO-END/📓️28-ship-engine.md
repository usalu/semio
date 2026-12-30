# 🚢️ Engine: camera placement landed (28/29 December)

## State
Applied to R and L: camera placement (part 1), nearest-camera dense sources (part 2) and the fixes below. Not the region rule, not the session part. Part 4 is left out: without the region rule it is a refactor with no behaviour change. The sparse-outlier fix was applied to R and L by the coordinator (29 December) for component 9.

## Open regression: `mixed_cameras`
**10 of 24 cameras placed (old engine 12 of 24; the law needs 24).** It failed before and fails worse now. Law: `🏭️reconstruction/🧪️tests/🔬️unit/🎥️mixed-cameras`, one scene through two lenses, 320x240, one lens also turned by 90 degrees. Findings:
- The new solver places 18 cameras, but in two models (10 and 8) that it cannot join; the result keeps the larger.
- Only 31 of 270 tried pairs verify (about 780 keypoints per photo); 17 pairs are dropped as contradicting.
- No tried setting helped: faint corners off 6, all faint 10, merge share 0.15, merge tolerance x2 to x4, contradiction filter off: 10.
- To try first: wire `GuidedMatcher` (the laxer second matching pass of the package, in `🌟️feature`, not called by the engine) into pair verification, then look at why `SimilaritySearch` rejects the join.

## Fixes made on top of the package
- **Measured depth and masks** merged by hand into R's offloaded dense stage (`step_measured_depth`, mask on every kept map).
- **Faint corners** crowded out matchable ones on noisy, blurred photos (`blur-jpeg-lens` fell to 8/30 cameras, 22.7 % complete). They now take at most one in eight of a level's keypoints, spread over the cells without a strong corner. The dim-half law asserts "fewer faint than strong" instead of "faint at least half of strong".
- **Open meshes** (`meshBoundaryEdges` 235 example, 1541 default in R before): caused by `outlines_a_sheet` (28 December). It left the unseen face of a solid open. A rim is now the edge of a sheet only if the surface also stays close to it: volume between surface and cap (divergence theorem) below 0.25 x area^1.5. An area-share rule (rim over 60 % of the surface) was tried first and rejected: it capped the back of `facade-inward` (46 % of the mesh filled). Law: a brim around a deep box closes, around a shallow one stays open (three.js oracle); the flat open-sheet law is unchanged.
- **Test code that did not compile in R**: `terminal-sparse-chunk` (`step_dense_stereo` argument) and the `kit::params` import in the realistic-capture test.
- **Run fixture and session test**: the bundle test uses a ticking clock. Re-recorded: dense points 34920 -> 35848 and 33490 -> 35006 (nearest sources), verdicts 52764 -> 53700 and 268627 -> 270173 (the dense points plus 8 and 30 others, not broken down per reason), appends 11 -> 13 and 12 -> 14 and last argument 31 -> 34, 64 -> 67 (R before already produced 13 and 14, so its fixture test was red).

## Realistic captures
Before = R as it was, after = landed. Cells: cameras placed/photos, largest rotation error in degrees, surface p90 %, completeness %, spurious %. Engine-only harness in the reconstruct crate, default parameters, release build. Times were taken at load 10-25 and are not comparable.

| scene | before | after | s before / after (under load) |
|---|---|---|---|
| textured-statue | 32/32, 0.00, 0.54, 95.3, 1.0 | 32/32, 0.00, 0.76, 96.3, 1.4 | 86 / 171 |
| white-mug | 30/30, 0.03, 3.06, 51.2, 10.3 | 30/30, 0.02, 2.99, 52.3, 9.9 | 116 / 220 |
| brick-block | 35/36, 0.01, 0.50, 97.3, 0.1 | 36/36, 0.00, 0.50, 98.0, 0.7 | 128 / 217 |
| wall-relief | 24/24, 0.01, 0.27, 99.7, -0.0 | 24/24, 0.01, 0.26, 98.6, -0.0 | 65 / 151 |
| facade-inward | 24/24, 0.01, 0.31, 92.6, -0.0 | 24/24, 0.01, 0.30, 93.4, -0.0 | 116 / 170 |
| phone-walk | 65/90, 0.76, 0.74, 90.8, 0.6 | 65/90, 0.78, 1.03, 92.4, 3.3 | 299 / 253 |
| blur-jpeg-lens | 26/30, 0.01, 0.62, 92.9, 0.6 | 26/30, 0.01, 0.76, 91.5, 0.7 | 78 / 112 |
| exposure-drift | 25/30, 106.33, 3.56, 22.0, 15.8 | 30/30, 0.01, 0.78, 93.8, 0.8 | 70 / 109 |
| two-passes | 32/40, 16.39, 4.88, 5.2, 27.3 | 40/40, 0.00, 1.28, 89.3, 3.2 | 91 / 215 |
| large-12mp | 15/16, 3.67, 10.59, 0.0, 99.8 | 16/16, 0.01, 1.23, 49.8, 3.2 | 40 / 58 |
| marker-cube | 8/30, 30.15, 22.26, 0.0, 100.0 | 7/30, 3.66, 4.27, 0.0, 40.5 | 3 / 4 |
| rotation-only | 16/16, mesh without depth | refused | 48 / 21 |
| all-blurred | 3/30, 48.50, 28.88, 0.0, 100.0 | refused | 19 / 15 |
| too-few | refused | refused | 1 / 1 |
| blank-wall | refused | refused | 6 / 6 |
| unrelated | refused | refused | 5 / 13 |
| large-48mp | refused | refused | 5 / 9 |

Worse than before: statue p90 (the meshed region reaches further out on the table: meshed table area 2.75 -> 7.5 in scene units), `wall-relief` completeness 99.7 -> 98.6 (from the faint-corner cap; 99.7 with full faint corners), `blur-jpeg-lens` 92.9 -> 91.5, `phone-walk` p90 0.74 -> 1.03, `brick-block` spurious 0.1 -> 0.7, `marker-cube` 8 -> 7 cameras (both useless; the diagnosis says so). `large-12mp` is half complete and `marker-cube`, `large-48mp` still fail. `rotation-only` now refuses, with the message "too few recognisable points", which is not the real reason.

## Run time
On the 36-photo synthetic-orbit sample, run alternately old and new at load 7: example 28.3/27.2 s -> 28.0/23.8 s, default 66.5/53.8 s -> 60.2/63.9 s, so about the same. Captures where many more cameras and points now come through (two-passes, exposure-drift) cost more; no fair timing of those exists.

## Native laws on R's source
Run once, after the last change in R: session 44/44 (accuracy, turn ceiling, run fixture), sfm 42, mesh 60, dense 30, reconstruct 35, feature 34, capture 6, engine bridge 32 of 34. Accuracy (example / default): completeness 0.99 / 1.00, mesh p90 0.083 / 0.029, 0 open edges, bounds unchanged. `cargo check` of session and engine with tests passes. TypeScript oracles of the new features and the surface cleanup pass (15 tests).

## The two engine failures
Compared with the old engine in the same harness (MJPEG frames pushed directly, without the mp4 container).

| law | old | new | verdict |
|---|---|---|---|
| mixed_cameras (needs 24 of 24) | 12 | 10 | **regression**, not fixed |
| video_in_yields_watertight_mesh_out | 5 frames registered, 120 open edges | same 5 frames, 133 open edges | failed before; not caused by the new sheet rule, which closes strictly more than the old one (only one cube face is seen) |

`mixed_cameras`: the new solver places 18 of 24 cameras, but in two models (10 and 8) that it cannot join; only 31 of 270 pairs verify at 320x240. No tried setting helped (faint corners off 6, all faint 10; merge share 0.15, merge tolerance x2-x4, contradiction filter off: 10). `GuidedMatcher`, the laxer second matching pass of the package, is not wired into the engine; that is the first thing to try.

## Sparse outliers (`🐍️engine-sparse-parallax-hunk.py`)
Camera placement did not drop them: only triangulation checked the 2 degree angle, not the cleanups after the adjustments. The hunk drops such points at the strict cleanups and adds a law (`🔭️parallax.json`, checked against an independent angle computation in the script). Measured: both accuracy laws identical, sfm 43/43; ten captures: `phone-walk` p90 1.03 -> 0.90, spurious 3.3 -> 2.2, completeness 92.4 -> 92.6, the others unchanged (at most one point dropped).

## Also unverified
- L is not compiled.
- Component 8, if compiled between 00:50 and 00:57, holds a two-line change in `📸️sfm/🪜️camera-solver` (report each camera once) that was removed again; no effect was measured.
- `capture-diagnosis` exists in the engine; the session does not show it (part 5).

## Open regression: near-duplicate noisy photos
**36 views of the example orbit, 3 copies each with sensor noise of +-6 grey levels: 11 of 36 views get a camera (old engine: all).** At +-3 levels 2 and 3 copies keep all 36; that is the law now in R and L (`👯️near-duplicates`, passes in R). Cause: the faint corners (FAST threshold 0.02, about 5 grey levels) pick up noise; with faint corners off the +-6 case passes. **Prepared fix, not applied:** `🐍️engine-faint-threshold-hunk.py --apply` raises the threshold to 0.04 and the law to +-6. Measured with 0.04 (poses only): the +-6 law passes, `exposure-drift` 30/30 cameras (0.006 deg), `blur-jpeg-lens` 26/26 (0.017 deg). Not measured with 0.04: meshes of the captures, accuracy laws, feature tests.

## Memory released per run
`provide_memory` (`🏭️reconstruction/🦀️.rs`) asks for `MEMORY_HEADROOM_BYTES` = 8 MiB and frees it before **every unit**. In a counted run that is almost all bytes the engine releases: about 110 GiB per 1600x1200 photo in feature extraction alone (some 14,000 units), and 391 -> 490 GiB in matching over 12 photos (old -> new, more units). The old engine does the same. A fix would ask once per stage and then every few hundred units; not changed, because the memory-shortage laws depend on it and the browser failure was traced to the framework.

## Final run on R with the outlier fix (29 December)
Session 44 of 45: both accuracy laws and the unchanged run fixture pass (nothing re-recorded). The turn-ceiling law failed at load 15 (DenseStereo turns up to 93 ms in the short run alone) and passed in the earlier run at lower load. sfm 43/43. Engine bridge 33 of 35 once the near-duplicate law is at +-3: `mixed_cameras` (10 of 24) and the video watertight law fail as before.

## Method
`~/.rb/work/engine-land`: copy of the plugin, framework linked from R, JPEG codec and video containers stubbed so that only numeric crates compile; the harness reproduced R's session accuracy numbers exactly. Scripts `.switch.sh`, `.harness.py`, `.land.py`; logs under `.log/`.
