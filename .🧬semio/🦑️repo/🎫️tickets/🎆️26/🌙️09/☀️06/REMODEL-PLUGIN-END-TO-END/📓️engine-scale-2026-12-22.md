# 📸️ Engine scale: full-size photos, memory, step length, dense speed

## Limits before and after

| Item | Before | After | Measured |
|---|---|---|---|
| Resident frames at ingest, 100 frames 1600×1200 | all resident, 732 MiB | 256 MiB frame budget, others read again | peak 249 MiB, longest step 3.4 ms, 2048 keypoints per frame |
| Still import | refused above the interactive pixel limit | `MAX_STILL_PIXELS` 7,680,000, frame long edge 3200 | import laws |
| 30 photos 1600×1200, rendered with detail, noise, blur, exposure change, no calibration | (enlarged variant) 0 cameras | 30 cameras, 1352 sparse, 14,369 dense, 128k triangles, peak 577 MiB | total 476 s, longest dense step 55 ms (loaded machine) |
| Dense stereo of that run | 655 s, longest step 179 ms | 344 s, longest 55 ms | homography warp for undistorted lenses, duplicate neighbour hypotheses skipped |
| One dense view took one turn | 194–435 s without yield | a preview and turn end at every percent | run-job `report_dense_progress` |
| PatchMatch allocations and lens inversions | per hypothesis | ray table per view, stack windows | dense laws |
| Fused mesh bias under masked depth pixels | median 0.0387, p90 0.249 (example) | plane fit over surrounding samples | accuracy passes, mesh p90 0.0953 |
| No camera placed | run finished as done | fails with `noCameraRegistered` (en, de); a3749 owns it now and added `fewCamerasPlaced` | session laws |

## Keypoints

Kept: pyramid down to a 100 px long edge, unused level quota passes to coarser levels, verification and SfM tolerances grow with the median keypoint octave. Rejected by measurement: adaptive non-maximum suppression (24 instead of 30 cameras), a relative response floor (no gain), sampled matching windows (a fine-texture depth law fails). The verification inlier share is unchanged.

## Memory budget (installed 2026-12-23)

Engine alone, counting allocator, peak MiB while working (laws `memory_budget`, ignored, ceiling 200 MiB; run-job decode buffers and the document are not counted).

| Stage | 30×1600×1200 before → after | 60×1920×1080 before → after |
|---|---|---|
| Ingest | 220 → 44 | 253 → 48 |
| Features | 287 → 111 | 329 → 124 |
| Matching | 255 → 79 | 337 → 132 |
| Poses and bundle | 242 → 66 | 292 → 86 |
| Dense | 374 → 125 | 454 → 195 |
| Fusion | 474 → 150 | 582 → 184 |
| Surface and clean | 269 → 121 | – → 135 |
| Texturing | 295 → 147 | 368 → 174 |

"After" includes all-view depth. Changes: resident frames 256 → 48 MiB, depth maps 8 bytes per pixel (packed normal and confidence), texture views reduced to a 64 MiB budget, frames released before fusion.

## Silent caps (installed 2026-12-23)

- Depth views: was 36 evenly spaced (hard maximum 48). Now every registered camera except near-duplicates; above 150, chosen so every sparse point is seen by 3 views. All depth maps together stay below 14 M pixels (larger runs use smaller dense views). "Depth from {0} of {1} photos" / "Tiefe aus {0} von {1} Fotos".
- `dense.max_points` is now read; default 500,000 → 100,000 (1.2 MB of f32 positions plus colours; not stored packed). Thinned evenly and reported ("Dense cloud thinned to {0} of {1} points …", en and de).
- 30-photo scene with a 500,000 limit: dense cloud 19k → 470k points.
- Stored-photo byte limit: the engine's reload decodes through `frame_ingestion`; it has no limit of its own.

## Frame selection by movement (installed)

A frame whose median patch displacement against the last kept frame of its stream is below 0.5 % of the width is not kept; the sharper of two such frames stays. Off for motion runs. Dense source views from the same place (closer than 1 % of the scene depth) are passed over. Run messages "Frame {0} skipped: no movement" and "{0} frames without movement skipped" (en, de).

## Short of memory (installed)

The engine asks for each stage's working memory when the stage begins and for 8 MiB before every other unit (`try_reserve`, given back at once). A refusal ends the run with "Not enough memory: the next step needs {0} MB more …" (en, de). This is a headroom check, not a guarantee: the per-stage amounts are estimates, and a single allocation larger than what was asked can still abort. The run-job mapping to the message has no law of its own.

## Live-tree acceptance after frame selection (before the low-memory change)

- 30 photos 1600×1200 at the 100,000-point default: 30 cameras, 2,975 sparse, 79,493 dense, 134,846 triangles; passed. Dense stereo 242 s and fusion 96 s on a loaded machine, longest dense step 31 ms, fusion step 66 ms.
- `photos_of_more_pixels_place_the_cameras_at_least_as_well`: now passes (30/30 at both sizes; worst step deviation 0.0088 at 320×240, 0.0008 at 1600×1200).
- Memory laws pass: peak 135 MiB (30 photos), 194 MiB (60 frames, in dense).
- feature 36, mesh 51: pass.

## Checks with the low-memory change

reconstruct 27, engine 25 (11 ignored), session 30 (2 ignored): all pass. dense 26 passed with frame selection. Accuracy and the turn law are reported by ac55985792e534cd4, who owns them now.

## Still limited

- A five-fold enlarged 320×240 photo (no detail below 5 px) places at most 5 cameras.
- Bundle and track caps belong to sfm; `MAX_STILL_INPUT_BYTES` and `MAX_JPEG_COMPRESSED_BYTES` belong to the import owner.
- No parallel dense units (the run is one job); no wasm `simd128` work; wasm component not built or timed here.
- Dense default long edge stays 640 (533×400 for 1600×1200 photos).
- Changed outside the assigned folders: feature detectors and their laws, engine `🦀️.rs` and images (still limits), mesh law step bound (carving visits each point once), session run-contract.

## Commands (repo root, `SEMIO_UNIT_CACHE_REMOTE=off`, `T` = this ticket, `p` = `semio-s-artifact-remodel-remodeling`)

```sh
sh "$T/🐍️cargo-multi-test.sh" "$p-feature $p-dense $p-reconstruct $p-engine $p-mesh" --skip accuracy::
sh "$T/🐍️cargo-multi-test.sh" "$p-session" --skip accuracy::
sh "$T/🐍️cargo-multi-test.sh" "$p-engine $p-session" thirty_photographed accuracy:: --include-ignored --nocapture
sh "$T/🐍️cargo-multi-test.sh" "$p-engine" stay_within --include-ignored --nocapture
sh "$T/🐍️cargo-multi-test.sh" "$p-engine" photos_of_more_pixels --include-ignored --nocapture
```

## Dense speed, dense preview, component optimization (2026-12-23)

### Dense stage (native debug probe `probe_the_time_of_one_small_view`, 320×240, 3 sources)

| Variant | Time per map | Depths within 1 % |
|---|---|---|
| Before | 3.39 s (96,088 units) | 15,744 |
| Early give-up, full 7×7 window, larger units | 1.43–1.51 s | 15,785 |
| + checkerboard window (radius 3, the default) | 0.86–0.93 s | 15,762 |

- A hypothesis that cannot beat the best cost however the remaining views score is given up (exact, no result change).
- A window of radius 3 takes every second pixel in a checkerboard. Every other radius stays full (the engine clamps the radius to 4; the checkerboard at 4 gave a median depth error of 0.0311 against the sphere law's 0.030). Dense crate: 27/0.
- One engine unit now holds 4,096 window samples (about 54 pixels for three sources) instead of 648 (1–4 pixels).
- 3.7–3.9× natively; the 5× target is not reached and the browser is not measured. `simd128` is not enabled (no function-scoped version written yet).

### Preview during the dense stage
- After each finished depth map (at most 48 publications per run) the run publishes a growing sample (≤ 8,192 confident points) as `replace-dense`; "Dense points" counts it up and becomes the fused count at fusion.
- After the sparse reconstruction is normalized, cameras and sparse points are republished (trace and provisional view), so preview and result share one frame.

### Component build: compute-heavy crates at opt-level 3
- A workspace declares `[workspace.metadata.semio.compute] packages`; `renderCargoProfileConfigurationV1` gives exactly those `profile.release.package."<name>".opt-level=3` for release wasm components. Remodel declares 21 crates. Law: `🏗️build/🎚️mode/🦀️profile/🧪️tests/🧮️compute/🔣️.json`; TS profile suite 25/25. Rust twin not compiled. Effect on speed not measured.

### Still open
- Turn law (ticket queue, math crates at opt-level 2 through `[profile.dev.package.*]`): 12 of 25,792 turns ≥ 8 ms, longest 14.8 ms. An earlier run had one FusingVolume turn of 16.19 ms over the cap (unit not identified), so the cap has little margin.
- Run fixture: the republication after normalization adds 8 cameras + 804 points to the evaluated trace elements (orbit-short 45,507 → 46,319; synthetic-orbit 265,185 → 268,627, derived the same way).

### Open verification (2026-12-23, 11:45)
- The run fixture values 46,319 and 268,627 are not verified by a run. Three later session runs did not reach the tests or left no result: the framework did not compile (`semio-os-kernel`: `OwnedAdvanceSelection`; then `semio-plugin-window-transient`: unlinked `semio_plugin_tool_run`).
- To verify: `export SEMIO_UNIT_CACHE_REMOTE=off; sh "$T/🐍️cargo-multi-test.sh" "$p-session" the_run_matches_the_language_neutral_fixture`
- The editor-crate tests `the_uncalibrated_orbit_places_every_camera`, `an_unregistrable_capture_completes_without_cameras` and the picker test have no result recorded here.
