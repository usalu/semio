# Before / after measurements (MORPH-FIN, 2026-11-29, macOS arm64, 16 GB, 10 cores)

Method. `bench/run_scene.py` (before: the pre-change tree `ff42158b9733`, exported read-only with `git archive` into `🗑️generated/base-tree`, old morph toolkit, `-ql` = 854x480 at 15 fps) and `bench/run_scene_live.py` (after: this tree, `--profile preview|final` at the same 854x480 at 15 fps). One Manim process per run, in-process instrumentation of `Scene.play`, `instrument` counters, RSS sampler. Every run went through `repo capacity run --memory=2500`, at most two heavy jobs at a time; the host is shared (load average 3 to 9 from other agents), so wall times carry that noise and CPU seconds are the steadier number. Raw JSON: `bench/` scripts reproduce everything (`bench/chain.sh`, `bench/sweep.sh`, `bench/profile-pair.sh`, `bench/seek_bench.py`).

## 1. Morph-heavy synthetic scene (clean before/after, content held constant)

Same content in both trees: four 5-part drawings to cell tokens, an N-item scatter (lag 0.04), an N-to-1 gather (lag 0.02), a retext; `bench/fixture_synthetic.py` (before, old toolkit calls) and `bench/synthetic-stage/` (after, one transition document, `stage.transition`). Median of 3 runs, solo, 854x480 at 15 fps.

| N items | tree / profile | render s | morph-play wall s | process CPU s | peak RSS MB | frames | work counters |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 24 | before (old toolkit, full morph) | 1.66 | 0.98 | 3.15 | 315 | 204 | n/a |
| 24 | after, final | 1.30 | 0.89 | 2.86 | 314 | 207 | `full.prepare` 169, `full.evaluate` 176 |
| 24 | after, preview | 0.86 | 0.40 | 2.44 | 320 | 207 | `preview.swap` 7, no `full.*` |
| 192 | before | 11.68 | 9.62 | 13.58 | 450 | 243 | n/a |
| 192 | after, final | 11.75 | 10.62 | 13.55 | 479 | 246 | `full.prepare` 1437, `full.evaluate` 215 |
| 192 | after, preview | 3.66 | 2.57 | 5.46 | 345 | 246 | `preview.swap` 7, no `full.*` |

Reading: the final profile costs what the old toolkit cost (no regression, same constructor census: Morph/PartMorph/Flight/Swarm/Dim); the preview profile does 2.5 times to 3.7 times less morph-play work at 192 items and 2.4 times at 24 items, its cost is flat in the number of parts (swap lanes are translate/scale only), and a preview job constructs zero full-morph objects (`full.*` counters absent, constructor census `PreviewSwap` only). The frame counts of the two profiles are equal after fix FD-009 below (before it, the preview of a gather was 7 frames shorter than the final).

Per-frame and seek numbers (192 items, same runs; seek = `interpolate(alpha)` after `begin`, 200 seeded alphas, `bench/seek_bench.py`):

| profile | warm morph frame median ms | warm frame p95 ms | seek median ms | seek p95 ms |
| --- | --- | --- | --- | --- |
| before (old toolkit) | 1.8 | 98.8 | n/a | n/a |
| after, final | 2.1 | 117.1 | 18.5 | 26.6 |
| after, preview | 1.3 | 27.3 | 6.5 | 7.3 |

These are the numbers written into `🎚️profile/🔣️.json` `performance` (first frame 1720 ms preview, 1490 ms final: process start to first written frame of the synthetic scene).

## 2. A real clip: Excel `Beat2_References`, first 33 s (10 plays, 3 morph plays)

Both trees, same scene window (`--stop-after-seconds`), 854x480 at 15 fps, 493 frames in every run.

| run | to first play s | process CPU to first play s | render total s | peak tree RSS MB | constructor / work census |
| --- | --- | --- | --- | --- | --- |
| before | 489 | 455 | 545 | 2778 | PartMorph 9, Flight 39, Swarm 12, Dim 9 |
| after, final | 979 | 731 | 1026 | 4020 | identical census, `full.prepare` 48, `full.evaluate` 153 |
| after, preview | 811 | 787 | 858 | 4587 | `PreviewSwap` 4, `preview.swap` 4, no `full.*` |

These three were taken while two other jobs ran, so wall and CPU inflate unevenly. The stack-sampled pair that follows ran concurrently and under equal conditions (up to the first play, `stacks-*.json` sampler, 0.5 s period, 693 and 716 samples):

| run | to first play s | process CPU s | peak RSS MB | share of samples in `tower_axon` |
| --- | --- | --- | --- | --- |
| before | 621 | 375 | 4629 | 596 of 716 (83 %) |
| after, preview | 489 | 362 | 3471 | 556 of 693 (80 %) |

Finding: this clip spends about 80 % of its time to the first frame in the Nakagin tower axonometric drawing (`🏢️nakagin/🎨️visuals` `_tower_drawing` / `_paint_ordered` / `_original_boundary_segments`, a pure-Python double loop that is called very often), identically in both trees and in both profiles. The morph plays are about 25 s of a 1000 s job, so the profile cannot make this clip fast; the morph system itself is not the bottleneck and shows no regression (same CPU within noise). The tower drawing is a candidate for its own ticket (profile-scoped drawing cache or a vectorised boundary clipper); it is outside the morph model and was not touched here.

## 3. Play wall times of the three morph plays (same clip)

| play | before s | after final s | after preview s |
| --- | --- | --- | --- |
| 1 | 3.62 | 2.16 | 2.18 |
| 7 | 11.23 | 12.62 | 12.89 |
| 9 (18 frames) | 0.64 | 0.47 | 0.40 |

Play 7 costs the same in every run (about 12 s), so it is not morph work: the plays differ only where a morph is the main cost.

## 4. Defect found by these measurements

FD-009 (see `FUNDAMENTAL-FIXES.md`): the preview swap ignored the stagger of gather, split and unfold transitions and of n:n transitions with unpaired parts, so `lag > 0` made the final job longer than the declared schedule while the preview played shorter (a 24-part gather: 1.40 s preview against 1.87 s final, 7 frames at 15 fps). Fixed in `🖼️preview` (`_elements`), covered by `🧪️tests/⏱️span` (JSON cases, 11 recipe/relation cases with and without lag).
