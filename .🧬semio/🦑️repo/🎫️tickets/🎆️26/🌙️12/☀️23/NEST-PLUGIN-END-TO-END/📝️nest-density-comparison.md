# Nest density: ours vs Sparrow / jagua-rs

Sources: Gardeyn & Wauters, "An open-source heuristic to reboot 2D nesting research" (arXiv 2509.13329) and the current `main` of JeroenGar/sparrow; jagua-rs (arXiv 2508.08341, abstract only). Ideas only, no code copied, no dependency. Where paper and code differ, the code is given.

## Differences (ours before this round)

| Topic | Sparrow | Ours |
|---|---|---|
| Strip shrink | exploration: fixed 0.1 %; a cut at the middle, everything right of it slides left, overlaps spread through the strip. Compression: 0.05 % falling to 0.001 %, cut at a random x | 0.05–4 % (adaptive ×1.4 / ×0.7, random factor); only parts sticking out past the new end are pushed back, overlaps pile up at the end |
| Failed attempt | infeasible results kept in a pool sorted by overlap; next start drawn with half-normal bias (σ 0.25) towards the best, then two large parts swapped (and parts under the new footprint moved along); weights reset | resume from the least overlapping state up to 4 times with a random swap of two parts of the larger half, then start again from the incumbent |
| Strikes | 3 (compression 5), each after 200 rounds (100) without 2 % progress | 2–3, each after 8–64 passes without 2 % progress |
| Weights | grow ×1.2…2.0 in proportion to the pair's share of the largest overlap; clean entries ×0.95; cap 1e10 | grow ×1.4 for every overlapping pair; decay ×0.95; cap 1e6 |
| Overlap measure | sqrt(pole penetration sum) × (A_a·A_b)^¼, decay δ' = ε²/(2ε−δ) below ε = 1 % of the diameter | same pole sum and decay, but **not** square-rooted: the measure grows quadratically in depth |
| Container overflow | 2·sqrt(area outside)·sqrt(A) | area outside × size × 10 |
| Sampling | 50 container + 25 focused; best 3 refined, then the best again finer | 48 container + 24 focused; only the best refined |
| Refinement | coordinate descent over x, y, both diagonals (and rotation), step ×1.1 on success, ×0.5 on failure, down to 0.1 % | four axis directions, step halved, 25 % → 0.2 % |
| Move order | overlapping parts only, shuffled, re-checked before each move | overlapping parts shuffled at the start of a pass, moved even if meanwhile free |
| Parallelism | 3 workers run the same pass; the best weighted result replaces the state | independent lanes, one per thread |
| Time split | 80 % exploration (shrink, pool), 20 % compression (from the last feasible layout, failures discarded) | one mode throughout |

## Published 20 min, 3 threads, mean of 100 runs (Sparrow)

swim 78.26, shirts 89.66, trousers 91.73, albano 89.47, jakobs1 89.09, shapes0 68.60. The values in our report are higher for some instances (best of runs).

## Measurements

60 s, 1 thread, 1 lane, density in %, one run each (machine shared, so about ±0.5 is noise). Changes are cumulative in this order; a rejected one is not part of the next.

| # | Change | swim | shirts | trousers | Verdict |
|---|---|---|---|---|---|
| 0 | before this round | 73.15 | 86.50 | 89.40 | |
| 1 | square-rooted overlap measure and overflow | 74.58 | 86.35 | 89.86 | kept |
| 2 | cut through the middle, shrink capped at 0.4 % | 74.72 | 86.46 | 90.06 | kept (small; 0.1 % and uncapped about equal) |
| 3 | weights grow in proportion to overlap | 72.23 | 85.59 | 89.44 | rejected (on top of 2 before the cap) |
| 4 | best 3 samples refined, 8 directions, adaptive step | 74.03 | 87.72 | 90.09 | kept |
| 5 | pool of failed attempts, biased to the best | 75.42 | 87.76 | 89.55 | kept |
| 6 | up to 200 passes without progress per strike | 75.42 | 87.88 | 89.08 | rejected |
| 7 | skip parts that became free before their turn | 75.79 | 87.83 | 89.19 | rejected |
| 8 | 24 instead of 12 discs in the overlap measure | 74.02 | 86.36 | 89.50 | rejected |

Stopped after 6, 7 and 8 brought nothing.

Final state (changes 1, 2, 4, 5), with the published values used by our benchmark:

| Instance | Before | After | Published | Gap |
|---|---|---|---|---|
| swim | 73.15 | 75.42 | 79.83 | 5.5 % |
| shirts | 86.50 | 87.76 | 90.92 | 3.5 % |
| trousers | 89.40 | 89.55 | 92.62 | 3.3 % |
| albano | 86.70 | 87.37 | 89.82 | 2.7 % |
| jakobs1 | 88.65 | 89.04 | 89.26 | 0.25 % |
| shapes0 | 64.31 | 65.07 | 69.98 | 7.0 % |

Only jakobs1 is within 2 %.

Not tried: the compression phase (needs a notion of remaining budget, which the deterministic work-unit solver does not have), parallel workers on one state (tried last round in another form, worse), sampling counts 50 + 25.
