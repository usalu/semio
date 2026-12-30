"""🔥 A reclaimed cast-iron column stove stands strapped on its pallet: three navy octagon drums on paw feet, the fire door and the ring under the lid glowing cyan, the tent of the two lashing straps in magenta, the heat-blued flue elbow waiting in front.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import math
import sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from bench_c import octa, r4
from fine_lines import fine_lines
from paint_order import paint_order

TONES = dict(D="hull-deep", H="hull", L="hull-lift", V="visor", O="holo", C="cyan", M="magenta")
LEG = (-.36717, .93016)


def eight(cx, cz, r):
    """🛑 The eight corners (ahead, left) of an octagon of half width `r`, flats to the four sides."""
    return " ".join(f"{r4(a):g} {r4(b):g}" for a, b in octa(cx, cz, r))


def hull(points):
    """🪢 The convex outline of projected ring corners."""
    points = sorted({(r4(a), r4(b)) for a, b in points})
    chain = []
    for run in (points, points[::-1]):
        side = []
        for p in run:
            while len(side) > 1 and (side[-1][0] - side[-2][0]) * (p[1] - side[-2][1]) - (side[-1][1] - side[-2][1]) * (p[0] - side[-2][0]) <= 1e-9:
                side.pop()
            side.append(p)
        chain += side[:-1]
    return [list(p) for p in chain]


def castings(plant, design):
    """🏺 `drum` (cx cz, then y r pairs) is an upright faceted drum, `well` (cx cz wall y0 y1 r) an open octagonal socket, `pipe` (wall r, then two rings x y ax ay) one mitred octagonal length of the flue, `band` (z0 z1, then t h pairs) a plate in the slope of a strap leg: t up the leg, h outward."""
    for line in design.strip().splitlines():
        label, *cells = line.split("|")
        kind, bone, name, finish = label.split()
        tone, _, material = finish.partition("@")
        swatch, mat = TONES[tone], material or None
        for sheet, cell in zip(plant.sheets, cells, strict=True):
            if cell.strip() == "-":
                continue
            values = list(map(float, cell.split()))
            ox, oy, oz = plant.fig.frames[bone]["o"]
            if kind == "band":
                z0, z1, *pairs = values
                side = -1 if "back" in bone else 1
                sheet.plate(bone, name, swatch, [(side * (LEG[0] * t + LEG[1] * h), LEG[1] * t - LEG[0] * h) for t, h in zip(pairs[::2], pairs[1::2])], z0 - oz, z1 - oz, role="body", mat=mat)
                continue
            if kind == "pipe":
                wall, r, *rings = values
                stations = [rings[:4], rings[4:]]
                ring = lambda s, q: [[r4(s[0] + a * s[2]), r4(s[1] + a * s[3]), r4(b)] for a, b in octa(0, 0, q)]
                corners = [*ring(stations[0], r), *ring(stations[1], r), *ring(stations[0], r - wall), *ring(stations[1], r - wall)]
                faces = []
                for i in range(8):
                    j = (i + 1) % 8
                    for a, b, c, d in ((i, j, 8 + j, 8 + i), (16 + j, 16 + i, 24 + i, 24 + j), (j, i, 16 + i, 16 + j), (8 + i, 8 + j, 24 + j, 24 + i)):
                        faces += [[a, b, c], [a, c, d]]
                volume = sum(sum(corners[a][k] * (corners[b][(k + 1) % 3] * corners[c][(k + 2) % 3] - corners[b][(k + 2) % 3] * corners[c][(k + 1) % 3]) for k in range(3)) for a, b, c in faces)
                sheet._solid(bone, name, swatch, mat, "body", {"kind": "polyhedron", "vertices": corners, "triangles": faces if volume > 0 else [[a, c, b] for a, b, c in faces]})
                outer = corners[:16]
                views = dict(e=hull((x, y) for x, y, _ in outer), f=hull((z + oz, y + oy) for _, y, z in outer), p=hull((x + ox, z + oz) for x, _, z in outer))
            else:
                cx, cz, *rest = values
                if kind == "well":
                    wall, y0, y1, r = rest
                    steps = [(y0, r), (y1, r)]
                    sheet._solid(bone, name, swatch, mat, "body", {"kind": "extrude", "plane": "zx", "profile": [[r4(b), r4(a)] for a, b in octa(cx, cz, r)], "holes": [[[r4(b), r4(a)] for a, b in octa(cx, cz, r - wall)][::-1]], "from": y0, "to": y1})
                else:
                    steps = list(zip(rest[::2], rest[1::2]))
                    for i, ((y0, r0), (y1, r1)) in enumerate(zip(steps, steps[1:])):
                        big = max(r0, r1)
                        place = {"transform": {"translation": [cx, 0, cz]}} if cx or cz else {}
                        taper = {} if r0 == r1 else {"taperTo": [r4(r0 / big), r4(r1 / big)]}
                        sheet._solid(bone, f"{name}-{i}" if i else name, swatch, mat, "body", {"kind": "extrude", "plane": "zx", "profile": [[r4(b), r4(a)] for a, b in octa(0, 0, big)], "from": y0, "to": y1, **taper, **place})
                wide = max(r for _, r in steps)
                outer = [[cx + a, y, cz + b] for y, r in steps for a in (-r, r) for b in (-r, r)]
                contour = [(-r, y) for y, r in steps] + [(r, y) for y, r in reversed(steps)]
                views = dict(e=[[r4(cx + a), r4(y)] for a, y in contour], f=[[r4(cz + oz + a), r4(y + oy)] for a, y in contour], p=[[r4(a + ox), r4(b + oz)] for a, b in octa(cx, cz, wide)])
            order = sheet._order(bone, outer, 0)
            for view, points in views.items():
                sheet._shape(bone, name, swatch, "body", order, {"kind": "poly", "points": points, "closed": True}, views=view)


s = Plant("reclaimed-cast-iron-stove", "cast-iron-rusted", "cast-iron-blacked", "🧱️components")
s.cut(f"""
sail pallet comb-near D@spruce-weathered|-.4 -.3 -.6 0 .6 0 .6 .1 .455 .1 .455 .04 .437 .022 .0905 .022 .0725 .04 .0725 .1 -.0725 .1 -.0725 .04 -.0905 .022 -.437 .022 -.455 .04 -.455 .1 -.6 .1|-.4 -.3 -.6 0 .6 0 .6 .1 .45 .1 .45 .06 .42 .03 .11 .03 .08 .06 .08 .1 -.08 .1 -.08 .06 -.11 .03 -.42 .03 -.45 .06 -.45 .1 -.6 .1|-.4 -.28 -.6 0 .6 0 .6 .1 .44 .1 .44 .045 .08 .045 .08 .1 -.08 .1 -.08 .045 -.44 .045 -.44 .1 -.6 .1|-
sail pallet comb-centre D@spruce-weathered|-.0725 .0725 -.6 0 .6 0 .6 .1 .455 .1 .455 .04 .437 .022 .0905 .022 .0725 .04 .0725 .1 -.0725 .1 -.0725 .04 -.0905 .022 -.437 .022 -.455 .04 -.455 .1 -.6 .1|-.075 .075 -.6 0 .6 0 .6 .1 .45 .1 .45 .06 .42 .03 .11 .03 .08 .06 .08 .1 -.08 .1 -.08 .06 -.11 .03 -.42 .03 -.45 .06 -.45 .1 -.6 .1|-.075 .075 -.6 0 .6 0 .6 .1 .44 .1 .44 .045 .08 .045 .08 .1 -.08 .1 -.08 .045 -.44 .045 -.44 .1 -.6 .1|-
sail pallet comb-far D@spruce-weathered|.3 .4 -.6 0 .6 0 .6 .1 .455 .1 .455 .04 .437 .022 .0905 .022 .0725 .04 .0725 .1 -.0725 .1 -.0725 .04 -.0905 .022 -.437 .022 -.455 .04 -.455 .1 -.6 .1|.3 .4 -.6 0 .6 0 .6 .1 .45 .1 .45 .06 .42 .03 .11 .03 .08 .06 .08 .1 -.08 .1 -.08 .06 -.11 .03 -.42 .03 -.45 .06 -.45 .1 -.6 .1|.28 .4 -.6 0 .6 0 .6 .1 .44 .1 .44 .045 .08 .045 .08 .1 -.08 .1 -.08 .045 -.44 .045 -.44 .1 -.6 .1|-
sail pallet cross-board-rear H@spruce-weathered|-.4 .4 -.6 .1 -.455 .1 -.455 .122 -.6 .122|-|-|-
sail pallet cross-board-middle H@spruce-weathered|-.4 .4 -.0725 .1 .0725 .1 .0725 .122 -.0725 .122|-|-|-
sail pallet cross-board-front H@spruce-weathered|-.4 .4 .455 .1 .6 .1 .6 .122 .455 .122|-|-|-
sail pallet cross-layer H@spruce-weathered|-|-.4 .4 -.6 .1 .6 .1 .6 .122 -.6 .122|-|-
sail pallet board-near L@spruce-weathered|-.4 -.255 -.6 .122 .6 .122 .6 .144 -.6 .144|-.4 -.23 -.6 .122 .6 .122 .6 .144 -.6 .144|-.4 -.22 -.6 .1 .6 .1 .6 .144 -.6 .144|-
sail pallet board-fresh C@spruce-new|-.2138 -.1138 -.6 .122 .6 .122 .6 .144 -.6 .144|-.2 -.11 -.6 .122 .6 .122 .6 .144 -.6 .144|-.22 -.1 -.6 .1 .6 .1 .6 .144 -.6 .144|-
sail pallet board-centre L@spruce-weathered|-.0725 .0725 -.6 .122 .6 .122 .6 .144 -.6 .144|-.08 .16 -.6 .122 .6 .122 .6 .144 -.6 .144|-.1 .4 -.6 .1 .6 .1 .6 .144 -.6 .144|-
sail pallet board-inner H@spruce-weathered|.1138 .2138 -.6 .122 .6 .122 .6 .144 -.6 .144|-|-|-
sail pallet board-far L@spruce-weathered|.255 .4 -.6 .122 .6 .122 .6 .144 -.6 .144|.19 .4 -.6 .122 .6 .122 .6 .144 -.6 .144|-|-
sail pallet pallet-block H@spruce-weathered|-|-|-|-.4 .4 -.56 0 .56 0 .6 .04 .6 .144 -.6 .144 -.6 .04
slab hearth-plate hearth-plate D@sheet-steel-plate|0 .008 -.45 -.4 .52 -.4 .55 -.37 .55 .37 .52 .4 -.45 .4|0 .012 -.45 -.4 .51 -.4 .55 -.36 .55 .36 .51 .4 -.45 .4|0 .02 -.45 -.4 .49 -.4 .55 -.34 .55 .34 .49 .4 -.45 .4|0 .075 -.45 -.4 .45 -.4 .55 -.3 .55 .3 .45 .4 -.45 .4
slab hearth-plate scorch V@sheet-steel-plate|.004 .01 .08 -.14 .30 -.17 .36 -.10 .33 .02 .38 .09 .29 .18 .08 .13|.004 .016 .08 -.16 .32 -.18 .38 -.08 .34 .04 .38 .12 .29 .19 .08 .14|-|-
slab stove skirt-light L|.09 .106 {eight(0, 0, .218)}|-|-|-
slab stove ring-ash L|.3 .33 {eight(0, 0, .2)}|.295 .335 {eight(0, 0, .202)}|-|-
slab stove fire-chamber H|.33 .8 {eight(0, 0, .18)}|.335 .795 {eight(0, 0, .18)}|.33 .79 {eight(0, 0, .18)}|.33 1.02 {eight(0, 0, .18)}
slab stove ring-belt L|.8 .83 {eight(0, 0, .192)}|.795 .835 {eight(0, 0, .194)}|.79 .84 {eight(0, 0, .197)}|-
slab stove upper-body H|.83 1.035 {eight(0, 0, .18)}|.835 1.03 {eight(0, 0, .18)}|.84 1.02 {eight(0, 0, .18)}|-
slab stove top-plate L|1.088 1.1 {eight(0, 0, .21)}|-|-|-
facet stove panel-fire-near L|-.187 -.17 -.045 .36 .045 .36 .06 .375 .06 .755 .045 .77 -.045 .77 -.06 .755 -.06 .375|-.188 -.17 -.04 .37 .04 .37 .06 .39 .06 .74 .04 .76 -.04 .76 -.06 .74 -.06 .39|-|-
facet stove panel-fire-far L|.17 .187 -.045 .36 .045 .36 .06 .375 .06 .755 .045 .77 -.045 .77 -.06 .755 -.06 .375|.17 .188 -.04 .37 .04 .37 .06 .39 .06 .74 .04 .76 -.04 .76 -.06 .74 -.06 .39|-|-
facet stove rust-fire O|-.196 -.18 -.058 .645 -.02 .615 .03 .63 .052 .69 .012 .74 -.044 .72|-.202 -.18 -.055 .60 0 .57 .055 .61 .05 .69 -.01 .72 -.055 .68|-|-
facet stove rust-upper O|-.19 -.17 .012 .90 .058 .885 .10 .93 .075 .985 .025 .97|-|-|-
cross stove rust-front O|.17 .188 .715 -.05 .705 .01 .735 .055 .775 .03 .765 -.035|-|-|-
slab stove fire-door D|.42 .68 .15 -.09 .1665 -.105 .192 -.0795 .192 .0795 .1665 .105 .15 .09|.41 .69 .14 -.09 .164 -.112 .196 -.081 .196 .081 .164 .112 .14 .09|-|-
slab stove fire-light C|.455 .645 .145 -.09 .163 -.114 .1975 -.082 .1975 .082 .163 .114 .145 .09|.45 .65 .14 -.092 .164 -.12 .206 -.083 .206 .083 .164 .12 .14 .092|.41 .69 .12 -.092 .15 -.128 .2 -.083 .2 .083 .15 .128 .12 .092|.4 .7 .1 -.105 .12 -.135 .195 -.08 .195 .08 .12 .135 .1 .105
slab stove fire-bar D|.542 .558 .145 -.09 .163 -.118 .203 -.084 .203 .084 .163 .118 .145 .09|-|-|-
slab stove bolt-latch L@steel-bolt|.53 .57 .17 -.1 .222 -.1 .234 -.088 .234 -.072 .222 -.06 .17 -.06|.52 .58 .17 -.105 .216 -.105 .234 -.088 .234 -.062 .216 -.045 .17 -.045|-|-
slab stove hinge-low L|.455 .495 .14 .1 .17 .1 .17 .124 .14 .124|-|-|-
slab stove hinge-high L|.605 .645 .14 .1 .17 .1 .17 .124 .14 .124|-|-|-
slab stove ash-door H|.15 .28 .17 -.09 .193 -.0915 .202 -.0835 .202 .0835 .193 .0915 .17 .09|.145 .285 .17 -.09 .195 -.095 .208 -.083 .208 .083 .195 .095 .17 .09|.13 .29 .15 -.09 .19 -.1 .206 -.085 .206 .085 .19 .1 .15 .09|-
cross stove rosette O|.195 .212 .1775 -.012 .1935 -.012 .1935 -.028 .2065 -.04 .2285 -.04 .2415 -.028 .2415 -.012 .2575 -.012 .2575 .012 .2415 .012 .2415 .028 .2285 .04 .2065 .04 .1935 .028 .1935 .012 .1775 .012|.2 .226 .1775 -.018 .1995 -.04 .2355 -.04 .2575 -.018 .2575 .018 .2355 .04 .1995 .04 .1775 .018|-|-
cross stove rosette-boss D|.21 .221 .2055 0 .2175 -.012 .2295 0 .2175 .012|-|-|-
slab stove ash-latch L|.205 .23 .19 -.086 .226 -.086 .226 -.064 .19 -.064|-|-|-
slab stove lid-light C|1.098 1.107 {eight(.07, 0, .088)}|1.098 1.11 {eight(.07, 0, .092)}|1.09 1.118 {eight(.065, 0, .092)}|1.09 1.135 {eight(.07, 0, .1)}
slab stove lid H|1.1 1.115 {eight(.07, 0, .066)}|1.1 1.124 {eight(.07, 0, .06)}|-|-
slab stove cement-crust O@furnace-cement|1.098 1.113 -.058 -.02 -.026 -.034 -.026 .0348 -.0752 .084 -.1448 .084 -.194 .0348 -.194 -.0348 -.1448 -.084 -.082 -.084 -.096 -.05 -.133 -.052 -.162 -.022 -.162 .022 -.133 .052 -.087 .052 -.058 .022|1.098 1.12 {eight(-.11, 0, .083)}|-|-
slab stove throat D@cast-iron-sooted|1.099 1.118 {eight(-.11, 0, .05)}|1.099 1.124 {eight(-.11, 0, .045)}|1.09 1.12 {eight(-.11, 0, .036)}|-
sail pallet hook-front-near O@steel-zinc|-.158 -.102 .6 .096 .608 .096 .608 .14 .6 .146|-|-|-
sail pallet hook-front-far O@steel-zinc|.102 .158 .6 .096 .608 .096 .608 .14 .6 .146|-|-|-
sail pallet hook-back-near O@steel-zinc|-.158 -.102 -.6 .096 -.608 .096 -.608 .14 -.6 .146|-|-|-
sail pallet hook-back-far O@steel-zinc|.102 .158 -.6 .096 -.608 .096 -.608 .14 -.6 .146|-|-|-
""")
STRAPS = "\n".join(f"""
band strap-{a}-{b} end-{a}-{b} M@polyester-webbing|{z[0]} 0 .002 .142 .002 .142 -.011 0 -.011|{z[1]} 0 .002 .142 .002 .142 -.018 0 -.018|{z[2]} 0 .002 .142 .002 .142 -.034 0 -.034|{z[3]} 0 .002 .142 .002 .142 -.077 0 -.077
band strap-{a}-{b}-run run-{a}-{b} M@polyester-webbing|{z[0]} 0 .002 1.043 .002 1.043 -.011 0 -.011|{z[1]} 0 .002 1.043 .002 1.043 -.018 0 -.018|{z[2]} 0 .002 1.043 .002 1.043 -.028 0 -.028|{z[3]} 0 .002 1.043 .002 1.043 -.077 0 -.077""".strip() for a, z in (("l", (".105 .155", ".1 .16", ".095 .165", ".105 .18")), ("r", ("-.155 -.105", "-.16 -.1", "-.165 -.095", "-.18 -.105"))) for b in ("front", "back"))
castings(s, STRAPS + """
band strap-l-ratchet ratchet-l O@steel-zinc|.098 .162 -.06 0 -.06 .024 -.048 .034 .02 .034 .06 .018 .06 0|.095 .165 -.065 0 -.065 .028 -.045 .038 .045 .038 .065 .028 .065 0|-|-
band strap-r-ratchet ratchet-r O@steel-zinc|-.162 -.098 -.06 0 -.06 .024 -.048 .034 .02 .034 .06 .018 .06 0|-.165 -.095 -.065 0 -.065 .028 -.045 .038 .045 .038 .065 .028 .065 0|-|-
drum stove foot-front-far D|.115 .115 0 .03 .048 .015 .08 .03|.115 .115 0 .03 .08 .02|.115 .115 0 .03 .08 .03|-
drum stove foot-front-near D|.115 -.115 0 .03 .048 .015 .08 .03|.115 -.115 0 .03 .08 .02|.115 -.115 0 .03 .08 .03|-
drum stove foot-back-far D|-.115 .115 0 .03 .048 .015 .08 .03|-.115 .115 0 .03 .08 .02|-.115 .115 0 .03 .08 .03|-
drum stove foot-back-near D|-.115 -.115 0 .03 .048 .015 .08 .03|-.115 -.115 0 .03 .08 .02|-.115 -.115 0 .03 .08 .03|-
drum stove skirt D|0 0 .08 .205 .09 .215 .115 .2|0 0 .08 .215 .115 .215|0 0 .08 .215 .12 .215|0 0 .073 .215 .15 .215
drum stove ash-pit D|0 0 .115 .19 .3 .19|0 0 .115 .19 .295 .19|0 0 .12 .19 .33 .19|0 0 .15 .195 .33 .195
drum stove cornice L|0 0 1.035 .18 1.088 .206|0 0 1.03 .18 1.075 .21 1.1 .21|0 0 1.02 .18 1.06 .21 1.1 .21|0 0 1.02 .21 1.1 .21
drum stove lid-knob L@cast-iron-blacked|.07 0 1.115 .01 1.138 .017|.07 0 1.124 .018 1.14 .018|-|-
well stove collar H@cast-iron-sooted|-.11 0 .01 1.1 1.16 .059|-.11 0 .014 1.1 1.16 .059|-.11 0 .024 1.09 1.16 .06|-
drum stove collar-stub D@cast-iron-sooted|-|-|-|-.11 0 1.09 .06 1.175 .06
pipe elbow flue-socket O@sheet-steel-blued|.008 .062 0 0 1 0 0 .14 1 .4142|.012 .062 0 0 1 0 0 .15 1 .4142|.02 .062 0 .006 1 0 0 .155 1 .4142|-
pipe elbow flue-bend V@sheet-steel-blued|.008 .062 0 .14 1 .4142 -.08 .22 .4142 1|.012 .062 0 .15 1 .4142 -.07 .22 .4142 1|.02 .062 0 .155 1 .4142 -.065 .22 .4142 1|-
pipe elbow flue-arm O@sheet-steel-blued|.008 .062 -.08 .22 .4142 1 -.22 .22 0 1|.012 .062 -.07 .22 .4142 1 -.22 .22 0 1|.02 .062 -.065 .22 .4142 1 -.22 .22 0 1|-
drum elbow elbow-socket O@sheet-steel-blued|-|-|-|0 0 .073 .062 .282 .062
""")
s.cut("""
slab strap-l-front-top top-l-front M@polyester-webbing|-.008 .002 -.165 -.025 0 -.025 0 .025 -.165 .025|-.012 .002 -.165 -.03 0 -.03 0 .03 -.165 .03|-|-
slab strap-l-back-top top-l-back M@polyester-webbing|-.008 .002 0 -.025 .165 -.025 .165 .025 0 .025|-.012 .002 0 -.03 .165 -.03 .165 .03 0 .03|-|-
slab strap-r-front-top top-r-front M@polyester-webbing|-.008 .002 -.165 -.025 0 -.025 0 .025 -.165 .025|-.012 .002 -.165 -.03 0 -.03 0 .03 -.165 .03|-|-
slab strap-r-back-top top-r-back M@polyester-webbing|-.008 .002 0 -.025 .165 -.025 .165 .025 0 .025|-.012 .002 0 -.03 .165 -.03 .165 .03 0 .03|-|-
cross elbow elbow-arm V@sheet-steel-blued|-|-|-|-.22 -.0257 .158 -.0257 .158 .0257 .1943 .062 .2457 .062 .282 .0257 .282 -.0257 .2457 -.062 .1943 -.062
""")
s.finish(
    ["A reclaimed cast-iron column stove stands on its hearth plate, strapped upright on a Euro pallet with its loose flue elbow: three navy octagon drums between lighter rings, the fire door and the ring under the lid glowing cyan, two magenta straps drawn as a steep tent.",
     "Ein gebrauchter gusseiserner Säulenofen steht auf seinem Ofenblech, aufrecht auf einer Europalette verzurrt, davor sein loser Rauchrohrbogen: drei marineblaue Achtecktrommeln zwischen helleren Ringen, Feuertür und Ring unter dem Deckel leuchten zyanblau, zwei magentafarbene Gurte spannen ein steiles Zelt.",
     "The slim column of skirt, ash pit, fire chamber and upper body under a flaring cornice, set in on four small paw feet; the fire door wrapped round three facets at mid height so that its light shows from the front and from the side; collar behind and lid ahead on the top plate; the straps falling from the top plate to both pallet ends.",
     "Die schlanke Säule aus Sockelring, Aschenraum, Feuerraum und Oberteil unter einem ausladenden Gesims, eingerückt auf vier kleinen Tatzenfüssen; die Feuertür auf halber Höhe über drei Facetten gezogen, so dass ihr Licht von vorn und von der Seite zu sehen ist; Stutzen hinten und Deckel vorn auf der Deckplatte; die Gurte fallen von der Deckplatte zu beiden Palettenenden."],
    [["Every casting an octagon with flats to the four sides; waisted feet; one raised panel on each side facet of the fire chamber; fire door as a dark leaf with a cyan light 160 mm high behind one grate bar, the replaced steel latch as a lighter block; draught rosette as a cross-shaped plate; three rust blooms as holo plates; the crust of furnace cement as an open ring with its crack; flue elbow as three hollow mitred lengths, the middle one heat-blued; webbing 13 mm and hearth plate 8 mm thick; the replaced deck board in cyan.",
      "Jedes Gussteil ein Achteck mit Flächen nach den vier Seiten; taillierte Füsse; je eine erhabene Platte auf den Seitenfacetten des Feuerraums; Feuertür als dunkles Blatt mit zyanblauem Licht hinter einem Roststab, die ersetzte Stahlverriegelung als hellerer Block; Zugrosette als kreuzförmige Platte; drei Rostblüten als Holo-Platten; der Ofenkittkranz als offener Ring mit seinem Riss; Rauchrohrbogen als drei hohle Gehrungsstücke, das mittlere hitzegebläut; Gurtband 13 mm und Ofenblech 8 mm dick; das ersetzte Deckbrett in Zyan.",
      "Roundness of the drums, wall thickness of the closed castings, rust runs, bright rubbed door edges, bolts and nails.",
      "Rundung der Trommeln, Wandstärke der geschlossenen Gussteile, Rostläufer, blank geriebene Türkanten, Schrauben und Nägel."],
     ["Feet as plain tapered pegs; skirt and cornice with one bevel; the door light 200 mm high without bar; rosette an octagon; one rust bloom; cement crust a closed ring; straps 60 mm wide and 20 mm thick, ratchets 130 mm; pallet as three combs, one cross layer and four deck boards, one of them cyan.",
      "Füsse als einfache konische Zapfen; Sockelring und Gesims mit einer Schräge; das Türlicht 200 mm hoch ohne Stab; Rosette ein Achteck; eine Rostblüte; Kittkranz ein geschlossener Ring; Gurte 60 mm breit und 20 mm dick, Ratschen 130 mm; Palette als drei Kämme, eine Querlage und vier Deckbretter, eines davon zyanblau.",
      "Grate bar, hinges, ash-door latch, claw hooks, single cross boards, two of the three rust blooms, the crack in the cement.",
      "Roststab, Scharniere, Verriegelung der Aschentür, Krallenhaken, einzelne Querbretter, zwei der drei Rostblüten, der Riss im Kitt."],
     ["One belt ring and a cornice of 80 mm; the whole fire door is the light, 280 mm high; lid one cyan octagon; collar a socket with a 24 mm wall; elbow three hollow lengths of 20 mm wall; straps 70 mm wide and 30 mm thick with 36 mm ends; hearth plate 20 mm; pallet as a deck on three runners with the fresh board as a 120 mm band.",
      "Ein Gurtring und ein Gesims von 80 mm; die ganze Feuertür ist das Licht, 280 mm hoch; Deckel ein zyanblaues Achteck; Stutzen ein Rohransatz mit 24 mm Wand; Bogen drei hohle Stücke mit 20 mm Wand; Gurte 70 mm breit und 30 mm dick mit 36 mm starken Enden; Ofenblech 20 mm; Palette als Deck auf drei Kufen, das frische Brett als Band von 120 mm.",
      "Side panels, rust blooms, scorch, latch, rosette, knob, cement, ratchets, strap halves over the top plate.",
      "Seitenplatten, Rostblüten, Brandfleck, Verriegelung, Rosette, Knauf, Kitt, Ratschen, Gurthälften über der Deckplatte."],
     ["Foot drum, one shaft, a cap block and a stub; the fire door a cyan block 300 mm high standing 75 mm deep in the side view; lid a cyan octagon of 200 mm; straps as bars 75 mm wide and 79 mm thick; hearth plate a slab of 75 mm that takes the feet in; pallet one block with chamfered lower edges; elbow an upright and an arm.",
      "Fusstrommel, ein Schaft, ein Kopfblock und ein Stutzen; die Feuertür ein zyanblauer Block von 300 mm Höhe, in der Seitenansicht 75 mm tief; Deckel ein zyanblaues Achteck von 200 mm; Gurte als Stäbe von 75 mm Breite und 79 mm Dicke; Ofenblech eine Platte von 75 mm, die die Füsse aufnimmt; Palette ein Block mit gefasten Unterkanten; Bogen ein Ständer und ein Arm.",
      "Feet, rings, ash door, hollow of collar and elbow, gaps of the pallet, the fresh board, ratchets.",
      "Füsse, Ringe, Aschentür, Hohlraum von Stutzen und Bogen, Fugen der Palette, das frische Brett, Ratschen."]])
fine_lines(s, {50: .1, 100: .09, 200: .07, 500: .04}, {50: 0.13, 100: 0.11, 200: 0.09, 500: 0.08})
paint_order(s)
