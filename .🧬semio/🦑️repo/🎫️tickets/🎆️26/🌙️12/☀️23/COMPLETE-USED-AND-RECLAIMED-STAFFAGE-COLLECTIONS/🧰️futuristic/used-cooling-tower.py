"""🗼 A used open cooling tower: a square navy hull stands on two bearers, a dark band of sloping louvres opens between four pale corner posts above a lime-crusted basin, the round hole in the deck wears a ring of empty cyan studs, and the flared fan ring lies beside it under its cyan wire guard.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from bench_c import r4
from fine_lines import fine_lines
from paint_order import paint_order


def hoop(sheet, bone, sid, swatch, material, centre, v0, v1, r0, r1, wall):
    """⭕ An upright octagonal ring about the vertical through `centre` on the axis of a level bone, from `v0` (half width `r0`) to `v1` (half width `r1`) with a wall of `wall`: the plan shows the opening, elevation and front the flared outline."""
    big = max(r0, r1)
    eight = lambda r: [[r4(centre + a * r), r4(b * r)] for a, b in ((-1, -.4142), (-1, .4142), (-.4142, 1), (.4142, 1), (1, .4142), (1, -.4142), (.4142, -1), (-.4142, -1))]
    ring, hole = eight(big), eight(big - wall)
    taper = {} if r0 == r1 else {"taperTo": [r4(r0 / big), r4(r1 / big)]}
    order = sheet._order(bone, [[centre + a * big, v, b * big] for v in (v0, v1) for a in (-1, 1) for b in (-1, 1)], 0)
    sheet._solid(bone, sid, swatch, material, "body", {"kind": "extrude", "plane": "zx", "profile": [[w, u] for u, w in ring], "holes": [[[w, u] for u, w in hole[::-1]]], "from": v0, "to": v1, **taper})
    path = lambda points: "M " + " L ".join(f"{u} {w}" for u, w in points) + " Z"
    side = sheet.fig.frames[bone]["o"][2]
    sheet._shape(bone, sid, swatch, "body", order, {"kind": "path", "d": f"{path(ring)} {path(hole)}", "solid": {"kind": "extruded", "sweep": "v", "z0": v0, "z1": v1}}, "p")
    sheet._shape(bone, sid, swatch, "body", order, {"kind": "poly", "points": [[r4(centre - r0), v0], [r4(centre + r0), v0], [r4(centre + r1), v1], [r4(centre - r1), v1]], "closed": True, "solid": {"kind": "extruded", "sweep": "w", "z0": r4(side - big), "z1": r4(side + big)}}, "e")
    sheet._shape(bone, sid, swatch, "body", order, {"kind": "poly", "points": [[v0, -r0], [v0, r0], [v1, r1], [v1, -r1]], "closed": True, "solid": {"kind": "extruded", "sweep": "u", "z0": r4(centre - big), "z1": r4(centre + big)}}, "f")


def well(sheet, bone, sid, swatch, material, v0, v1, u0, u1, half, wall):
    """🕳️ An upright square shell on a level bone from `v0` to `v1`, `u0` to `u1` long and `half` to each side, with a wall of `wall`: one solid without a seam, open in the plan."""
    ring = [[u0, -half], [u1, -half], [u1, half], [u0, half]]
    hole = [[r4(u0 + wall), r4(wall - half)], [r4(u1 - wall), r4(wall - half)], [r4(u1 - wall), r4(half - wall)], [r4(u0 + wall), r4(half - wall)]]
    order = sheet._order(bone, [[u, v, w] for u in (u0, u1) for v in (v0, v1) for w in (-half, half)], 0)
    sheet._solid(bone, sid, swatch, material, "body", {"kind": "extrude", "plane": "zx", "profile": [[w, u] for u, w in ring], "holes": [[[w, u] for u, w in hole[::-1]]], "from": v0, "to": v1})
    path = lambda points: "M " + " L ".join(f"{u} {w}" for u, w in points) + " Z"
    side = sheet.fig.frames[bone]["o"][2]
    sheet._shape(bone, sid, swatch, "body", order, {"kind": "path", "d": f"{path(ring)} {path(hole)}", "solid": {"kind": "extruded", "sweep": "v", "z0": v0, "z1": v1}}, "p")
    sheet._shape(bone, sid, swatch, "body", order, {"kind": "poly", "points": [[u0, v0], [u1, v0], [u1, v1], [u0, v1]], "closed": True, "solid": {"kind": "extruded", "sweep": "w", "z0": r4(side - half), "z1": r4(side + half)}}, "e")
    sheet._shape(bone, sid, swatch, "body", order, {"kind": "poly", "points": [[v0, -half], [v0, half], [v1, half], [v1, -half]], "closed": True, "solid": {"kind": "extruded", "sweep": "u", "z0": u0, "z1": u1}}, "f")


def ring_on_top(plant):
    """🔝 Ranks the plan shapes of the fan ring and its fan above the tower: at rest they lie beside it and overlap nothing, reinstalled they sit on the collar, and the plan has one paint order for every pose."""
    import re
    import engine
    file = engine.rendition(plant.fig.folder, "futuristic")[1]
    lines, view = file.read_text(encoding="utf-8").split("\n"), None
    for i, line in enumerate(lines):
        view = next((name for name in ("elevation", "front", "plan") if f'"{name}": [' in line), view)
        if view == "plan" and re.search(r'"bone": "fan(-ring)?"', line):
            lines[i] = re.sub(r'"z": (-?[\d.]+)', lambda found: f'"z": {round(float(found.group(1)) + 10, 2)}', line, count=1)
    file.write_text("\n".join(lines), encoding="utf-8")


GRP, ZINC = "grp-weathered", "galvanised-steel"
s = Plant("used-cooling-tower", GRP, ZINC, "🧱️components")
fine, half, coarse, speck = s.sheets
s.cut("""
slab bearer-rear bearer-rear-timber D@spruce-weathered|0 .1 0 -.69 .01 -.7 .09 -.7 .1 -.69 .1 .69 .09 .7 .01 .7 0 .69|0 .1 0 -.68 .02 -.7 .08 -.7 .1 -.68 .1 .68 .08 .7 .02 .7 0 .68|0 .1 0 -.7 .1 -.7 .1 .7 0 .7|0 .1 -.01 -.7 .11 -.7 .11 .7 -.01 .7
slab bearer-front bearer-front-timber D@spruce-weathered|0 .1 0 -.69 .01 -.7 .09 -.7 .1 -.69 .1 .69 .09 .7 .01 .7 0 .69|0 .1 0 -.68 .02 -.7 .08 -.7 .1 -.68 .1 .68 .08 .7 .02 .7 0 .68|0 .1 0 -.7 .1 -.7 .1 .7 0 .7|0 .1 -.01 -.7 .11 -.7 .11 .7 -.01 .7
cross tower skid-r H@galvanised-steel|0 1.3 0 -.64 0 -.6 .01 -.59 .11 -.59 .12 -.6 .12 -.64 .11 -.65 .01 -.65|0 1.3 0 -.65 0 -.59 .12 -.59 .12 -.65|0 1.3 0 -.65 0 -.53 .12 -.53 .12 -.65|-
cross tower skid-l H@galvanised-steel|0 1.3 0 .6 0 .64 .01 .65 .11 .65 .12 .64 .12 .6 .11 .59 .01 .59|0 1.3 0 .59 0 .65 .12 .65 .12 .59|0 1.3 0 .53 0 .65 .12 .65 .12 .53|-
cross tower cross-rear D@galvanised-steel|0 .06 0 -.59 .12 -.59 .12 .59 0 .59|0 .06 0 -.59 .12 -.59 .12 .59 0 .59|-|-
cross tower cross-front D@galvanised-steel|1.24 1.3 0 -.59 .12 -.59 .12 .59 0 .59|1.24 1.3 0 -.59 .12 -.59 .12 .59 0 .59|-|-
facet tower basin-r H|-.65 -.62 0 .12 1.3 .12 1.3 .5 0 .5|-.65 -.59 0 .12 1.3 .12 1.3 .5 0 .5|-|-
facet tower basin-l H|.62 .65 0 .12 1.3 .12 1.3 .5 0 .5|.59 .65 0 .12 1.3 .12 1.3 .5 0 .5|-|-
cross tower basin-rear H|0 .03 .12 -.62 .5 -.62 .5 .62 .12 .62|0 .06 .12 -.59 .5 -.59 .5 .59 .12 .59|-|-
cross tower basin-front H|1.27 1.3 .12 -.62 .5 -.62 .5 .62 .12 .62|1.24 1.3 .12 -.59 .5 -.59 .5 .59 .12 .59|-|-
slab tower basin-floor D|.12 .15 .03 -.62 1.27 -.62 1.27 .62 .03 .62|.12 .18 .06 -.59 1.24 -.59 1.24 .59 .06 .59|.12 .24 .12 -.53 1.18 -.53 1.18 .53 .12 .53|-
slab tower basin-block H|-|-|-|0 .4 0 -.65 1.3 -.65 1.3 .65 0 .65
slab tower lime-belt O@grp-weathered|-|-|-|.4 .5 0 -.65 1.3 -.65 1.3 .65 0 .65
facet tower lime-r O@grp-weathered|-.652 -.65 0 .41 .2 .41 .24 .33 .28 .41 .7 .41 .73 .36 .77 .41 1.3 .41 1.3 .46 0 .46|-.67 -.65 0 .39 .22 .39 .26 .31 .32 .39 1.3 .39 1.3 .46 0 .46|-.69 -.65 0 .38 1.3 .38 1.3 .46 0 .46|-
facet tower lime-l O@grp-weathered|.65 .652 0 .41 .5 .41 .53 .35 .57 .41 1.02 .41 1.06 .32 1.1 .41 1.3 .41 1.3 .46 0 .46|.65 .67 0 .39 .98 .39 1.04 .3 1.1 .39 1.3 .39 1.3 .46 0 .46|.65 .69 0 .38 1.3 .38 1.3 .46 0 .46|-
cross tower lime-front O@grp-weathered|1.3 1.302 .41 -.65 .41 -.39 .2 -.37 .2 -.33 .41 -.31 .41 .65 .46 .65 .46 -.65|1.3 1.32 .39 -.65 .39 -.4 .18 -.38 .18 -.32 .39 -.3 .39 .65 .46 .65 .46 -.65|1.3 1.34 .38 -.65 .38 .65 .46 .65 .46 -.65|-
cross tower lime-rear O@grp-weathered|-.002 0 .41 -.65 .41 .65 .46 .65 .46 -.65|-.02 0 .39 -.65 .39 .65 .46 .65 .46 -.65|-|-
slab tower post-rr L|.5 .98 0 -.63 .02 -.65 .125 -.65 .125 -.525 0 -.525|.5 .98 0 -.62 .03 -.65 .125 -.65 .125 -.525 0 -.525|.5 .98 0 -.61 .04 -.65 .125 -.65 .125 -.525 0 -.525|-
slab tower post-rl L|.5 .98 0 .63 .02 .65 .125 .65 .125 .525 0 .525|.5 .98 0 .62 .03 .65 .125 .65 .125 .525 0 .525|.5 .98 0 .61 .04 .65 .125 .65 .125 .525 0 .525|-
slab tower post-fr L|.5 .98 1.3 -.63 1.28 -.65 1.175 -.65 1.175 -.525 1.3 -.525|.5 .98 1.3 -.62 1.27 -.65 1.175 -.65 1.175 -.525 1.3 -.525|.5 .98 1.3 -.61 1.26 -.65 1.175 -.65 1.175 -.525 1.3 -.525|-
slab tower post-fl L|.5 .98 1.3 .63 1.28 .65 1.175 .65 1.175 .525 1.3 .525|.5 .98 1.3 .62 1.27 .65 1.175 .65 1.175 .525 1.3 .525|.5 .98 1.3 .61 1.26 .65 1.175 .65 1.175 .525 1.3 .525|-
cross louvres slat-r-1 O@grp-weathered|.125 1.175 .01 -.53 .055 -.645 .11 -.645 .065 -.53|.125 1.175 .01 -.53 .07 -.645 .15 -.645 .09 -.53|-|-
cross louvres slat-r-2 D|.125 1.175 .128 -.53 .173 -.645 .228 -.645 .183 -.53|.125 1.175 .168 -.53 .228 -.645 .308 -.645 .248 -.53|.125 1.175 0 -.53 .1 -.645 .22 -.645 .12 -.53|-
cross louvres slat-r-3 D|.125 1.175 .246 -.53 .291 -.645 .346 -.645 .301 -.53|.125 1.175 .326 -.53 .386 -.645 .466 -.645 .406 -.53|.125 1.175 .24 -.53 .34 -.645 .46 -.645 .36 -.53|-
cross louvres slat-r-4 D|.125 1.175 .364 -.53 .409 -.645 .464 -.645 .419 -.53|-|-|-
cross louvres slat-l-1 O@grp-weathered|.125 1.175 .01 .53 .055 .645 .11 .645 .065 .53|.125 1.175 .01 .53 .07 .645 .15 .645 .09 .53|-|-
cross louvres slat-l-2 D|.125 1.175 .128 .53 .173 .645 .228 .645 .183 .53|.125 1.175 .168 .53 .228 .645 .308 .645 .248 .53|.125 1.175 0 .53 .1 .645 .22 .645 .12 .53|-
cross louvres slat-l-3 D|.125 1.175 .246 .53 .291 .645 .346 .645 .301 .53|.125 1.175 .326 .53 .386 .645 .466 .645 .406 .53|.125 1.175 .24 .53 .34 .645 .46 .645 .36 .53|-
cross louvres slat-l-4 D|.125 1.175 .364 .53 .409 .645 .464 .645 .419 .53|-|-|-
facet louvres slat-f-1 O@grp-weathered|-.525 .525 1.18 .01 1.295 .055 1.295 .11 1.18 .065|-.525 .525 1.18 .01 1.295 .07 1.295 .15 1.18 .09|-|-
facet louvres slat-f-2 D|-.525 .525 1.18 .128 1.295 .173 1.295 .228 1.18 .183|-.525 .525 1.18 .168 1.295 .228 1.295 .308 1.18 .248|-.525 .525 1.18 0 1.295 .1 1.295 .22 1.18 .12|-
facet louvres slat-f-3 D|-.525 .525 1.18 .246 1.295 .291 1.295 .346 1.18 .301|-.525 .525 1.18 .326 1.295 .386 1.295 .466 1.18 .406|-.525 .525 1.18 .24 1.295 .34 1.295 .46 1.18 .36|-
facet louvres slat-f-4 D|-.525 .525 1.18 .364 1.295 .409 1.295 .464 1.18 .419|-|-|-
facet louvres slat-b-1 O@grp-weathered|-.525 .525 .12 .01 .005 .055 .005 .11 .12 .065|-.525 .525 .12 .01 .005 .07 .005 .15 .12 .09|-|-
facet louvres slat-b-2 D|-.525 .525 .12 .128 .005 .173 .005 .228 .12 .183|-.525 .525 .12 .168 .005 .228 .005 .308 .12 .248|-.525 .525 .12 0 .005 .1 .005 .22 .12 .12|-
facet louvres slat-b-3 D|-.525 .525 .12 .246 .005 .291 .005 .346 .12 .301|-.525 .525 .12 .326 .005 .386 .005 .466 .12 .406|-.525 .525 .12 .24 .005 .34 .005 .46 .12 .36|-
facet louvres slat-b-4 D|-.525 .525 .12 .364 .005 .409 .005 .464 .12 .419|-|-|-
facet louvres crust-r-2 O@grp-weathered|-.647 -.645 .125 .173 1.175 .173 1.175 .208 .96 .208 .92 .225 .88 .208 .46 .208 .41 .225 .36 .208 .125 .208|-|-|-
facet louvres crust-r-3 O@grp-weathered|-.647 -.645 .125 .291 1.175 .291 1.175 .326 .74 .326 .7 .343 .66 .326 .3 .326 .26 .343 .22 .326 .125 .326|-|-|-
facet louvres crust-r-4 O@grp-weathered|-.647 -.645 .125 .409 1.175 .409 1.175 .444 1.05 .444 1.01 .461 .97 .444 .58 .444 .54 .461 .5 .444 .125 .444|-|-|-
facet louvres crust-l-2 O@grp-weathered|.645 .647 .125 .173 1.175 .173 1.175 .208 .8 .208 .76 .225 .72 .208 .28 .208 .24 .225 .2 .208 .125 .208|-|-|-
facet louvres crust-l-3 O@grp-weathered|.645 .647 .125 .291 1.175 .291 1.175 .326 1.08 .326 1.04 .343 1 .326 .56 .326 .52 .343 .48 .326 .125 .326|-|-|-
facet louvres crust-l-4 O@grp-weathered|.645 .647 .125 .409 1.175 .409 1.175 .444 .9 .444 .86 .461 .82 .444 .4 .444 .36 .461 .32 .444 .125 .444|-|-|-
cross louvres crust-f-2 O@grp-weathered|1.295 1.297 .173 -.525 .173 .525 .208 .525 .208 .3 .225 .26 .208 .22 .208 -.2 .225 -.24 .208 -.28 .208 -.525|-|-|-
cross louvres crust-f-3 O@grp-weathered|1.295 1.297 .291 -.525 .291 .525 .326 .525 .326 .08 .343 .04 .326 0 .326 -.36 .343 -.4 .326 -.44 .326 -.525|-|-|-
cross louvres crust-f-4 O@grp-weathered|1.295 1.297 .409 -.525 .409 .525 .444 .525 .444 .42 .461 .38 .444 .34 .444 -.06 .461 -.1 .444 -.14 .444 -.525|-|-|-
cross louvres crust-b-2 O@grp-weathered|.003 .005 .173 -.525 .173 .525 .208 .525 .208 .16 .225 .12 .208 .08 .208 -.3 .225 -.34 .208 -.38 .208 -.525|-|-|-
cross louvres crust-b-3 O@grp-weathered|.003 .005 .291 -.525 .291 .525 .326 .525 .326 .4 .343 .36 .326 .32 .326 -.1 .343 -.14 .326 -.18 .326 -.525|-|-|-
cross louvres crust-b-4 O@grp-weathered|.003 .005 .409 -.525 .409 .525 .444 .525 .444 .24 .461 .2 .444 .16 .444 -.26 .461 -.3 .444 -.34 .444 -.525|-|-|-
slab louvres louvre-band D|-|-|-|0 .48 .06 -.59 1.24 -.59 1.24 .59 .06 .59
facet tower casing-r H|-.65 -.62 0 .98 1.3 .98 1.3 2.02 0 2.02|-.65 -.59 0 .98 1.3 .98 1.3 1.99 0 1.99|-|-
facet tower casing-l H|.62 .65 0 .98 1.3 .98 1.3 2.02 0 2.02|.59 .65 0 .98 1.3 .98 1.3 1.99 0 1.99|-|-
cross tower casing-rear H|0 .03 .98 -.62 2.02 -.62 2.02 .62 .98 .62|0 .06 .98 -.59 1.99 -.59 1.99 .59 .98 .59|-|-
cross tower casing-front H|1.27 1.3 .98 -.62 2.02 -.62 2.02 .62 .98 .62|1.24 1.3 .98 -.59 1.99 -.59 1.99 .59 .98 .59|-|-
slab tower casing-block H|-|-|-|.98 1.95 0 -.65 1.3 -.65 1.3 .65 0 .65
facet tower chalk-r L|-.652 -.65 0 2.02 0 1.93 .12 1.9 .2 1.78 .27 1.9 .6 1.92 .66 1.84 .74 1.92 1.05 1.9 1.12 1.8 1.18 1.91 1.3 1.93 1.3 2.02|-|-|-
facet tower chalk-l L|.65 .652 0 2.02 0 1.92 .3 1.9 .36 1.8 .44 1.91 .85 1.92 .9 1.83 .97 1.9 1.3 1.93 1.3 2.02|-|-|-
cross tower chalk-front L|1.3 1.302 2.02 -.65 1.93 -.65 1.9 -.4 1.8 -.33 1.91 -.25 1.92 .2 1.84 .27 1.91 .35 1.93 .65 2.02 .65|-|-|-
cross tower chalk-rear L|-.002 0 2.02 -.65 1.93 -.65 1.91 -.1 1.82 -.03 1.91 .05 1.93 .65 2.02 .65|-|-|-
facet tower hatch L|-.662 -.65 .42 1.27 .88 1.27 .9 1.29 .9 1.65 .88 1.67 .42 1.67 .4 1.65 .4 1.29|-.67 -.65 .43 1.27 .87 1.27 .9 1.3 .9 1.64 .87 1.67 .43 1.67 .4 1.64 .4 1.3|-.69 -.65 .44 1.25 .86 1.25 .9 1.29 .9 1.65 .86 1.69 .44 1.69 .4 1.65 .4 1.29|-
facet tower hatch-latch-a C|-.667 -.662 .885 1.36 .915 1.36 .915 1.4 .885 1.4|-.69 -.67 .87 1.38 .9 1.38 .9 1.56 .87 1.56|-|-
facet tower hatch-latch-b C|-.667 -.662 .885 1.54 .915 1.54 .915 1.58 .885 1.58|-|-|-
slab tower fill O@pvc-fill-scaled|1.03 1.63 .03 -.62 1.27 -.62 1.27 .62 .03 .62|1.03 1.63 .06 -.59 1.24 -.59 1.24 .59 .06 .59|1.03 1.63 .12 -.53 1.18 -.53 1.18 .53 .12 .53|-
cross tower spray-header H@pvc-grey|.03 1.27 1.71 -.0124 1.71 .0124 1.7276 .03 1.7524 .03 1.77 .0124 1.77 -.0124 1.7524 -.03 1.7276 -.03|-|-|-
cross tower spray-stub H@pvc-grey|1.3 1.38 1.71 -.0124 1.71 .0124 1.7276 .03 1.7524 .03 1.77 .0124 1.77 -.0124 1.7524 -.03 1.7276 -.03|1.3 1.376 1.71 -.0124 1.71 .0124 1.7276 .03 1.7524 .03 1.77 .0124 1.77 -.0124 1.7524 -.03 1.7276 -.03|1.3 1.356 1.7 -.0166 1.7 .0166 1.7234 .04 1.7566 .04 1.78 .0166 1.78 -.0166 1.7566 -.04 1.7234 -.04|-
cross tower spray-cap M@pvc-grey|1.38 1.41 1.69 -.0207 1.69 .0207 1.7193 .05 1.7607 .05 1.79 .0207 1.79 -.0207 1.7607 -.05 1.7193 -.05|1.376 1.416 1.69 -.0207 1.69 .0207 1.7193 .05 1.7607 .05 1.79 .0207 1.79 -.0207 1.7607 -.05 1.7193 -.05|1.356 1.416 1.68 -.0249 1.68 .0249 1.7151 .06 1.7649 .06 1.8 .0249 1.8 -.0249 1.7649 -.06 1.7151 -.06|-
slab tower eliminator D@pvc-grey|1.84 1.96 .03 -.62 1.27 -.62 1.27 .62 .03 .62|1.84 1.96 .06 -.59 1.24 -.59 1.24 .59 .06 .59|1.81 1.93 .12 -.53 1.18 -.53 1.18 .53 .12 .53|2.02 2.04 .49 -.38 .81 -.38 1.03 -.16 1.03 .16 .81 .38 .49 .38 .27 .16 .27 -.16
slab tower eliminator-lime O@pvc-grey|1.96 1.962 .5 -.2 .72 -.27 .86 -.12 .8 .06 .62 .1 .47 -.02|-|-|-
slab tower deck-r L|2.02 2.05 0 -.63 .02 -.65 1.28 -.65 1.3 -.63 1.3 0 1.11 0 1.11 -.1905 .8405 -.46 .4595 -.46 .19 -.1905 .19 0 0 0|1.99 2.03 0 -.62 .03 -.65 1.27 -.65 1.3 -.62 1.3 0 1.11 0 1.11 -.1905 .8405 -.46 .4595 -.46 .19 -.1905 .19 0 0 0|1.93 2.02 0 -.61 .04 -.65 1.26 -.65 1.3 -.61 1.3 0 1.07 0 1.07 -.174 .824 -.42 .476 -.42 .23 -.174 .23 0 0 0|-
slab tower deck-l L|2.02 2.05 0 .63 .02 .65 1.28 .65 1.3 .63 1.3 0 1.11 0 1.11 .1905 .8405 .46 .4595 .46 .19 .1905 .19 0 0 0|1.99 2.03 0 .62 .03 .65 1.27 .65 1.3 .62 1.3 0 1.11 0 1.11 .1905 .8405 .46 .4595 .46 .19 .1905 .19 0 0 0|1.93 2.02 0 .61 .04 .65 1.26 .65 1.3 .61 1.3 0 1.07 0 1.07 .174 .824 .42 .476 .42 .23 .174 .23 0 0 0|-
slab tower deck-plate L|-|-|-|1.95 2.02 0 -.55 .1 -.65 1.2 -.65 1.3 -.55 1.3 .55 1.2 .65 .1 .65 0 .55
slab tower moss O@grp-weathered|2.05 2.052 1.05 .65 1.28 .65 1.3 .63 1.3 .42 1.2 .47 1.17 .56 1.08 .58|-|-|-
slab tower stud-1 C|2.084 2.109 1.104 .183 1.12 .183 1.12 .199 1.104 .199|2.084 2.109 1.097 .176 1.127 .176 1.127 .206 1.097 .206|-|-
slab tower stud-2 C|2.084 2.109 .833 .454 .849 .454 .849 .47 .833 .47|-|-|-
slab tower stud-3 C|2.084 2.109 .451 .454 .467 .454 .467 .47 .451 .47|2.084 2.109 .444 .447 .474 .447 .474 .477 .444 .477|-|-
slab tower stud-4 C|2.084 2.109 .18 .183 .196 .183 .196 .199 .18 .199|-|-|-
slab tower stud-5 C|2.084 2.109 .18 -.199 .196 -.199 .196 -.183 .18 -.183|2.084 2.109 .173 -.206 .203 -.206 .203 -.176 .173 -.176|-|-
slab tower stud-6 C|2.084 2.109 .451 -.47 .467 -.47 .467 -.454 .451 -.454|-|-|-
slab tower stud-7 C|2.084 2.109 .833 -.47 .849 -.47 .849 -.454 .833 -.454|2.084 2.109 .826 -.477 .856 -.477 .856 -.447 .826 -.447|-|-
slab tower stud-8 C|2.084 2.109 1.104 -.199 1.12 -.199 1.12 -.183 1.104 -.183|-|-|-
facet tower lug-rr H@galvanised-steel|-.615 -.585 .02 2.05 .1 2.05 .1 2.09 .08 2.11 .04 2.11 .02 2.09|-.63 -.57 .02 2.03 .1 2.03 .1 2.08 .07 2.11 .05 2.11 .02 2.08|-|-
facet tower lug-rl H@galvanised-steel|.585 .615 .02 2.05 .1 2.05 .1 2.09 .08 2.11 .04 2.11 .02 2.09|.57 .63 .02 2.03 .1 2.03 .1 2.08 .07 2.11 .05 2.11 .02 2.08|-|-
facet tower lug-fr H@galvanised-steel|-.615 -.585 1.2 2.05 1.28 2.05 1.28 2.09 1.26 2.11 1.22 2.11 1.2 2.09|-.63 -.57 1.2 2.03 1.28 2.03 1.28 2.08 1.25 2.11 1.23 2.11 1.2 2.08|-|-
facet tower lug-fl H@galvanised-steel|.585 .615 1.2 2.05 1.28 2.05 1.28 2.09 1.26 2.11 1.22 2.11 1.2 2.09|.57 .63 1.2 2.03 1.28 2.03 1.28 2.08 1.25 2.11 1.23 2.11 1.2 2.08|-|-
cross tower outlet-stub H@pvc-grey|1.3 1.386 .175 .2814 .175 .3186 .2014 .345 .2386 .345 .265 .3186 .265 .2814 .2386 .255 .2014 .255|1.3 1.376 .175 .2814 .175 .3186 .2014 .345 .2386 .345 .265 .3186 .265 .2814 .2386 .255 .2014 .255|-|-
cross tower outlet-blank C|1.386 1.416 .12 .2586 .12 .3414 .1786 .4 .2614 .4 .32 .3414 .32 .2586 .2614 .2 .1786 .2|1.376 1.416 .12 .2586 .12 .3414 .1786 .4 .2614 .4 .32 .3414 .32 .2586 .2614 .2 .1786 .2|1.3 1.416 .12 .2586 .12 .3414 .1786 .4 .2614 .4 .32 .3414 .32 .2586 .2614 .2 .1786 .2|1.3 1.416 .12 .2 .12 .4 .32 .4 .32 .2
cross tower overflow-stub L@pvc-grey|1.3 1.36 .31 -.3624 .31 -.3376 .3276 -.32 .3524 -.32 .37 -.3376 .37 -.3624 .3524 -.38 .3276 -.38|-|-|-
cross tower make-up-stub L@pvc-grey|1.3 1.35 .32 .4717 .32 .4883 .3317 .5 .3483 .5 .36 .4883 .36 .4717 .3483 .46 .3317 .46|-|-|-
slab fan-ring bridge-r D|-.02 .01 -.005 -.09 .985 -.09 .985 -.05 -.005 -.05|-.04 .013 -.005 -.1 .985 -.1 .985 -.04 -.005 -.04|-|-
slab fan-ring bridge-l D|-.02 .01 -.005 .05 .985 .05 .985 .09 -.005 .09|-.04 .013 -.005 .04 .985 .04 .985 .1 -.005 .1|-|-
slab fan-ring bridge D|-|-|-.132 -.03 .02 -.09 .96 -.09 .96 .09 .02 .09|-.2 -.07 .1 -.09 .88 -.09 .88 .09 .1 .09
slab fan-ring motor H@painted-steel|-.182 -.02 .4 -.0373 .4 .0373 .4527 .09 .5273 .09 .58 .0373 .58 -.0373 .5273 -.09 .4527 -.09|-.182 -.04 .4 -.0373 .4 .0373 .4527 .09 .5273 .09 .58 .0373 .58 -.0373 .5273 -.09 .4527 -.09|-.162 -.012 .37 -.05 .37 .05 .44 .12 .54 .12 .61 .05 .61 -.05 .54 -.12 .44 -.12|-.24 -.062 .34 -.062 .34 .062 .428 .15 .552 .15 .64 .062 .64 -.062 .552 -.15 .428 -.15
slab fan-ring terminal-box L@painted-steel|-.122 -.052 .45 .085 .53 .085 .53 .14 .45 .14|-.13 -.05 .44 .08 .54 .08 .54 .14 .44 .14|-|-
slab fan-ring guard-cross C|.022 .038 -.04 -.008 .482 -.008 .482 -.53 .498 -.53 .498 -.008 1.02 -.008 1.02 .008 .498 .008 .498 .53 .482 .53 .482 .008 -.04 .008|.013 .038 -.04 -.0125 .4775 -.0125 .4775 -.53 .5025 -.53 .5025 -.0125 1.02 -.0125 1.02 .0125 .5025 .0125 .5025 .53 .4775 .53 .4775 .0125 -.04 .0125|-.012 .038 -.04 -.025 .465 -.025 .465 -.53 .515 -.53 .515 -.025 1.02 -.025 1.02 .025 .515 .025 .515 .53 .465 .53 .465 .025 -.04 .025|-
cross fan-ring dirt-run-r-1 D|.36 .39 .022 -.532 .022 -.53 -.12 -.5041 -.12 -.5061|-|-|-
cross fan-ring dirt-run-r-2 D|.5 .53 .022 -.532 .022 -.53 -.2 -.4895 -.2 -.4915|-|-|-
cross fan-ring dirt-run-r-3 D|.62 .645 .022 -.532 .022 -.53 -.06 -.515 -.06 -.517|-|-|-
cross fan-ring dirt-run-l-1 D|.33 .36 .022 .53 .022 .532 -.08 .5134 -.08 .5114|-|-|-
cross fan-ring dirt-run-l-2 D|.57 .6 .022 .53 .022 .532 -.17 .497 -.17 .495|-|-|-
facet fan-ring dirt-run-f-1 D|-.12 -.09 1.02 .022 1.022 .022 .9906 -.15 .9886 -.15|-|-|-
facet fan-ring dirt-run-f-2 D|.04 .07 1.02 .022 1.022 .022 .9797 -.21 .9777 -.21|-|-|-
facet fan-ring dirt-run-f-3 D|.15 .175 1.02 .022 1.022 .022 1.0052 -.07 1.0032 -.07|-|-|-
facet fan-ring dirt-run-b-1 D|-.05 -.02 -.042 .022 -.04 .022 -.0123 -.13 -.0143 -.13|-|-|-
cross fan fan-hub H@aluminium|0 .055 -.07 -.029 -.07 .029 -.029 .07 .029 .07 .07 .029 .07 -.029 .029 -.07 -.029 -.07|-|-|-
cross fan fan-blade-1 L@aluminium|.012 .042 .0672 .0177 .198 .0849 .3465 .2475 .3111 .3111 .2333 .3465 .099 .1838 .0177 .0672|-|-|-
cross fan fan-blade-2 O@aluminium|.012 .042 -.0177 .0672 -.0849 .198 -.2475 .3465 -.3111 .3111 -.3465 .2333 -.1838 .099 -.0672 .0177|-|-|-
cross fan fan-blade-3 O@aluminium|.012 .042 -.0672 -.0177 -.198 -.0849 -.3465 -.2475 -.3111 -.3111 -.2333 -.3465 -.099 -.1838 -.0177 -.0672|-|-|-
cross fan fan-blade-4 O@aluminium|.012 .042 .0177 -.0672 .0849 -.198 .2475 -.3465 .3111 -.3111 .3465 -.2333 .1838 -.099 .0672 -.0177|-|-|-
cross fan fan-wheel O@aluminium|-|0 .06 .0707 0 .2051 .0778 .3323 .2333 .2828 .3111 .1909 .3182 .099 .1838 0 .0707 -.0778 .2051 -.2333 .3323 -.3111 .2828 -.3182 .1909 -.1838 .099 -.0707 0 -.2051 -.0778 -.3323 -.2333 -.2828 -.3111 -.1909 -.3182 -.099 -.1838 0 -.0707 .0778 -.2051 .2333 -.3323 .3111 -.2828 .3182 -.1909 .1838 -.099|-.035 .065 .0849 0 .2192 .0636 .3323 .2051 .2687 .297 .1626 .3182 .0849 .198 0 .0849 -.0636 .2192 -.2051 .3323 -.297 .2687 -.3182 .1626 -.198 .0849 -.0849 0 -.2192 -.0636 -.3323 -.2051 -.2687 -.297 -.1626 -.3182 -.0849 -.198 0 -.0849 .0636 -.2192 .2051 -.3323 .297 -.2687 .3182 -.1626 .198 -.0849|-
""")
well(coarse, "tower", "basin-shell", "hull", GRP, .12, .5, 0, 1.3, .65, .12)
well(coarse, "tower", "casing-shell", "hull", GRP, .98, 1.93, 0, 1.3, .65, .12)
hoop(fine, "tower", "collar", "holo", GRP, .65, 2.05, 2.084, .53, .53, .07)
hoop(half, "tower", "collar", "holo", GRP, .65, 2.03, 2.084, .53, .53, .07)
hoop(coarse, "tower", "collar", "cyan", GRP, .65, 2.02, 2.084, .53, .53, .11)
hoop(speck, "tower", "collar", "cyan", GRP, .65, 2.02, 2.084, .53, .53, .15)
hoop(fine, "fan-ring", "ring-flange", "hull-lift", GRP, .49, -.282, -.252, .53, .53, .068)
hoop(half, "fan-ring", "ring-flange", "hull-lift", GRP, .49, -.282, -.222, .53, .53, .068)
hoop(coarse, "fan-ring", "ring-flange", "hull-lift", GRP, .49, -.282, -.162, .53, .53, .1)
hoop(fine, "fan-ring", "ring-shell", "hull", GRP, .49, -.252, .022, .48, .53, .03)
hoop(half, "fan-ring", "ring-shell", "hull", GRP, .49, -.222, .013, .48, .53, .06)
hoop(coarse, "fan-ring", "ring-shell", "hull", GRP, .49, -.162, -.012, .48, .53, .12)
hoop(speck, "fan-ring", "ring-shell", "hull", GRP, .49, -.282, -.062, .46, .53, .15)
hoop(fine, "fan-ring", "guard-hoop-1", "holo", ZINC, .49, .022, .038, .138, .138, .016)
hoop(fine, "fan-ring", "guard-hoop-2", "holo", ZINC, .49, .022, .038, .258, .258, .016)
hoop(fine, "fan-ring", "guard-hoop-3", "holo", ZINC, .49, .022, .038, .378, .378, .016)
hoop(fine, "fan-ring", "guard-hoop-4", "holo", ZINC, .49, .022, .038, .508, .508, .016)
hoop(half, "fan-ring", "guard-hoop-2", "holo", ZINC, .49, .013, .038, .2625, .2625, .025)
hoop(half, "fan-ring", "guard-hoop-4", "holo", ZINC, .49, .013, .038, .53, .53, .03)
hoop(coarse, "fan-ring", "guard-hoop-4", "holo", ZINC, .49, -.012, .038, .53, .53, .05)
hoop(speck, "fan-ring", "guard-rim", "cyan", ZINC, .49, -.062, .038, .53, .53, .15)
s.finish(
    ["A used open cooling tower stands drained on two bearers: a square navy hull over a lime-crusted basin, a dark band of sloping louvres between four pale corner posts, a round hole in the deck ringed by empty cyan studs, a capped magenta spray stub, and the flared fan ring set down beside it under its cyan wire guard.",
     "Ein gebrauchter offener Kühlturm steht entleert auf zwei Kanthölzern: ein quadratischer marineblauer Rumpf über einer kalkverkrusteten Wanne, ein dunkles Band schräger Lamellen zwischen vier hellen Eckpfosten, ein rundes Loch im Deck mit einem Kranz leerer zyanblauer Stehbolzen, ein magentafarben verschlossener Sprührohrstutzen und daneben der ausgestellte Lüfterring unter seinem zyanblauen Schutzgitter.",
     "Tower 1.30 by 1.30 m and 2.08 m high on bearers of 100 mm: basin to 0.60 m, louvre band to 1.08 m, casing to 2.15 m, deck hole 920 mm across under a collar of 1.06 m; the fan ring 1.06 m across and 320 mm high lies 270 mm ahead of the tower.",
     "Turm 1,30 mal 1,30 m und 2,08 m hoch auf Kanthölzern von 100 mm: Wanne bis 0,60 m, Lamellenband bis 1,08 m, Gehäuse bis 2,15 m, Decköffnung 920 mm weit unter einem Kragen von 1,06 m; der Lüfterring von 1,06 m Durchmesser und 320 mm Höhe liegt 270 mm vor dem Turm."],
    [["Every round part is an octagon and the ring shell a true flared frustum, its flare doubled; basin and casing are four walls of 30 mm with floor, fill and eliminator inside, the deck two halves around the open hole; each face has four sloping slats of 55 mm with paper slits between them, the lowest limed pale whole, the three above it with a holo lime crust of 35 mm and two crystals along the outer lip; dirt runs are hull-deep streaks of 25 to 30 mm down the ring shell, three on each elevation face; the lime line is a holo band with runs 2 mm proud of the basin, chalking a paler band with drips under the deck edge; studs are cyan nodes of 16 mm, the blank a cyan octagon, the spray cap the one magenta mark; guard as a cyan cross under four holo hoops, one blade paler.",
      "Jedes runde Teil ist ein Achteck und der Ringmantel ein echter ausgestellter Kegelstumpf mit verdoppelter Ausstellung; Wanne und Gehäuse sind vier Wände von 30 mm mit Boden, Füllkörper und Tropfenabscheider darin, das Deck zwei Hälften um das offene Loch; jede Seite hat vier schräge Lamellen von 55 mm mit Papierschlitzen dazwischen, die unterste ganz hell verkalkt, die drei darüber mit einer Holo-Kalkkruste von 35 mm und zwei Kristallen entlang der Außenlippe; Schmutzläufe sind tiefblaue Streifen von 25 bis 30 mm den Ringmantel hinab, drei je Ansichtsseite; die Kalklinie ist ein Holo-Band mit Läufen 2 mm vor der Wanne, die Kreidung ein helleres Band mit Tropfnasen unter der Deckkante; Stehbolzen sind zyanblaue Knoten von 16 mm, der Blinddeckel ein zyanblaues Achteck, die Sprührohrkappe die eine magentafarbene Marke; das Gitter ein zyanblaues Kreuz unter vier Holo-Reifen, eine Schaufel heller.",
      "Spray laterals, fill and eliminator supports, panel joints, ribs of the ring, hatch edge profile, eyes of the lugs, bolt holes of the flange.",
      "Sprühäste, Auflager von Füllkörper und Tropfenabscheider, Plattenfugen, Rippen des Rings, Randprofil der Luke, Augen der Hebeösen, Schraubenlöcher des Flansches."],
     ["Walls of 60 mm, three slats of 80 mm per face, four studs of 30 mm, lime band 20 mm proud with one run per side, the two latches one cyan bar on the hatch, the fan one four-pointed wheel, the guard a cross of 25 mm with two hoops, bridge bars 60 mm wide.",
      "Wände von 60 mm, drei Lamellen von 80 mm je Seite, vier Stehbolzen von 30 mm, Kalkband 20 mm vorstehend mit einem Lauf je Seite, die zwei Verschlüsse ein zyanblauer Riegel auf der Luke, der Lüfter ein vierzackiges Rad, das Gitter ein Kreuz von 25 mm mit zwei Reifen, Brückenstäbe 60 mm breit.",
      "Chalking, moss, lime patch on the eliminator, spray header, overflow and make-up stubs, fan hub, four of eight studs, two of four hoops, lime crust of the upper slats, dirt runs of the ring.",
      "Kreidung, Moos, Kalkfleck auf dem Tropfenabscheider, Sprührohr, Überlauf- und Nachspeisestutzen, Lüfternabe, vier von acht Stehbolzen, zwei von vier Reifen, Kalkkruste der oberen Lamellen, Schmutzläufe des Rings."],
     ["Basin and casing are one seamless shell of 120 mm each, two slats of 120 mm per face, collar and stud crown one cyan ring, outlet and blank one cyan octagon, spray cap a magenta node of 120 mm, the two bridge bars one beam under the motor, guard a cross of 50 mm in one rim hoop, lime a plain band of 80 mm.",
      "Wanne und Gehäuse sind je eine fugenlose Schale von 120 mm, zwei Lamellen von 120 mm je Seite, Kragen und Bolzenkranz ein zyanblauer Ring, Ablauf und Blinddeckel ein zyanblaues Achteck, die Sprührohrkappe ein magentafarbener Knoten von 120 mm, die zwei Brückenstäbe ein Balken unter dem Motor, das Gitter ein Kreuz von 50 mm in einem Randreifen, der Kalk ein glattes Band von 80 mm.",
      "Cross members, lugs, latch, lime runs and the rear lime band, limed slats, terminal box, single studs.",
      "Querträger, Hebeösen, Verschluss, Kalkläufe und das hintere Kalkband, verkalkte Lamellen, Klemmenkasten, einzelne Stehbolzen."],
     ["Basin block with a holo lime belt of 100 mm, one dark recessed louvre block, casing block, chamfered deck, a cyan collar of 150 mm wall around the dark eliminator, a cyan outlet block, the ring one flared shell under a cyan guard rim with the motor on its bridge inside, bearers 120 mm wide.",
      "Wannenblock mit einem Holo-Kalkgürtel von 100 mm, ein dunkler zurückgesetzter Lamellenblock, Gehäuseblock, gefastes Deck, ein zyanblauer Kragen mit 150 mm Wandung um den dunklen Tropfenabscheider, ein zyanblauer Ablaufblock, der Ring ein ausgestellter Mantel unter einem zyanblauen Gitterrand mit dem Motor auf seiner Brücke darin, Kanthölzer 120 mm breit.",
      "Corner posts, single slats, skids, hatch, spray stub and cap, fan wheel, guard cross, flange.",
      "Eckpfosten, einzelne Lamellen, Kufen, Luke, Sprührohrstutzen und Kappe, Lüfterrad, Gitterkreuz, Flansch."]])
fine_lines(s, {50: 0.13, 100: 0.11, 200: 0.08, 500: 0.05}, {50: 0.13, 100: 0.11, 200: 0.09, 500: 0.08})
paint_order(s)
ring_on_top(s)
