"""🪈 A flute in three pale tubes and a piccolo in two lie in their open navy cases under rows of cyan cups; beside them the music stand carries its tilted visor desk with a light along the ledge.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from math import cos, radians, sin
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from bench_c import octa, r4
from fine_lines import fine_lines
from paint_order import paint_order

TONES = dict(D="hull-deep", H="hull", L="hull-lift", V="visor", O="holo", C="cyan", M="magenta")
FEET = (("front", 90), ("left", -30), ("right", 210))


def hull(points):
    """🪢 The convex outline of projected corners."""
    points = sorted(set(points))
    turn = lambda o, a, b: (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
    chains = []
    for row in (points, points[::-1]):
        chain = []
        for p in row:
            while len(chain) > 1 and turn(chain[-2], chain[-1], p) <= 0:
                chain.pop()
            chain.append(p)
        chains += chain[:-1]
    return chains


def fittings(plant, design):
    """🎼 `pipe` (wall, then u r pairs) is an open octagonal tube, `cups` (v0 v1 r, then u w pairs) are octagonal key cups, `blade` (half thickness, then u reach pairs) is one plate of the tripod, turned about the mast to its three feet."""
    for line in design.strip().splitlines():
        label, *cells = line.split("|")
        kind, bone, name, finish = label.split()
        tone, _, material = finish.partition("@")
        swatch, mat = TONES[tone], material or None
        for sheet, cell in zip(plant.sheets, cells, strict=True):
            if cell.strip() == "-":
                continue
            first, *rest = map(float, cell.split())
            if kind == "cups":
                top, r, *at = rest
                for i, (u, w) in enumerate(zip(at[::2], at[1::2]), 1):
                    sheet.slab(bone, f"{name}-{i}", swatch, octa(u, w, r), first, top, role="body", mat=mat)
                continue
            steps = list(zip(rest[::2], rest[1::2]))
            if kind == "pipe":
                for i, ((u0, r0), (u1, r1)) in enumerate(zip(steps, steps[1:])):
                    big = max(r0, r1)
                    ring = lambda r: [[r4(p), r4(q)] for p, q in octa(0, 0, r)]
                    sheet._solid(bone, f"{name}-{i}" if i else name, swatch, mat, "body", {"kind": "extrude", "plane": "yz", "profile": ring(big), "holes": [ring(big - first)[::-1]], "from": u0, "to": u1, "taperTo": [r4(r0 / big), r4(r1 / big)]})
                order = sheet._order(bone, [[u, p, q] for u, r in steps for p in (-r, r) for q in (-r, r)], 0)
                half = [[steps[0][0], 0], *map(list, steps), [steps[-1][0], 0]]
                sheet._shape(bone, name, swatch, "body", order, {"kind": "poly", "points": half, "closed": True, "solid": {"kind": "revolved", "axisBone": bone, "axis": "u", "axisX": 0.0, "axisZ": 0.0, "mirror": True}})
                continue
            for foot, degrees in FEET:
                a, sid = radians(degrees), f"{name}-{foot}"
                sheet._solid(bone, sid, swatch, mat, "body", {"kind": "extrude", "plane": "zx", "profile": [[w, u] for u, w in steps], "from": -first, "to": first, "transform": {"rotation": [r4(sin(a / 2)), 0, 0, r4(cos(a / 2))]}})
                corners = [(u, v * cos(a) - w * sin(a), v * sin(a) + w * cos(a)) for u, w in steps for v in (-first, first)]
                order = sheet._order(bone, [list(c) for c in corners], 0)
                lateral = sheet.fig.frames[bone]["o"][2]
                spans = [(min(c[i] for c in corners), max(c[i] for c in corners)) for i in range(3)]
                for view, i, j, sweep, base, span in (("e", 0, 1, "w", lateral, spans[2]), ("f", 0, 2, "v", 0, spans[1]), ("p", 1, 2, "u", 0, spans[0])):
                    sheet._shape(bone, sid, swatch, "body", order, {"kind": "poly", "points": [[r4(p), r4(q)] for p, q in hull([(c[i], c[j]) for c in corners])], "closed": True, "solid": {"kind": "extruded", "sweep": sweep, "z0": r4(base + span[0]), "z1": r4(base + span[1])}}, view)


s = Plant("used-flute-and-piccolo", "leatherette", "silver-plate-tarnished", "🪑️objects")
s.cut("""
turn stand mast-lower H@steel-painted|1 .1 .008 .104 .0105 .72 .0105|1 .1 .013 .72 .013|1 .06 .014 1.15 .014|1 .02 .014 1.12 .014
turn stand mast-upper L@steel-painted|1 .72 .0075 1.15 .0075|1 .72 .0105 1.15 .0105|-|-
turn stand hub D@steel-painted|1 .282 .015 .29 .0195 .31 .0195 .318 .015|1 .275 .021 .325 .021|1 .26 .025 .33 .025|-
turn stand collar D@steel-painted|1 .13 .0145 .15 .0145|-|-|-
turn stand clamp L@steel-painted|1 .7 .0125 .705 .0155 .725 .0155 .731 .0115|1 .695 .018 .735 .018|-|-
facet stand wing-screw C@steel-nickel|-.004 .004 .71 -.0145 .703 -.036 .727 -.036 .72 -.0145|-|-|-
turn stand chip-low C@steel-bare|1 .335 .0115 .375 .0115|-|-|-
turn stand chip-high C@steel-bare|1 .52 .0115 .585 .0115|1 .5 .0145 .6 .0145|1 .48 .017 .6 .017|-
facet stand-desk tilt-block D@steel-painted|-.016 .016 -.02 -.016 .012 -.016 .022 -.006 .022 .003 -.02 .003|-.02 .02 -.03 -.022 .015 -.022 .03 -.008 .03 -.003 -.03 -.003|-|-
slab stand-desk sheet H@steel-painted|.002 .008 -.12 -.24 -.12 .24 .19 .24 .22 .21 .22 -.21 .19 -.24|-.004 .008 -.12 -.24 -.12 .24 .185 .24 .22 .205 .22 -.205 .185 -.24|-.018 .008 -.12 -.24 -.12 .24 .175 .24 .22 .195 .22 -.195 .175 -.24|-.067 .008 -.045 -.24 -.045 .24 .16 .24 .22 .18 .22 -.18 .16 -.24
slab stand-desk screen V@steel-painted|.008 .0115 -.085 -.215 -.085 .215 .178 .215 .2 .193 .2 -.193 .178 -.215|.008 .014 -.075 -.205 -.075 .205 .165 .205 .19 .18 .19 -.18 .165 -.205|.008 .018 -.06 -.19 -.06 .19 .14 .19 .175 .155 .175 -.155 .14 -.19|-
facet stand-desk ledge L@steel-painted|-.24 .24 -.12 .008 -.12 .053 -.1 .053 -.1 .046 -.11 .046 -.11 .008|-.24 .24 -.12 .008 -.12 .053 -.095 .053 -.095 .04 -.106 .04 -.106 .008|-|-
facet stand-desk ledge-light C@steel-painted|-.21 .21 -.116 .053 -.104 .053 -.104 .056 -.116 .056|-.2 .2 -.118 .053 -.097 .053 -.097 .057 -.118 .057|-.24 .24 -.12 -.018 -.12 .053 -.09 .053 -.09 -.018|-.24 .24 -.12 -.067 -.12 .008 -.045 .008 -.045 -.067
slab stand-desk bead-low L@steel-painted|-.003 .002 .034 -.22 .034 .22 .044 .22 .044 -.22|-|-|-
slab stand-desk bead-high L@steel-painted|-.003 .002 .139 -.22 .139 .125 .149 .125 .149 -.22|-|-|-
slab stand-desk worn-back O@steel-painted|-.0025 .002 .14 .15 .13 .185 .155 .222 .203 .212 .213 .165 .18 .14|-.011 -.004 .13 .14 .12 .18 .15 .222 .195 .215 .205 .165 .175 .13|-.028 -.018 .1 .13 .1 .2 .14 .225 .185 .205 .185 .13|-
sail flute-case tray D|-.259 -.161 -.55 .008 -.542 0 -.158 0 -.15 .008 -.15 .03 -.156 .03 -.156 .006 -.544 .006 -.544 .03 -.55 .03|-.256 -.164 -.55 .012 -.538 0 -.162 0 -.15 .012 -.15 .03 -.159 .03 -.159 .006 -.541 .006 -.541 .03 -.55 .03|-.253 -.167 -.55 .014 -.536 0 -.164 0 -.15 .014 -.15 .03 -.164 .03 -.164 .004 -.536 .004 -.536 .03 -.55 .03|-
cross flute-case tray-block D|-|-|-|0 .4 0 -.055 .02 -.055 .02 .04 0 .04
cross flute-case lid-block H|-|-|-|0 .4 0 .04 .075 .04 .075 .055 0 .055
sail flute-case front-wall H|-.265 -.259 -.55 .008 -.542 0 -.158 0 -.15 .008 -.15 .03 -.55 .03|-.265 -.256 -.55 .012 -.538 0 -.162 0 -.15 .012 -.15 .03 -.55 .03|-.265 -.253 -.55 .014 -.536 0 -.164 0 -.15 .014 -.15 .03 -.55 .03|-
sail flute-case back-wall H|-.161 -.155 -.55 .008 -.542 0 -.158 0 -.15 .008 -.15 .03 -.55 .03|-.164 -.155 -.55 .012 -.538 0 -.162 0 -.15 .012 -.15 .03 -.55 .03|-.167 -.155 -.55 .014 -.536 0 -.164 0 -.15 .014 -.15 .03 -.55 .03|-
slab flute-case bed H@plush-lining|.006 .009 .012 -.049 .388 -.049 .388 .049 .012 .049|.006 .0085 .018 -.046 .382 -.046 .382 .046 .018 .046|-|-
slab flute-case bed-rib V@plush-lining|.009 .019 .006 -.007 .394 -.007 .394 .004 .006 .004|-|-|-
sail flute-case latch-near C@steel-nickel|-.2695 -.265 -.4675 .018 -.4625 .013 -.4425 .013 -.4375 .018 -.4375 .0295 -.4675 .0295|-.2715 -.265 -.4725 .008 -.4325 .008 -.4325 .0295 -.4725 .0295|-|-
sail flute-case latch-far C@steel-nickel|-.2695 -.265 -.2625 .018 -.2575 .013 -.2375 .013 -.2325 .018 -.2325 .0295 -.2625 .0295|-.2715 -.265 -.2675 .008 -.2275 .008 -.2275 .0295 -.2675 .0295|-|-
slab flute-case handle D|.01 .02 .153 -.055 .158 -.073 .167 -.081 .233 -.081 .242 -.073 .247 -.055 .237 -.055 .233 -.068 .228 -.072 .172 -.072 .167 -.068 .163 -.055|.008 .024 .148 -.055 .155 -.074 .165 -.081 .235 -.081 .245 -.074 .252 -.055 .236 -.055 .23 -.068 .17 -.068 .164 -.055|.004 .028 .145 -.055 .16 -.081 .24 -.081 .255 -.055|-
sail flute-case scuff-near O|-.2665 -.265 -.55 .008 -.542 0 -.514 0 -.522 .007 -.538 .009 -.543 .017 -.55 .019|-.268 -.265 -.55 .012 -.538 0 -.5 0 -.52 .012 -.55 .022|-|-
sail flute-case scuff-far O|-.2665 -.265 -.15 .008 -.158 0 -.184 0 -.178 .006 -.163 .01 -.157 .016 -.15 .017|-|-|-
slab flute-lid lid-shell L|.014 .02 0 0 0 -.102 .008 -.11 .392 -.11 .4 -.102 .4 0|.012 .02 0 0 0 -.098 .012 -.11 .388 -.11 .4 -.098 .4 0|.01 .02 0 0 0 -.09 .02 -.11 .38 -.11 .4 -.09 .4 0|-
slab flute-lid lid-rim H|0 .014 0 0 0 -.102 .008 -.11 .392 -.11 .4 -.102 .4 0 .394 0 .394 -.099 .389 -.104 .011 -.104 .006 -.099 .006 0|0 .012 0 0 0 -.098 .012 -.11 .388 -.11 .4 -.098 .4 0 .39 0 .39 -.094 .384 -.1 .016 -.1 .01 -.094 .01 0|0 .01 0 0 0 -.09 .02 -.11 .38 -.11 .4 -.09 .4 0 .385 0 .385 -.084 .374 -.095 .026 -.095 .015 -.084 .015 0|-
slab flute-lid lid-heel H|0 .0115 .006 -.006 .394 -.006 .394 0 .006 0|0 .009 .01 -.009 .39 -.009 .39 0 .01 0|0 .006 .015 -.012 .385 -.012 .385 0 .015 0|-
slab flute-lid lid-lining V@plush-lining|.0115 .014 .006 -.004 .006 -.099 .011 -.104 .389 -.104 .394 -.099 .394 -.004|.009 .012 .01 -.006 .01 -.094 .016 -.1 .384 -.1 .39 -.094 .39 -.006|.006 .01 .015 -.01 .015 -.084 .026 -.095 .374 -.095 .385 -.084 .385 -.01|-
slab flute-lid label C@paper-label|.009 .0115 .15 -.03 .15 -.085 .238 -.085 .25 -.073 .25 -.03|.006 .009 .145 -.026 .145 -.086 .24 -.086 .255 -.071 .255 -.026|0 .006 .14 -.022 .14 -.085 .26 -.085 .26 -.022|-
sail picc-case picc-tray D|-.4425 -.3775 -.5 .006 -.494 0 -.306 0 -.3 .006 -.3 .024 -.305 .024 -.305 .005 -.495 .005 -.495 .024 -.5 .024|-.4395 -.3805 -.5 .01 -.49 0 -.31 0 -.3 .01 -.3 .024 -.308 .024 -.308 .005 -.492 .005 -.492 .024 -.5 .024|-.4375 -.3825 -.5 .012 -.488 0 -.312 0 -.3 .012 -.3 .024 -.311 .024 -.311 .004 -.489 .004 -.489 .024 -.5 .024|-
cross picc-case picc-block D|-|-|-|0 .2 0 -.0375 .015 -.0375 .015 .0265 0 .0265
cross picc-case picc-lid-block L|-|-|-|0 .2 0 .0265 .075 .0265 .075 .0375 0 .0375
sail picc-case picc-front-wall H|-.4475 -.4425 -.5 .006 -.494 0 -.306 0 -.3 .006 -.3 .024 -.5 .024|-.4475 -.4395 -.5 .01 -.49 0 -.31 0 -.3 .01 -.3 .024 -.5 .024|-.4475 -.4375 -.5 .012 -.488 0 -.312 0 -.3 .012 -.3 .024 -.5 .024|-
sail picc-case picc-back-wall H|-.3775 -.3725 -.5 .006 -.494 0 -.306 0 -.3 .006 -.3 .024 -.5 .024|-.3805 -.3725 -.5 .01 -.49 0 -.31 0 -.3 .01 -.3 .024 -.5 .024|-.3825 -.3725 -.5 .012 -.488 0 -.312 0 -.3 .012 -.3 .024 -.5 .024|-
slab picc-case picc-bed H@plush-lining|.005 .0078 .01 -.0325 .19 -.0325 .19 .0325 .01 .0325|-|-|-
sail picc-case picc-latch C@steel-nickel|-.4515 -.4475 -.4145 .013 -.4095 .008 -.3895 .008 -.3845 .013 -.3845 .0235 -.4145 .0235|-.4515 -.4475 -.42 .004 -.38 .004 -.38 .0235 -.42 .0235|-|-
sail picc-case picc-scuff O|-.449 -.4475 -.5 .006 -.494 0 -.474 0 -.48 .006 -.492 .009 -.495 .016 -.5 .017|-|-|-
slab picc-lid picc-lid-shell L|.011 .016 0 0 0 -.068 .007 -.075 .193 -.075 .2 -.068 .2 0|.009 .016 0 0 0 -.065 .01 -.075 .19 -.075 .2 -.065 .2 0|.007 .016 0 0 0 -.06 .015 -.075 .185 -.075 .2 -.06 .2 0|-
slab picc-lid picc-lid-rim H|0 .011 0 0 0 -.068 .007 -.075 .193 -.075 .2 -.068 .2 0 .195 0 .195 -.066 .191 -.07 .009 -.07 .005 -.066 .005 0|0 .009 0 0 0 -.065 .01 -.075 .19 -.075 .2 -.065 .2 0 .191 0 .191 -.061 .186 -.066 .014 -.066 .009 -.061 .009 0|0 .007 0 0 0 -.06 .015 -.075 .185 -.075 .2 -.06 .2 0 .188 0 .188 -.054 .179 -.063 .021 -.063 .012 -.054 .012 0|-
slab picc-lid picc-lid-heel H|0 .0085 .005 -.005 .195 -.005 .195 0 .005 0|0 .006 .009 -.008 .191 -.008 .191 0 .009 0|0 .003 .012 -.01 .188 -.01 .188 0 .012 0|-
slab picc-lid picc-lid-lining V@plush-lining|.0085 .011 .005 -.004 .005 -.066 .009 -.07 .191 -.07 .195 -.066 .195 -.004|.006 .009 .009 -.005 .009 -.061 .014 -.066 .186 -.066 .191 -.061 .191 -.005|.003 .007 .012 -.008 .012 -.054 .021 -.063 .179 -.063 .188 -.054 .188 -.008|-
turn body body-rod C|-|-|1 -.012 .018 .338 .018|1 -.012 .017 .338 .017
slab body key-rail L|.0075 .012 .108 -.0155 .286 -.0155 .286 -.0085 .108 -.0085|-|-|-
slab body trill-keys C|.0105 .0155 .128 -.004 .132 -.008 .152 -.008 .156 -.004 .156 .002 .152 .006 .132 .006 .128 .002|-|-|-
slab body barrel-plate L|-|-|.012 .024 .3 -.0195 .338 -.0195 .338 .0195 .3 .0195|-
slab body gsharp-lever L|.002 .007 .15 .0095 .152 .017 .182 .017 .186 .0095|-|-|-
slab body key-band C|-|.0115 .0175 .034 -.012 .128 -.012 .134 -.006 .156 -.006 .162 -.012 .258 -.012 .264 -.006 .284 -.006 .284 .006 .264 .006 .258 .012 .162 .012 .156 .006 .134 .006 .128 .012 .034 .012|-|-
slab rh-keys rh-rail L|.0 .004 -.0035 -.078 -.0035 .002 .004 .002 .004 -.078|-|-|-
turn head crown C|1 .182 .0105 .188 .0115 .195 .009|1 .17 .0135 .195 .0135|-|-
slab head lip-plate M@plating-worn|.0085 .013 .121 -.007 .128 -.0135 .162 -.0135 .169 -.007 .169 .007 .162 .0135 .128 .0135 .121 .007|.0105 .0165 .116 -.008 .124 -.016 .163 -.016 .171 -.008 .171 .008 .163 .016 .124 .016 .116 .008|.012 .025 .1 -.0195 .165 -.0195 .165 .0195 .1 .0195|-
slab head embouchure D@plating-worn|.013 .0142 .138 -.0055 .152 -.0055 .152 .0055 .138 .0055|-|-|-
turn head head-rod O|-|-|1 -.025 .018 .195 .018|1 -.025 .017 .195 .017
turn foot foot-rod O|-|-|1 0 .018 .137 .018|1 0 .017 .137 .017
slab foot foot-rail L|.0075 .012 .014 -.0155 .116 -.0155 .116 -.0085 .014 -.0085|-|-|-
slab foot foot-touch L|.004 .012 .104 .008 .104 .016 .108 .02 .122 .02 .122 .008|-|-|-
slab foot foot-band C|-|.0115 .0175 .018 -.012 .076 -.012 .08 -.006 .112 -.006 .112 .015 .08 .015 .076 .012 .018 .012|.014 .025 .02 -.0165 .115 -.0165 .115 .0165 .02 .0165|-
turn picc-body picc-tube O|1 0 .0068 .16 .0078|1 0 .0095 .185 .0095|1 0 .013 .185 .013|1 0 .013 .185 .013
turn picc-head picc-head-tube O|1 0 .0078 .127 .0078|1 -.015 .0095 .115 .0095|1 -.015 .013 .135 .013|1 -.015 .013 .135 .013
turn picc-head picc-tenon O|1 -.015 .0062 0 .0062|-|-|-
turn picc-head picc-crown C|1 .122 .0088 .135 .0085|1 .115 .0105 .135 .0105|-|-
turn picc-head picc-tarnish V|1 .015 .0084 .05 .0084|-|-|-
slab picc-head picc-lip-plate M@plating-worn|.0062 .0102 .088 -.0045 .0925 -.0092 .1075 -.0092 .112 -.0045 .112 .0045 .1075 .0092 .0925 .0092 .088 .0045|.0085 .0135 .08 -.0115 .112 -.0115 .112 .0115 .08 .0115|-|-
slab picc-head picc-embouchure D@plating-worn|.0102 .0112 .0955 -.004 .1045 -.004 .1045 .004 .0955 .004|-|-|-
slab picc-body picc-rail L|.0045 .008 .028 -.011 .148 -.011 .148 -.0058 .028 -.0058|-|-|-
slab picc-body picc-touch L|.004 .0085 .012 .004 .012 .0115 .028 .0115 .028 .004|-|-|-
slab picc-body picc-band C|-|.009 .014 .03 -.0085 .085 -.0085 .085 .0085 .03 .0085|.01 .019 .03 -.0125 .15 -.0125 .15 .0125 .03 .0125|-
slab picc-body picc-band-high C|-|.009 .014 .096 -.0085 .148 -.0085 .148 .0085 .096 .0085|-|-
""")
fittings(s, """
blade stand leg L@steel-painted|.0065 .315 .012 .012 .256 .003 .2485 .292 .012|.0095 .322 .014 .02 .259 0 .259 0 .243 .287 .014|.0125 .33 .016 .026 .259 0 .259 0 .235 .283 .016|.013 .335 .008 .03 .259 0 .259 0 .232 .28 .008
blade stand shoe D@rubber|.0105 0 .237 0 .259 .013 .259 .019 .253 .019 .237|-|-|-
blade stand strut H@steel-painted|.004 .1455 .013 .1435 .144 .134 .144 .136 .013|-|-|-
pipe body body-tube O|.0028 0 .0115 .306 .0115|.0035 -.012 .0125 .306 .0125|-|-
pipe body body-tenon O|.002 -.012 .0092 0 .0092|-|-|-
pipe body barrel L|.003 .306 .0128 .338 .0128|.004 .306 .0145 .338 .0145|-|-
pipe body body-tarnish V|.001 .285 .0123 .304 .0123|-|-|-
pipe body body-tarnish-low V|.001 .004 .0123 .03 .0123|-|-|-
cups body cup C|.011 .017 .0098 .118 0 .173 .001 .197 0 .222 0 .246 0 .27 0|-|-|-
cups rh-keys rh-cup C|.003 .009 .0098 .0125 -.014 .0125 -.039 .0125 -.064|-|-|-
pipe head head-tube O|.0028 0 .0115 .186 .0102|.0035 -.025 .0125 .17 .0125|-|-
pipe head head-tenon O|.002 -.025 .0092 0 .0092|-|-|-
pipe head head-tarnish V|.001 .03 .0122 .09 .0118|.001 .03 .0135 .09 .0135|-|-
pipe foot foot-tube O|.0028 0 .0115 .121 .0115|.0035 0 .0125 .137 .0125|-|-
pipe foot foot-socket L|.003 .121 .0128 .137 .0128|-|-|-
pipe foot foot-tarnish V|.001 .004 .0123 .02 .0123|-|-|-
cups foot foot-cup C|.011 .017 .0105 .032 0 .062 0 .097 .004|-|-|-
pipe picc-body picc-socket L|.0025 .16 .0094 .185 .0094|-|-|-
cups picc-body picc-cup C|.0072 .0115 .0072 .04 0 .058 0 .076 0 .1 0 .118 0 .136 0|-|-|-
""")
s.finish(
    ["A used flute rests in three pale tubes and its piccolo in two on the dark plush of two open navy cases: cyan cups run in one row along every joint, the lip plates are the magenta mark, tarnish turns bands of the plating to visor blue; beside them a thin tripod carries the tilted visor desk with a light along its ledge.",
     "Eine gebrauchte Querflöte ruht in drei blassen Rohren und ihr Piccolo in zwei auf dem dunklen Plüsch zweier offener marineblauer Koffer: Zyanblaue Klappen laufen in einer Reihe über jedes Teil, die Mundlochplatten sind die Magentamarke, Anlaufstellen färben Bänder der Versilberung visierblau; daneben trägt ein dünnes Dreibein das geneigte Visierpult mit einem Licht entlang der Ablage.",
     "The stand is a slim line of 1.37 m with a desk of 480 by 340 mm tilted 20 degrees on feet 0.25 m out; the cases are only 400 by 110 and 200 by 75 mm with lids standing 10 degrees past upright; the joints measure 0.22, 0.35 and 0.14 m and make one flute of 0.67 m.",
     "Der Ständer ist eine schlanke Linie von 1,37 m mit einem um 20 Grad geneigten Pult von 480 mal 340 mm auf Füssen, die 0,25 m ausgreifen; die Koffer messen nur 400 mal 110 und 200 mal 75 mm, ihre Deckel stehen 10 Grad über die Senkrechte hinaus offen; die Teile sind 0,22, 0,35 und 0,14 m lang und ergeben eine Flöte von 0,67 m."],
    [["Tubes as open octagons 23 mm thick with paler barrel and socket, each cup an octagon touching one key rail, the right-hand cups with their rail on their own axis, tarnish as thin visor bands, lip plates as long octagons with a dark hole; cases as a chamfered U with separate walls, a visor rib between the two rows of the flute, lids with rim, lining and the yellowed label as a cyan plate with a torn corner, scuffed corners in holo; stand as octagonal tubes with three blades, dark shoes, struts and cyan rings where the paint is gone, desk as a chamfered sheet with a visor field, folded ledge, light strip, two beads and the worn patch on the back.",
      "Rohre als offene Achtecke von 23 mm mit hellerer Hülse und Muffe, jede Klappe ein Achteck an einer Klappenschiene, die Klappen der rechten Hand mit ihrer Schiene auf eigener Achse, Anlaufstellen als dünne Visierbänder, Mundlochplatten als lange Achtecke mit dunklem Loch; Koffer als gefastes U mit eigenen Wänden, eine Visierrippe zwischen den zwei Reihen der Flöte, Deckel mit Rand, Futter und dem vergilbten Etikett als zyanblaue Platte mit abgerissener Ecke, abgestossene Ecken in Holo; Ständer als achteckige Rohre mit drei Schwertern, dunklen Schuhen, Streben und zyanblauen Ringen, wo der Lack fehlt, Pult als gefastes Blech mit Visierfeld, gekanteter Ablage, Lichtstreifen, zwei Sicken und der abgegriffenen Stelle auf der Rückseite.",
      "Posts, single key arms, chimneys, thumb key, case hinges, the second scuff of the piccolo case, the third paint chip; the bore of the piccolo is closed except in its socket.",
      "Böckchen, einzelne Klappenarme, Kamine, Daumenklappe, Kofferscharniere, die zweite Schramme des Piccolokoffers, die dritte Lackstelle; die Bohrung des Piccolos ist ausser in der Muffe geschlossen."],
     ["Tubes 25 mm and 19 mm thick, still open on the flute; the keywork is one cyan band per joint that narrows between the hands, on the piccolo two plates; case walls 9 mm, one scuff, latches 40 mm wide; mast in two thicknesses with one ring, blades that end in their own foot, desk sheet 12 mm with visor field, ledge, light and worn patch.",
      "Rohre 25 mm und 19 mm dick, bei der Flöte weiterhin offen; die Mechanik ist je Teil ein zyanblaues Band, das sich zwischen den Händen verengt, beim Piccolo zwei Platten; Kofferwände 9 mm, eine Schramme, Verschlüsse 40 mm breit; Mast in zwei Stärken mit einem Ring, Schwerter, die im eigenen Fuss enden, Pultblech 12 mm mit Visierfeld, Ablage, Licht und abgegriffener Stelle.",
      "Single cups, rails, levers, embouchure holes, struts, wing screw, beads, bed rib, shoes, the tarnish of middle joint, foot and piccolo.",
      "Einzelne Klappen, Schienen, Hebel, Mundlöcher, Streben, Flügelschraube, Sicken, Rippe im Bett, Schuhe, die Anlaufstellen von Mittelstück, Fuss und Piccolo."],
     ["Open trays with walls of 12 and 10 mm and hollow lids with their lining, the label as a cyan field; the middle joint is one cyan rod with a paler barrel, head and foot are holo rods of 36 mm with the magenta plate and a key plate, the piccolo two rods of 26 mm under one key plate; one mast of 28 mm with a ring, desk 26 mm thick with visor field, the ledge itself the light, the worn patch a chamfered field.",
      "Offene Wannen mit Wänden von 12 und 10 mm und hohle Deckel mit Futter, das Etikett als zyanblaues Feld; das Mittelstück ist ein zyanblauer Stab mit hellerer Hülse, Kopf und Fuss sind Holo-Stäbe von 36 mm mit der Magentaplatte und einer Klappenplatte, das Piccolo zwei Stäbe von 26 mm unter einer Klappenplatte; ein Mast von 28 mm mit Ring, Pult 26 mm stark mit Visierfeld, die Ablage selbst das Licht, die abgegriffene Stelle ein gefastes Feld.",
      "Bores, latches, scuffs, plush beds, crowns, the lip plate of the piccolo, clamp and tilt block.",
      "Bohrungen, Verschlüsse, Schrammen, Plüschbetten, Kronen, die Mundlochplatte des Piccolos, Klemme und Neigeblock."],
     ["The desk is a block of 75 mm whose lowest 75 mm are the light; mast and three blades 26 to 28 mm; each case is an angle, a low tray 20 or 15 mm high in front of an upright 75 mm high that stands for the lid, and the rods of 34 and 26 mm lie half out of it, the middle joint in cyan.",
      "Das Pult ist ein Block von 75 mm, dessen unterste 75 mm das Licht sind; Mast und drei Schwerter 26 bis 28 mm; jeder Koffer ist ein Winkel, eine flache Wanne von 20 oder 15 mm Höhe vor einem 75 mm hohen Rücken, der für den Deckel steht, und die Stäbe von 34 und 26 mm liegen halb darüber, das Mittelstück in Zyan.",
      "Moving lids, keys, lip plates, label, handle, hub, ring, visor field and worn patch.",
      "Bewegliche Deckel, Klappen, Mundlochplatten, Etikett, Griff, Nabe, Ring, Visierfeld und abgegriffene Stelle."]])
fine_lines(s, {50: 0.045, 100: 0.036, 200: 0.03, 500: 0.026}, {50: 0.045, 100: 0.036, 200: 0.03, 500: 0.026})
paint_order(s)
