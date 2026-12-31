# 🚀️ Report speed-3: axonometric depiction

## Verdict
- No drawing changed: **62 of 62 byte-identical** SVGs (14 vegetation, 8 humans, 7 objects, 6 animals, 6 furniture, 6 components, 5 vehicles, 5 appliances, 4 machinery, 1 house; views light/dark solid and line, thermal, forces, moments).
- The two plants of the task now finish: norway-maple dormant 9.6 s → 1.6–2.6 s, small-leaved-lime flowering (never finished) → 1.5–2.1 s. The 62 drawings together: 127 s → 45 s.
- **Targets not fully met.** The densest plants stay far above 3 s, and resident memory is above 500 MB for heavy plants.

## Before / after
Native bun 1.4.2, 1:50, light-solid. Machine shared (load 9–47, up to 6 GB swap): times vary by several times, compare rows, not absolutes. MB = resident size of the whole process (season transform and evaluation alone take 220–500 MB).

| drawing | time before → after | MB before → after |
| --- | --- | --- |
| norway-maple dormant (848 solids) | 9.6 s → 1.6–2.6 s | 900 → 540–760 |
| small-leaved-lime flowering (1438) | stopped above 1.5 GB → 1.5–2.1 s | >1500 → 710–750 |
| lombardy-poplar full-leaf (1168) | 6.5 s → 2.1–3.0 s | 1327 → 650–720 |
| common-ash dormant | 3.1 s → 1.8 s | 831 → 502 |
| agave spring-growth | 4.6 s → 1.6 s | 357 → 348 |
| honey-locust (authored) | 6.9 s → 4.5 s | 748 → 172 |
| used-mixing-console | 9.2 s → 2.7 s | 267 → 156 |
| corner-football-house | 51 s → 9.3 s | 734 → 292 |

## All seasonal stages
- First sweep (363 stage drawings, progress 0.5, one process per plant, loaded machine, before the last hidden-line change): median 1.0 s, p90 2.5 s, 344 under 3 s, 184 under 1 s.
- 18 plants were stopped by the memory warden part way through that sweep (all stages in one process); their stages were then drawn one by one.
- **Still slow** (second pass at load 20–47, wall time): weeping-willow 21–63 s, sycamore-maple flowering 49 s / other stages 11–26 s, fig-tree 12–22 s, european-larch 7–12 s, field-maple, multi-stem-birch, norway-maple other stages 4–10 s. Several stages were stopped by the warden, so they have no number at all.
- Cause (weeping-willow leaf-out): 1.1 million triangles from 680 solids (276 repeated leaf-cluster ellipsoids = 1.0 million, about 3600 each); 16 s processor time of 34 s wall.

## What changed (`🎨️depiction/🧊️axonometric`)
- `📐️visibility`: cells list occluders nearest first and queries stop behind what they ask about; a triangle covered by one nearer triangle is dropped at once; pieces are cut in reused typed buffers only by occluders that reach into them (`Polygons`, `fragmentsInto`); hidden-line intervals are merged as found and stop at full cover.
- `🟦️.ts`: the fragments of a part are merged into outlines after its last triangle; edges per part and crossings per pair of parts are tested and dropped as found (no candidate list).
- `🧭️edges`: typed welding and edge tables; crossing test without allocations, sorted along the most selective axis; seam planes in typed tables; `partEdges`, `joinFinder`.
- `🖇️stitch`: numeric point tables instead of string keys.
- Not done: tessellation by paper size (the chord is already 0.04 mm; coarser leaves would break identity), screen tiles.

## Tests
- axonometric visibility 10/10 and depiction 18/18 on the final code; projection, exports, lazy passed on the code before the last hidden-line change.
- New scenario `cost-axonometric` in `🧪️tests/🚀️season-performance` (+ fixture, python oracle): maple dormant and lime flowering within 12 processor seconds, progress only rises, abort stops at the given step. Season performance 10/10.
- **Type check not run:** `repo typecheck` waited 28 min for 6.8 GB (more than the host can provide) and gave up (blocker g1-m03-620).

## Open
- Dense crowns need less geometry: tessellate repeated leaf ellipsoids by their smaller radii (0.02 mm agreement instead of identity), or draw them as flat leaf outlines. That is the only large lever left (triangles 3–5 times fewer).
- Cancellation is checked between parts and every 400 triangles; a single large union or crossing pair is not interruptible.

## Tools
`T/scripts/speed-3/`: `one.ts` (one drawing: time, memory), `cmp.ts` + `cmp.sh` (SVG hashes of two source sets), `pre.ts` (loads a frozen module tree), `sweep.ts`, `run.sh`. Paths inside point at the session scratchpad `speed3/`.
