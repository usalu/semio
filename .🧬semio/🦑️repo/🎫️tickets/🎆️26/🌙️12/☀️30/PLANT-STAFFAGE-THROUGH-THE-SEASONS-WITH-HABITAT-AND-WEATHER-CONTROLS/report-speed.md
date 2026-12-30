# ⚡️ Report speed

## Before / after
CPU ms, new season state, 1:50, side elevation, the site worker's path (`drawFigure`, screen profile). Same machine, same run, Bun (JSC, as Safari), load 16–18; "before" loads the former outline, mesh, geometry and evaluation modules (`scripts/speed/baseline.ts`), both on today's season module. One state per stage; `figure` = evaluate + depict + SVG (median / max), `transform` = seasoned asset + view (median), `first` = transform + figure of the first state.

| plant | first before → after | transform | figure before → after |
| --- | --- | --- | --- |
| snake-plant | 386 → 331 | 33 → 30 | 107/135 → 104/127 |
| potted-monstera | 513 → 519 | 48 → 36 | 152/162 → 141/142 |
| fiddle-leaf-fig | 398 → 499 | 32 → 23 | 124/168 → 111/184 |
| ivy-on-trellis | 5916 → 2650 | 185 → 195 | 3045/3322 → 495/670 |
| common-ash (winter, ~1400 solids) | 5232 → 2493 | 248 → 189 | 3098/3805 → 544/951 |

- V8 (Node, as Chrome), before the new `season/standing` module existed: ivy figure 694 → 147 median (first 1308 → 518); ash figure 3720 → about 1000, outline changes only then in part.
- `modelOf` after a season change: 8–57 ms median, 150 ms max. Nothing to remove.
- The former "0.3–3.5 s evaluate" is gone; `outline test`/SVG below show the pictures are the same.

**Targets not met:** ivy and winter ash stay far above 150 ms, and no plant's first transform is below 50 ms (typical ones 130–230 ms first draw on JSC). Typical plants meet about 60–150 ms per change.

## What changed
- `🧊️3d/🗿️model/🌓️outline`: a closed convex mesh casts the hull of its projected corners; the disk partition of other meshes uses an arithmetic angle and calls the exact `atan2` only near a full turn (it was 2/3 of ivy's evaluate).
- `volume/posed`: a mesh is tessellated once per unplaced geometry and then moved or resized (bit-equal to the kernel); topology is shared by those copies.
- `evaluation`: cast polygons cached per solid object and view; unions cached per group; a lone simple ring needs no arrangement (`polygon.simpleRing`); convex polygons are joined only if their edges do not separate them.
- `depiction/geometry`: outline runs look up edges in height bands (was 2/3 of the winter ash).
- `season/attachment`: meshes filed in cubes, no allocation in `pointTriangle2`, nearest contact pruned by boxes. `season/standing`: projected solids cached per view.
- `representation`: under a profile without floors (screen) suitability is not measured until a measured number is read.
- Site worker (`pipeline/drawing`): a compressed plant and its season file are read once, so later states hit every cache (before, each slider step started cold).

## Proof
- shapely, 66 assets of all 10 categories (28 with body shapes) + 9 season states, 13264 projected shapes: 11518 identical; the rest within 1.19e-6 relative. The only two above 1e-6 (`used-clothes-airer` pillowcase) were judged against shapely's union of the triangles: before 1.19e-6 off, after 3e-15.
- SVG of 240 planar drawings byte-identical with the former geometry module.
- Feature adapters (subject side): body-shape 12, polygon-union 15, evaluation-state 11, loft-shape 11, region-merge 4, visible-feature 6, print-suitability 9, representation-resolution 8, print-size 4, season-performance 3, all pass. Framework outline vitest 28/28. React drawing-transport 4, conditions 9, drawing-pool 9 pass. `tsc` over the changed modules: only the known foreign error in `warden/loop`.
- New test `🧪️tests/🚀️season-performance` (+ fixture, python oracle, registry entry `shapely-staffage-season-performance`). Its python side was parsed but not run: the repo runner never got capacity; `repo test-file` on body-shape and outline ended "not run: capacity", polygon-union passed there (30/30, before the later edits).

## Open
- `🍂️season` adapters `standing` and `sight` fail (16/18) with and without my cache: the new standing module and its cases are being written by someone else right now.
- Largest remaining costs for big plants: `season/standing` (depth grid per state and view, about a third of ivy and ash on V8), unions of connected winter crowns, depiction.
- No cancellation inside one drawing; the queue only drops superseded requests. Chunked drawing with a signal is not done.
- Previews and checks use the print profile: `measureSuitability` (all poses × three views, raster) is their largest cost (0.7–1.6 s per state on V8) and was not optimised.
- The render servers queued under `render-queue` had no running process around 04:00 (24 jobs waiting); not touched.

## Tools
`scripts/speed/`: `bench.ts <plants> <scale> <steps> [nomodel]`, `adapters.ts <test folders>`, `dump.ts` + `compare.py` + `truth.ts` + `truth.py` (geometry comparison), `svg.ts`, `baseline.ts`/`variant.ts` (bun preloads; former sources via `git show HEAD:<file>` into `🗑️generated/speed/base/`, evaluation plus the four `styling` lines of the season change), `prof.py`. Run with `repo tools exec --light bun -- …`; queued grants waited over 15 minutes.
