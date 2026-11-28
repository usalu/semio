FINAL (2026-11-28 02:32: `english-oak` rewritten and proven; every pose GLB is at most 6.29 MiB (was 8.09, target 7.6, budget 8); silhouette guard unchanged to the digit (13.1 mm at 1:50, limit 15); gate, scan, guard, three-views sweep, check CLI clean, matrix 252 cells 0 fail, single-asset `🧊️model-catalog` 3 passed of 3 inside a 3600 MB grant; no test, budget or rule touched)

# 🌰️ Closing Lane CL-T6: English Oak

Paths: `S` = `🎓️teaching/🏛️architecture/🧍️staffage`, `U` = this ticket folder, `W` = `U/🧰️matrix/CL-T6` (tools and ops, kept), `GEN` = `U/🗑️generated/matrix/CL-T6` (deleted with this report; every number below was read there in a log of a run that ended by itself). Every measuring run went through `repo capacity run` (`W/q.sh`), at most two requests at a time.

## 1. Result

File: `S/🗂️catalog/🌳️vegetation/english-oak/🔣️.json`, digest `e2d3769429e0b1e9` -> `3e2931bf7a8453e5`, 20,332,472 -> 17,655,242 bytes. Line in `U/requests.md`: `CL-T6 rewrote english-oak at 2026-11-28 02:16:15`.

| | Before | After |
| --- | --- | --- |
| GLB per pose (MiB): `calm`, `windy`, `storm`, `wet-snow` | 8.07, 8.09, 8.07, 6.92 (largest 8,478,328 B) | 6.26, 6.29, 6.25, 5.09 (largest 6,600,512 B) |
| GLB of `calm`: JSON chunk / binary | 3,498,700 / 4,966,308 B | 2,967,308 / 3,598,184 B |
| JSON of `calm`: meshes / accessors | 2,004,527 / 421,521 B (3762 accessors) | 1,581,539 / 308,647 B (2839 accessors) |
| Body triangles (1:50, 1:100, 1:200, 1:500) | 186,388 / 85,124 / 19,696 / 7,750 | 68,624 / 32,600 / 10,940 / 4,864 |
| Thermal triangles | 297,380 / 182,580 / 81,008 / 26,726 | 180,160 / 132,456 / 73,388 / 23,584 |
| Structure triangles | 94,580 / 75,348 / 45,462 / 34,416 | 78,734 / 66,318 / 43,444 / 33,456 |
| Solids (body, structure) | 520 / 348 / 111 / 70 and 334 / 317 / 112 / 72 | the same: no solid added, removed or merged |

Silhouette guard, bounding box, IoU and largest boundary distance per view (elevation, front, plan), measured on the file before and on the written file: identical in every digit. 1:50 13.1 / 13.1 / 13.1 mm (limit 15); 1:100 26.3 / 24.0 / 26.3; 1:200 50.3 / 48.0 / 50.3; 1:500 114.1 / 59.3 / 131.3. IoU 0.9980 / 0.9982 / 0.9977 at 1:50. No drawing was touched.

## 2. Cure

The oak is hand-authored polyhedra (wood, twigs and foliage masses), not convex lobes, so the beech method of CL-T4 (`crown.ts`, convex hulls of outline points) does not apply. The cure is the same idea carried to non-convex solids, with lane CL-T5's `thin.ts` (snapshot of 01:22 in `W`), unchanged, at its defaults (`--error 1 --share 0.1 --volume 0.8`):

- A corner point is merged into a neighbour (no corner point moves, none is added) only where, in each of the three guard views, the facets around it cover the same patch before and after, or lie with a margin of one cell (0.06 mm of paper) where other solids cover the view. So no step changes the union of the outlines. The tool's own check afterwards: cells whose coverage differs, body, all four scales, all three views: 0.
- Every corner point taken away stays within 1 mm of paper of the new facets (largest: 50.0, 99.8, 195.3, 294.2 mm in the world at the four scales) and within a tenth of the radius of its mass; every solid keeps at least 0.8 of its volume and stays a closed shell the kernel accepts; corner points under a transpiration outlet (`^th-transpiration-`) stay.
- Body: 1:50 94,234 -> 35,352 corner points (17,696 merges that cover the same patch, 41,186 where other solids cover); 1:100 43,258 -> 16,996; 1:200 10,070 -> 5,692; 1:500 4,015 -> 2,572. All 520 / 348 / 111 / 70 solids thinned.
- Structure members (`^member-`, no guard view shows them, rules of shell, tolerance and volume only): 34,310 -> 18,464, 29,238 -> 20,208, 7,368 -> 5,350, 3,564 -> 2,604 facets.
- Thermal follows by itself: its regions reference the body solids (`of`).
- One decision (en, de) added to the volumes of every scale. Ops: `W/ops/english-oak.json` (thin ops of body and structure plus `W/ops/english-oak.text.json`), applied by `W/facet.ts`.

Why the JSON shrank too although no solid was merged: with fewer and less repetitive facets the writer's topology sharing splits fewer solids into primitives of their own (3762 -> 2839 accessors), which is where the 0.42 MB of mesh JSON went. Merging twigs into fewer solids was not needed and not done: the kernel accepts one outward shell per polyhedron, so a merge would need a true union of the shells.

## 3. Proofs

All on the trial copy `3e2931bf7a8453e5`, which the catalog file equals byte for byte (checked again at 02:32).

| Proof | Result |
| --- | --- |
| Light proof before the write (`W/light2.sh`, 02:10) | PASS: budgets OK, GLB default pose 6,565,520 B, gate 0 hard findings, scan over the poses 0 hard findings, `silhouette: OK`, `validate: 0 issues`, sweep 0 findings, check CLI `--file` `✓` |
| GLB of every pose (`W/sizes.ts`, limit 7.6 MiB) | ok: 6.26, 6.29, 6.25, 5.09 MiB |
| Post-write gate | 0 hard findings |
| Post-write scan | 1 asset clean, 0 hard findings |
| Guard, `validateAsset`, three-views sweep | OK, 0 issues, 0 findings |
| Check CLI `--asset` | `✓ english-oak (1/1)` |
| Matrix of the asset | 252 cells, 0 fail: 182 ok, 70 group-drift (305 s) |
| `🧊️model-catalog`, `english-oak` alone, inside the grant of `--memory=3600` | 3 passed of 3, 0 findings (321 s; largest process of the whole chain 3080 MB) |
| Suites that read the oak by name (`W/suites.sh`, on the written file) | `🧊️thermal-scenarios` 14 of 14, `💨️transport-assets` 7 of 7, `🎨️view-synchrony` 21 of 21, `🧊️catalog-silhouette` filtered 1 passed, `🌡️catalog-physics` filtered 2 passed |

## 4. Stated plainly

- **The cut is larger than asked** (6.29 instead of 7.6 MiB). I kept the tool's default tolerance (1 mm of paper, a tenth of the radius), the same rule CL-T5 states for its trees, instead of tuning it down to land near 7.6. A finer tolerance would keep more facets; the margin of 1.71 MiB under the budget would pay for it if wanted.
- **The 3D look from oblique sides is coarser**: 63 % of the body facets at 1:50 are gone. The three orthogonal outlines are exact; from other directions a surface may lie up to 1 mm of paper (50 mm at 1:50) from where it was. The guard does not see this; it is written into the asset's decisions.
- **The derived air-flow glyphs of the thermal view moved slightly**, because the flow is computed around the body surfaces: vapour puffs 233 -> 229 (1:50), 181 -> 182 (1:200), 178 -> 176 (1:500); stream lofts 56 -> 55 (1:100), 41 -> 38 (1:200), 22 -> 21 (1:500); arrows 212 -> 220 (1:100), 102 -> 106, 28 -> 27. `🌡️catalog-physics`, `🧊️thermal-scenarios` and `💨️transport-assets` stay green.
- **Outline in other poses**: the rule is proven in the default pose (`calm`). In `windy`, `storm` and `wet-snow` the limbs move, so a facet that was covered at rest can show. The matrix over all poses has 0 fail cells and the gate over the poses 0 hard findings.
- **Two runs used more memory than they reserved**: the thinning analysis 1811 MB in a 1800 MB grant, and the guard on the file before 1827 MB in a 1200 MB grant. The guard of this oak needs about 1900 MB.
- Not run: `🧊️model-skeleton`, `🧊️model-digests` and the full suites; for MZ: re-run them for `english-oak`.
- `small-leaved-lime` and `sweetgum` were not touched.

## 5. Tools (`W`)

`oak.sh` (thinning analysis of body and structure, trial copy, sizes), `rest.sh` (trial copy from an analysis already made), `before.sh` (guard of the file before), `suites.sh`, `chain.sh` (trial copy, light proof, sizes within 7.6 MiB, write, post-write proof with matrix and `🧊️model-catalog`), and the snapshot of CL-T5's `thin.ts`/`thin.sh`, `facet.ts`, `hull.ts`, `make.sh`, `light2.sh`, `prove2.sh`, `sizes.ts`/`sizes.sh` (limit 7.6 MiB), `trial.sh`, `try.sh`, `base.sh`, `groups.ts`, `own2.ts`, `glb.ts`, `join.py`, `loop.sh`, `q.sh`, `run.sh`, `env.sh`, `ops/`.
