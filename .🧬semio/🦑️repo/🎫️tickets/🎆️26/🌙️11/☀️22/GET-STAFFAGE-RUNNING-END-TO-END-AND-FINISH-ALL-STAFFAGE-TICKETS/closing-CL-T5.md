FINAL (2026-11-28 02:50: `horse-chestnut`, `sweetgum` and `small-leaved-lime` rewritten and proven; every pose GLB is at most 7.05, 6.78 and 7.35 MiB by the asset change alone; each has a green single-asset `🧊️model-catalog` run, 0 failing matrix cells, clean gate, scan, guard, three-views sweep and check CLI; the silhouette guard did not move; no test, budget or rule touched)

# 🌳️ Closing Lane CL-T5: GLB Size of Three Trees

Paths: `S` = `🎓️teaching/🏛️architecture/🧍️staffage`, `U` = this ticket folder, `W` = `U/🧰️matrix/CL-T5` (tools and ops, kept), `GEN` = `U/🗑️generated/matrix/CL-T5` (deleted with this report; every number below was read there in a log of a run that ended by itself). Every measuring run went through `repo capacity run` (`W/q.sh`), at most two requests at a time.

## 1. Result

GLB of every pose in MiB, before and after measured in the same run with the same writer (`W/sizes.ts` on the file before and on the trial copy), so the gain is the asset change alone and none of lane CX-JSON's.

| Asset | Pose: before -> after (MiB) | Largest |
| --- | --- | --- |
| `horse-chestnut` | `candle-bloom` 10.39 -> 7.04, `summer-calm` 10.16 -> 6.85, `summer-breeze` 10.15 -> 6.85, `gale` 10.08 -> 6.78, `conker-fruit` 10.40 -> 7.05, `wet-snow` 10.46 -> 6.98 | 7.05 |
| `sweetgum` | `calm` 8.87 -> 6.58, `windy` 8.86 -> 6.57, `storm` 8.80 -> 6.50, `autumn-colour` 8.84 -> 6.54, `wet-snow` 9.07 -> 6.78 | 6.78 |
| `small-leaved-lime` | `summer-calm` 9.60 -> 7.03, `summer-breeze` 9.54 -> 6.95, `drought-stress` 9.58 -> 6.99, `autumn-leaf-fall` 9.53 -> 7.00, `wet-snow` 9.81 -> 7.35, `gale` 9.35 -> 6.75 | 7.35 |

Triangles as `🧊️model-catalog` counts them (`W/groups.ts`), at 1:50, 1:100, 1:200, 1:500:

| Asset | Scene | Before | After |
| --- | --- | --- | --- |
| `horse-chestnut` | body | 279,014 / 161,852 / 94,504 / 46,554 | 87,900 / 56,308 / 34,998 / 21,118 |
| | thermal | 354,390 / 232,876 / 142,648 / 59,082 | 199,020 / 152,308 / 97,718 / 37,582 |
| | structure | 92,356 / 68,542 / 56,774 / 46,418 | 75,474 / 60,896 / 52,918 / 45,262 |
| `sweetgum` | body | 264,728 / 260,066 / 52,202 / 18,346 | 128,900 / 113,132 / 32,926 / 23,038 |
| | thermal | 358,968 / 345,970 / 86,874 / 40,490 | 224,020 / 198,828 / 67,694 / 45,214 |
| | structure | 95,386 / 65,318 / 49,936 / 34,530 | 58,098 / 45,804 / 40,222 / 32,820 |
| `small-leaved-lime` | body | 169,884 / 92,240 / 53,612 / 27,492 | 40,146 / 24,134 / 17,986 / 10,564 |
| | thermal | 289,796 / 188,272 / 105,476 / 50,756 | 153,850 / 117,222 / 67,818 / 32,980 |
| | structure | 163,180 / 113,220 / 90,766 / 70,852 | 142,152 / 104,846 / 85,332 / 67,048 |

Digests (sha-256, first 16) before -> after: `horse-chestnut` `23601e31d498a339` -> `e67c2e19e245dab8`; `sweetgum` `c936fdbde3487123` -> `a5bde1d32ee622e9`; `small-leaved-lime` `3e55d99d1d9bf976` -> `7c36c2a85f0196e0`. Each catalog file equals its proven copy (checked at 02:48). The catalog files shrank: 14.6 -> 9.9 MB, 12.5 -> 9.5 MB, 23.0 -> 15.3 MB.

## 2. Proofs

Light proof on the trial copy before the write (`W/light2.sh`), the GLB of every pose within 7.5 MiB (`W/sizes.ts`), then the write and the proof on the catalog file including the matrix and the single-asset `🧊️model-catalog` run inside a grant of 3600 MB (`W/chain.sh`, `W/prove2.sh`). Lines in `U/requests.md`: 00:14:28, 01:18:19, 02:15:23.

| Asset | Light proof | Gate | Scan | Guard, `validateAsset`, sweep | Check CLI | Matrix (252 cells) | `🧊️model-catalog` single run |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `horse-chestnut` | PASS | 0 hard | clean | OK, 0, 0 | `✓` | 252 ok, 0 fail (773 s) | 3 passed of 3 (611 s) |
| `sweetgum` | PASS | 0 hard | clean | OK, 0, 0 | `✓` | 252 ok, 0 fail (361 s) | 3 passed of 3 (630 s) |
| `small-leaved-lime` | PASS | 0 hard | clean | OK, 0, 0 | `✓` | 0 fail: 252 group-drift (1019 s), the same 252 group-drift as in the full matrix before | 3 passed of 3 (439 s) |

Silhouette guard, largest boundary distance per view (elevation, front, plan), measured on the file before (`W/before.sh`) and on the written file. It is the same to the digit at every scale for all three assets; IoU and bounding box too, except one last digit of the IoU of the front view of `sweetgum` at 1:100 (0.9970 -> 0.9969).

| Asset | 1:50 (limit 15 mm) | 1:100 | 1:200 | 1:500 |
| --- | --- | --- | --- | --- |
| `horse-chestnut` | 13.1 / 13.1 / 13.1 | 26.3 / 26.3 / 26.3 | 33.5 / 37.5 / 37.5 | 67.6 / 75.0 / 56.2 |
| `sweetgum` | 9.4 / 8.4 / 8.4 | 8.4 / 8.4 / 15.5 | 30.0 / 30.0 / 30.9 | 41.9 / 56.2 / 41.9 |
| `small-leaved-lime` | 12.6 / 12.6 / 11.9 | 25.2 / 22.8 / 24.0 | 43.7 / 40.4 / 50.3 | 93.8 / 79.5 / 56.2 |

## 3. Cure of `horse-chestnut` and `sweetgum`

Their foliage lobes were already the faceted ellipsoids of lane CL-T1 (528 or 224 triangles each), so `../CL-T4/crown.ts` (which needs ellipsoids) became `W/crown.ts` for convex polyhedra, with the same rules: per view, inner lobes first, a lobe whose outline lies inside the union of the lobes that still carry the view stops carrying it; of a carrier's outline a run of corner points whose cap lies inside the other carriers is left out; each lobe becomes the convex body (`W/hull.ts`) of its showing outline points, of its corner points nearest to those of an ellipsoid of 12 facets in its own box, and, under a transpiration outlet, of every corner point within 1 m of it. `W/facet.ts` got the `keep` op for polyhedra.

- `horse-chestnut`, carriers of 275 / 179 / 107 / 72 lobes: elevation 130 / 87 / 63 / 42, front 122 / 88 / 60 / 38, plan 99 / 78 / 56 / 36; 74 / 34 / 16 / 12 lobes carry no view; 4171 / 3419 / 2811 / 1293 covered outline points left out. Wood: twigs tubes of 6 facets, side branches and flower panicles of 12, limbs at the facets the checks measure them at; limb members of the structure of 12.
- `sweetgum`, 689 / 424 / 53 / 28 lobes: carriers at 1:50 elevation 189, front 178, plan 108, 339 carry no view; at 1:100 161 / 149 / 78, 164 carry none. A lobe that would keep four fifths of its corner points or more stays as it is (120 / 92 / 11 / 8). Wood (capsules): the thinnest side branches tubes of 6 facets, side branches of 12, limbs and leader at the facets the checks measure them at; limb and leader members of the structure of 12. A capsule or loft of just the smallest feature of its scale stays round (`above` in `W/facet.ts` now also reads capsules and lofts), because a faceted tube measures thinner across its flats.
- The budget decision (en, de) of every scale is rewritten to say this. Ops: `W/ops/<id>.json` (crown part made by `W/tree.sh`, wood in `<id>.base.json`, text in `<id>.text.json`).
- Tried first with 8 facets for the roundness: `horse-chestnut` 5.60 to 5.96 MiB. 12 was chosen because the budget leaves the room and the lobes look rounder from oblique sides.

## 4. Cure of `small-leaved-lime`

Its 281 foliage masses are handcrafted bent masses that follow their branch, not convex (a corner point lies up to 0.68 m outside the plane of another facet), so a convex body would change them. New tool `W/thin.ts`: no corner point moves and none is added; a corner point is merged into a neighbour when

1. the solid stays a polyhedron the kernel accepts (`polyhedronFault`, called for every merge) and no facet turns by more than 60 degrees,
2. every corner point taken away so far stays within 2 mm of paper of the new facets and within a quarter of the radius of the mass (three eighths of the radius of a limb), and the solid keeps four fifths of its volume,
3. in each of the three views the facets around the point either face the same way before and after, so they cover exactly the same patch, or lie, with a margin of one cell (0.06 mm of paper), where the other solids as they are at that moment cover the view.

So no step changes the union of the outlines. The tool then draws the coverage of every view again from the thinned solids: 0 cells differ in elevation, front and plan at all four scales. Body: 169,884 -> 40,146 facets at 1:50 (16,476 merges of the same-patch kind, 48,393 covered), 92,240 -> 24,134, 53,612 -> 17,986, 27,492 -> 10,564. The members of the structure are thinned by rules 1 and 2 alone (34,440 -> 13,412 facets at 1:50). One decision (en, de) added to every scale. Ops: `W/ops/small-leaved-lime.json`, made by `W/lime.sh`.

On the way: with half these tolerances the lime read 7.91 to 8.29 MiB, not enough. Two first versions of the tool produced shells that were not closed or cut themselves; the trial copy was refused each time and nothing was written.

## 5. Stated plainly

- **The lime is the tight one**: 7.35 MiB in `wet-snow`, 0.65 under the budget. 4.9 MB of its GLB is the JSON chunk (3259 meshes, 4699 nodes, 3527 materials), which this lane cannot change; its binary went from 5.21 to 2.48 MB. The thinning cost 77 KB of JSON, because solids that were the same at two scales no longer share an accessor.
- **The lime is coarse from oblique sides**: a corner point taken away lies up to 100 mm from the new facets at 1:50 and up to 233 mm at 1:500 (2 mm and 0.47 mm of paper). The three views do not show it, the 3D model does. The same holds for the lobes of the other two trees that carry no view (bodies of 12 facets).
- **Other poses**: the outline is kept exactly in the default pose only. In a pose that moves the limbs apart, a part that was covered can show. The matrix over all poses did not object for any of the three.
- **`sweetgum` grew at 1:500**: body 18,346 -> 23,038 and thermal 40,490 -> 45,214 triangles, because limbs at the facets of the reference quality have more facets than the 1:500 scene gave the round capsules. The counts still fall with every coarser scale and the budget is met.
- **The 3600 MB grant was exceeded once**: the largest process of the `horse-chestnut` chain was 4084 MB (`sweetgum` 3616 MB, lime 3381 MB). A shard that holds these trees needs about 4100 MB.
- Not run: the other staffage suites on these three assets (`🧊️model-skeleton`, `🧊️catalog-silhouette`, `🌡️catalog-physics`, `🧊️model-digests`). For MZ: re-run them for the three.

## 6. Tools (`W`)

New: `crown.ts`/`crown.sh`/`crowns.sh` (outline carriers of convex polyhedron lobes), `thin.ts`/`thin.sh`/`lime.sh` (thinning of masses that are not convex), `tree.sh`, `full.sh`, `base.sh`, `before.sh`. From CL-T4 with this lane's changes: `facet.ts` (ops `keep` for polyhedra, `thin`, `above` for capsules and lofts), `sizes.ts` (gate 7.5 MiB), `chain.sh`, `loop.sh`. Unchanged copies: `hull.ts`, `groups.ts`, `glb.ts`, `own2.ts`, `make.sh`, `light2.sh`, `prove2.sh`, `trial.sh`, `try.sh`, `sizes.sh`, `run.sh`, `q.sh`, `join.py`, `env.sh`, `ops/`.
