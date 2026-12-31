# 🎯️ Report speed-4: axonometric tessellation by paper deviation

## Verdict
- The axonometric mesh now stays within **0.02 mm on paper** of the true surface (before: 0.04 mm chord, ring only, up to about 0.17 mm on big ellipsoids). 3D model and exports are unchanged.
- **Targets not met.** The four plants are not under 3 s or 500 MB. Memory is about the same. Day steps are not as fast as before for willow and larch.
- The premise did not hold: most willow "leaves" are clusters of 250 × 70 × 50 mm (5 mm on paper), and 0.02 mm costs them about as much as before. Big crowns (fig) and loft branches cost more than before.

## Before / after (1:50, light-solid, progress 0.5, one process per plant, processor seconds, peak MB)
| plant, stage | triangles | cpu s | peak MB | SVG kB |
| --- | --- | --- | --- | --- |
| weeping-willow full-leaf | 601 830 → 565 476 | 4.6 → 6.1 | 991 → 896 | 461 → 559 |
| sycamore-maple full-leaf | 404 898 → 324 850 | 3.4 → 3.2 | 1018 → 924 | 1705 → 1461 |
| fig-tree full-leaf | 671 958 → 837 620 | 8.5 → 8.0 | 791 → 1175 | 1263 → 1546 |
| european-larch full-needle | 524 262 → 558 112 | 4.3 → 6.6 | 915 → 1066 | 2204 → 2649 |

weeping-willow leaf-out (the 1.1 million case): 1 097 326 → 904 872 triangles (counted, not timed). "Before" = the old mesh module and `🟦️.ts` on the same plant files. Single runs: times and MB vary by tens of percent.

## What changed
- New `🧰️framework/…/🔺️tessellation/🎯️deviation/🟦️.ts` (`tessellateWithin`): round ellipsoids are geodesic, long or flat ones have rings and parallels counted apart; ellipsoids and capsules are meshed with radii longer by the tolerance (error on both sides); capsules take multiples of 12 segments, lofts 12, 48, 96, 192; box, revolve and loft from curvature.
- `🧱️solid`: `placeSolid` exported.
- `🧱️mesh`, `🟦️.ts`: tolerance divided by the camera's stretch.
- `🧭️edges`: no crease lines inside a loft skin. Finer lofts had turned the stripes of twisted branches into solid black bars (willow); those stripes are gone too.

## Proof
- `🚀️season-performance` 12/12 (official `test-file`), with new `paper-deviation` (shapely Hausdorff against a fine mesh, triangle ceilings) and willow in the cost scenario. The fixture allows 0.003 mm for the reference mesh's own error.
- `axonometric-visibility` 10/10, `-depiction` 18/18, `-projection` 14/14, `-exports` 14/14, `-lazy` 8/8. Visibility and ground-outline now compare against a fine kernel mesh (the drawing's mesh is no longer the kernel's).
- Sheet B of five plants by eye: axonometric tiles unchanged apart from the lost branch stripes. Other views differ in places from the old sheets through others' edits (they do not use this mesh).
- european-larch `proof.sh ABC check`: rules 0, detached 0.

## Changed test, and a catalog finding
- `paint-only` failed because the authored `lavender-bush` is **unsuitable for the office-laser profile at 1:50**: its pens were rewritten to body 0.1, detail 0.06, texture 0.05 mm (HEAD: 0.2, 0.13, 0.1), below the 0.1 mm minimum (stalks, spikes). The performance scenarios now all draw for screen; no budget changed. **The asset needs its owner**; it is not fixed here.

## Open
- `🌊️flow-obstacles` does not run: stray `🧱️mesh.ts` beside `🧱️mesh/🟦️.ts` breaks the taxonomy contract (not from this work).
- Type check not run.
- To reach 3 s and 500 MB, tessellation is not enough: screen tiles or flat leaf outlines. Triangles per loft could drop with a kernel loft whose frames do not twist (changes the 3D model).

Tools: `T/scripts/speed-4/` (`all.ts` before/after, `count.ts` triangles, `draw.ts` one PNG, `solids.ts` + `solids.py` fixture check). `all.ts before` needs the old mesh files in the session scratchpad.
