"""🪝 A trombone hangs bell down on its stand beside the coffin case: the open flare is the one big cyan light with the dent as magenta mark, and the slide pulls a second light out of its navy rails.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from math import hypot
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from bench_c import octa, r4
from fine_lines import fine_lines
from paint_order import paint_order

TONES = dict(D="hull-deep", H="hull", L="hull-lift", V="visor", O="holo", C="cyan", M="magenta")


def skin(sections, bore=()):
    """🧊 One closed body over octagonal sections, listed along the tube and turning left about its direction; `bore` are the sections of an inner skin that leaves it open at both ends."""
    vertices, triangles = [], []
    index = lambda layer, i, k: (layer * len(sections) + i) * 8 + k % 8
    for ring in [*sections, *bore]:
        vertices += [[round(c, 5) + 0.0 for c in p] for p in ring]
    for layer in range(2 if bore else 1):
        for i in range(len(sections) - 1):
            for k in range(8):
                a, b, c, d = index(layer, i, k), index(layer, i, k + 1), index(layer, i + 1, k + 1), index(layer, i + 1, k)
                triangles += [[a, c, b], [a, d, c]] if layer else [[a, b, c], [a, c, d]]
    last = len(sections) - 1
    for k in range(8):
        if bore:
            a, b, c, d = index(0, 0, k), index(0, 0, k + 1), index(1, 0, k + 1), index(1, 0, k)
            triangles += [[a, c, b], [a, d, c]]
            a, b, c, d = index(0, last, k), index(0, last, k + 1), index(1, last, k + 1), index(1, last, k)
            triangles += [[a, b, c], [a, c, d]]
        elif 0 < k < 7:
            triangles += [[index(0, 0, 0), index(0, 0, k + 1), index(0, 0, k)], [index(0, last, 0), index(0, last, k), index(0, last, k + 1)]]
    return {"kind": "polyhedron", "vertices": vertices, "triangles": triangles}


def tubes(plant, design):
    """🎷 `pipe` (u0 u1 v w r) is an octagonal tube beside the axis of its bone, `horn` (wall, then u r pairs) an open and `spindle` (u r pairs) a solid octagonal body about it, `liner` (wall, plane, then u r pairs) an open inner skin of a horn, drawn only as the disc of its mouth at `plane`, a third of a millimetre before the rim so that a turned bell shows rim, funnel and throat when a view looks into it, `bend` (r, then u w pairs) a mitred octagonal tube."""
    for line in design.strip().splitlines():
        label, *cells = line.split("|")
        kind, bone, name, finish = label.split()
        tone, _, material = finish.partition("@")
        for sheet, cell in zip(plant.sheets, cells, strict=True):
            if cell.strip() == "-":
                continue
            values = list(map(float, cell.split()))
            swatch, mat = TONES[tone], material or None
            if kind == "pipe":
                u0, u1, v, w, r = values
                sheet.bar(bone, name, swatch, octa(v, w, r), u0, u1, role="body", mat=mat)
                continue
            if kind == "bend":
                r, *pairs = values
                path = list(zip(pairs[::2], pairs[1::2]))
                ways = [((c - a) / hypot(c - a, d - b), (d - b) / hypot(c - a, d - b)) for (a, b), (c, d) in zip(path, path[1:])]
                mitres = []
                for (a, b), (c, d) in zip([ways[0], *ways], [*ways, ways[-1]]):
                    share = 1 + a * c + b * d
                    mitres.append((-(b + d) / share, (a + c) / share))
                sheet._solid(bone, name, swatch, mat, "body", skin([[[u + x * n, v, w + y * n] for v, n in octa(0, 0, r)] for (u, w), (x, y) in zip(path, mitres)]))
                edge = [[r4(u + side * r * x), r4(w + side * r * y)] for side, run in ((1, 1), (-1, -1)) for (u, w), (x, y) in list(zip(path, mitres))[::run]]
                order = sheet._order(bone, [[u, v, w] for u, w in edge for v in (-r, r)], 0)
                sheet._shape(bone, name, swatch, "body", order, {"kind": "poly", "points": edge, "closed": True, "solid": {"kind": "extruded", "sweep": "v", "z0": -r, "z1": r}})
                continue
            wall, *pairs = (0, *values) if kind == "spindle" else values
            plane = pairs.pop(0) if kind == "liner" else 0
            steps = list(zip(pairs[::2], pairs[1::2]))
            rings = lambda inset: [[[u, v, w] for v, w in octa(0, 0, r - inset)] for u, r in steps]
            sheet._solid(bone, name, swatch, mat, "body", skin(rings(0), rings(wall) if wall else ()))
            order = sheet._order(bone, [[u, a, b] for u, r in steps for a in (-r, r) for b in (-r, r)], 0)
            drawn = [(r4(plane - 0.0005), steps[-1][1]), (plane, steps[-1][1])] if kind == "liner" else steps
            half = [[drawn[0][0], 0]] + [[u, r] for u, r in drawn] + [[drawn[-1][0], 0]]
            sheet._shape(bone, name, swatch, "body", order, {"kind": "poly", "points": half, "closed": True, "solid": {"kind": "revolved", "axisBone": bone, "axis": "u", "axisX": 0.0, "axisZ": 0.0, "mirror": True}})


s = Plant("used-trombone", "case-ply-tolex", "brass-lacquer", "🪑️objects")
s.cut("""
turn stand hub H@steel-black|1 .15 .023 .195 .023|1 .15 .027 .20 .027|-|-
turn stand mast D@steel-black|1 .195 .0125 .485 .0125|1 .20 .0135 .48 .0135|1 .14 .020 .455 .020|-
turn stand clamp C@steel-black|1 .485 .019 .515 .019|1 .475 .024 .520 .024|1 .455 .031 .515 .031|-
facet stand clamp-screw O@steel-black|-.006 .006 .492 .019 .492 .036 .486 .042 .514 .042 .508 .036 .508 .019|-|-|-
turn stand-peg peg L@steel-black|1 .015 .0095 .142 .0095|1 .02 .0125 .142 .0125|-|-
slab case plinth D|0 .02 .045 -.128 .012 -.095 .012 .095 .045 .128 .60 .128 .864 .092 .888 .068 .888 -.068 .864 -.092 .60 -.128|-|-|-
slab case bed V@foam-plush|.02 .036 .0452 -.1275 .0125 -.0948 .0125 .0948 .0452 .1275 .5992 .1275 .8647 .0921 .8875 .0693 .8875 -.0693 .8647 -.0921 .5992 -.1275|0 .04 .061 -.115 .025 -.079 .025 .079 .061 .115 .5983 .115 .849 .0815 .875 .0555 .875 -.0555 .849 -.0815 .5983 -.115|0 .05 .0745 -.105 .035 -.0655 .035 .0655 .0745 .105 .5977 .105 .8355 .0733 .865 .0438 .865 -.0438 .8355 -.0733 .5977 -.105|-
slab case rest-bell O@foam-plush|.036 .085 .235 -.10 .275 -.10 .275 .10 .235 .10|-|-|-
slab case rest-slide O@foam-plush|.036 .075 .655 -.085 .695 -.080 .695 .080 .655 .085|-|-|-
slab case wall-near H|.02 .142 .04 -.14 .60 -.14 .5992 -.1275 .0452 -.1275|-|-|-
slab case wall-far H|.02 .142 .04 .14 .60 .14 .5992 .1275 .0452 .1275|-|-|-
slab case wall-bell D|.02 .142 .04 -.14 0 -.10 0 .10 .04 .14 .0452 .1275 .0125 .0948 .0125 -.0948 .0452 -.1275|-|-|-
slab case wall-nose D|.02 .142 .60 -.14 .87 -.104 .90 -.074 .90 .074 .87 .104 .60 .14 .5992 .1275 .8647 .0921 .8875 .0693 .8875 -.0693 .8647 -.0921 .5992 -.1275|0 .14 .60 -.14 .86 -.1053 .90 -.0653 .90 .0653 .86 .1053 .60 .14 .5983 .115 .849 .0815 .875 .0555 .875 -.0555 .849 -.0815 .5983 -.115|0 .15 .60 -.14 .85 -.1067 .90 -.0567 .90 .0567 .85 .1067 .60 .14 .5977 .105 .8355 .0733 .865 .0438 .865 -.0438 .8355 -.0733 .5977 -.105|-
slab case tray H|-|0 .14 .60 -.14 .05 -.14 0 -.09 0 .09 .05 .14 .60 .14 .5983 .115 .061 .115 .025 .079 .025 -.079 .061 -.115 .5983 -.115|0 .15 .60 -.14 .06 -.14 0 -.08 0 .08 .06 .14 .60 .14 .5977 .105 .0745 .105 .035 .0655 .035 -.0655 .0745 -.105 .5977 -.105|0 .15 .08 -.14 0 -.06 0 .06 .08 .14 .60 .14 .82 .1107 .90 .031 .90 -.031 .82 -.1107 .60 -.14
slab case band-bell O@aluminium-dull|.142 .158 .60 -.143 .039 -.143 -.002 -.101 -.002 .101 .039 .143 .60 .143 .60 .1275 .0452 .1275 .0125 .0948 .0125 -.0948 .0452 -.1275 .60 -.1275|.14 .16 .60 -.145 .049 -.145 -.002 -.092 -.002 .092 .049 .145 .60 .145 .60 .115 .061 .115 .025 .079 .025 -.079 .061 -.115 .60 -.115|-|-
slab case band-nose V@aluminium-dull|.142 .158 .60 -.143 .871 -.107 .902 -.075 .902 .075 .871 .107 .60 .143 .60 .1275 .8647 .0921 .8875 .0693 .8875 -.0693 .8647 -.0921 .60 -.1275|.14 .16 .60 -.145 .861 -.109 .902 -.067 .902 .067 .861 .109 .60 .145 .60 .115 .849 .0815 .875 .0555 .875 -.0555 .849 -.0815 .60 -.115|-|-
facet case band-light O@aluminium-dull|-|-|-.150 -.135 .06 .132 .60 .132 .60 .168 .06 .168|-
facet case latch-1 C@nickel-steel|-.151 -.139 .09 .134 .098 .126 .132 .126 .14 .134 .14 .166 .132 .174 .098 .174 .09 .166|-.155 -.138 .08 .13 .15 .13 .15 .16 .135 .175 .095 .175 .08 .16|-|-
facet case latch-2 C@nickel-steel|-.151 -.139 .515 .134 .523 .126 .557 .126 .565 .134 .565 .166 .557 .174 .523 .174 .515 .166|-.155 -.138 .51 .13 .58 .13 .58 .16 .565 .175 .525 .175 .51 .16|-|-
slab case handle D@handle-pvc|.088 .112 .32 -.139 .32 -.160 .333 -.173 .447 -.173 .46 -.160 .46 -.139 .446 -.139 .446 -.154 .441 -.159 .339 -.159 .334 -.154 .334 -.139|.082 .112 .31 -.138 .31 -.155 .328 -.173 .452 -.173 .47 -.155 .47 -.138|.06 .11 .30 -.135 .30 -.150 .325 -.175 .455 -.175 .48 -.150 .48 -.135|.03 .12 .30 -.13 .30 -.155 .32 -.175 .46 -.175 .48 -.155 .48 -.13
facet case wall-tear C@tolex-torn|-.142 -.139 .462 .052 .478 .040 .522 .044 .538 .066 .515 .088 .484 .078|-|-|-
facet case end-scuff O@tolex-torn|-.142 -.139 .05 .02 .235 .02 .205 .05 .065 .05|-.146 -.138 .06 0 .26 0 .22 .05 .06 .05|-|-
slab case-lid lid-near L|.008 .088 .015 -.28 .575 -.28 .5742 -.2675 .0202 -.2675|-|-|-
slab case-lid lid-far L|.008 .088 .015 0 .575 0 .5742 -.0125 .0202 -.0125|-|-|-
slab case-lid lid-bell H|.008 .088 .015 -.28 -.025 -.24 -.025 -.04 .015 0 .0202 -.0125 -.0125 -.0452 -.0125 -.2348 .0202 -.2675|-|-|-
slab case-lid lid-nose H|.008 .088 .575 -.28 .845 -.244 .875 -.214 .875 -.066 .845 -.036 .575 0 .5742 -.0125 .8397 -.0479 .8625 -.0707 .8625 -.2093 .8397 -.2321 .5742 -.2675|.01 .08 .575 -.28 .835 -.2453 .875 -.2053 .875 -.0747 .835 -.0347 .575 0 .5733 -.025 .824 -.0585 .85 -.0845 .85 -.1955 .824 -.2215 .5733 -.255|0 .06 .575 -.28 .825 -.2467 .875 -.1967 .875 -.0833 .825 -.0333 .575 0 .5727 -.035 .8105 -.0667 .84 -.0962 .84 -.1838 .8105 -.2133 .5727 -.245|-
slab case-lid lid-rim L|-|.01 .08 .575 -.28 .025 -.28 -.025 -.23 -.025 -.05 .025 0 .575 0 .5733 -.025 .036 -.025 0 -.061 0 -.219 .036 -.255 .5733 -.255|0 .06 .575 -.28 .035 -.28 -.025 -.22 -.025 -.06 .035 0 .575 0 .5727 -.035 .0495 -.035 .01 -.0745 .01 -.2055 .0495 -.245 .5727 -.245|-
slab case-lid lid-foam V@foam-plush|.066 .088 .0202 -.2675 -.0125 -.2348 -.0125 -.0452 .0202 -.0125 .5742 -.0125 .8397 -.0479 .8625 -.0707 .8625 -.2093 .8397 -.2321 .5742 -.2675|.055 .08 .036 -.255 0 -.219 0 -.061 .036 -.025 .5733 -.025 .824 -.0585 .85 -.0845 .85 -.1955 .824 -.2215 .5733 -.255|-|-
slab case-lid lid-top L|.088 .10 .021 -.270 -.015 -.234 -.015 -.046 .021 -.010 .575 -.010 .575 -.270|.08 .10 .031 -.265 -.010 -.224 -.010 -.056 .031 -.015 .575 -.015 .575 -.265|.06 .10 .044 -.26 -.005 -.211 -.005 -.069 .044 -.020 .575 -.020 .575 -.26|0 .10 .055 -.28 -.025 -.20 -.025 -.08 .055 0 .575 0 .795 -.0293 .875 -.109 .875 -.171 .795 -.2507 .575 -.28
slab case-lid lid-top-nose H|.088 .10 .575 -.270 .840 -.2345 .865 -.2095 .865 -.0705 .840 -.0455 .575 -.010|.08 .10 .575 -.265 .828 -.231 .860 -.199 .860 -.081 .828 -.049 .575 -.015|.06 .10 .575 -.26 .815 -.228 .855 -.188 .855 -.092 .815 -.052 .575 -.020|-
slab case-lid sticker C@tolex-torn|.10 .102 .30 -.18 .31 -.19 .42 -.19 .42 -.12 .41 -.11 .30 -.11|.10 .106 .28 -.18 .30 -.20 .43 -.20 .43 -.12 .41 -.10 .28 -.10|.095 .112 .25 -.21 .43 -.21 .43 -.10 .39 -.07 .25 -.07|-
slab case-lid lid-scuff O@tolex-torn|.10 .102 .60 -.245 .79 -.222 .83 -.15 .70 -.13 .615 -.17|.10 .106 .61 -.24 .78 -.215 .82 -.15 .70 -.12 .62 -.17|-|-
slab slide inner-brace H@nickel-silver|-.0055 .0055 .0435 .008 .0565 .008 .0565 .090 .0435 .090|-|-|-
slab slide slide-head H@nickel-silver|-|-.0145 .0145 -.006 -.0145 .076 -.0145 .076 .0145 .056 .0145 .056 .0835 .076 .0835 .076 .1125 -.006 .1125 -.006 .0835 .026 .0835 .026 .0145 -.006 .0145|-.022 .022 -.010 -.022 .078 -.022 .078 .022 .066 .022 .066 .076 .078 .076 .078 .120 -.010 .120 -.010 .076 .020 .076 .020 .022 -.010 .022|-
slab slide inner-fork C@chrome-nickel|-|-|-.010 .010 .03 -.010 .738 -.010 .738 .010 .06 .010 .06 .088 .738 .088 .738 .108 .03 .108|-.013 .013 -.012 -.022 .078 -.022 .078 -.012 .738 -.012 .738 .012 .078 .012 .078 .086 .738 .086 .738 .110 .078 .110 .078 .120 -.012 .120
turn mouthpiece shank C@silver-plate|1 0 .0065 .05 .0070|1 .02 .0125 .05 .0125|1 .02 .016 .08 .022|1 .02 .030 .08 .030
slab outer-slide grip-brace O@nickel-silver|-.0055 .0055 .0155 .007 .0285 .007 .0285 .091 .0155 .091|-.0105 .0105 .022 .0125 .046 .0125 .046 .0855 .022 .0855|-|-
facet water-key key H@nickel-silver|-.004 .004 -.020 -.0025 .020 -.0025 .020 .0075 .012 .0075 .008 .003 -.020 .003|-|-|-
slab bell-section brace-front H@nickel-silver|-.0055 .0055 -.0365 .007 -.0235 .007 -.0235 .110 -.0365 .110|-|-|-
slab bell-section brace-rear H@nickel-silver|-.0055 .0055 -.1715 .007 -.1585 .007 -.1585 .114 -.1715 .114|-|-|-
slab bell-section neck-comb O|-|-.0125 .0125 0 -.0125 -.255 -.0125 -.255 .0125 -.178 .0125 -.178 .110 -.154 .110 -.154 .0125 -.044 .0125 -.044 .110 -.020 .110 -.020 .0125 0 .0125|-|-
slab bell-section brace H@nickel-silver|-|-|-.013 .013 -.070 .014 -.040 .014 -.040 .108 -.070 .108|-
slab tuning-slide crook-brace L@nickel-silver|-.0045 .0045 -.0175 -.055 -.0065 -.055 -.0065 .055 -.0175 .055|-|-|-
slab bell-dent dent M@brass-worn|-.014 .010 -.027 -.016 -.014 -.030 .014 -.030 .027 -.016 .027 .016 .014 .030 -.014 .030 -.027 .016|-.018 .013 -.034 -.020 -.016 -.036 .016 -.036 .032 -.020 .032 .020 .016 .036 -.016 .036 -.034 .020|-.022 .018 -.045 -.024 -.020 -.044 .020 -.044 .036 -.024 .036 .024 .020 .044 -.020 .044 -.045 .024|-
turn bell bell-stem O|-|-|1 -.19 .0175 .145 .030|1 -.20 .022 .10 .034
turn bell bell-band M@brass-worn|-|-|-|1 .10 .036 .18 .053
""")
tubes(s, """
spindle stand post D@steel-black|-|-|-|.13 .0375 .60 .0375 .80 .018
spindle stand-peg bell-cone D@rubber-felt|.142 .039 .20 .017 .32 .0105|.142 .038 .20 .017 .32 .012|.015 .018 .16 .034 .30 .014|-
bend outer-slide slide-bow O|.0090 .655 0 .6917 0 .720 .0283 .720 .0697 .6917 .098 .655 .098|-|-|-
bend outer-slide slide-loop L@nickel-silver|-|.0125 0 0 .6938 0 .7225 .0287 .7225 .0693 .6938 .098 0 .098|.017 0 0 .6923 0 .721 .0287 .721 .0693 .6923 .098 0 .098|.021 0 0 .6923 0 .721 .0287 .721 .0693 .6923 .098 0 .098
bend tuning-slide crook O|.0095 0 -.0625 -.0254 -.0625 -.062 -.0259 -.062 .0259 -.0254 .0625 0 .0625|.0125 .004 -.0625 -.0244 -.0625 -.061 -.0259 -.061 .0259 -.0244 .0625 .055 .0625|-|-
bend bell-section neck-hook O|-|-|.018 0 0 -.2764 0 -.313 .0366 -.313 .0884 -.2764 .125 -.185 .125|.022 0 0 -.2724 0 -.309 .0366 -.309 .0884 -.2724 .125 -.185 .125
pipe leg-1 leg-tube-1 D@steel-black|0 .272 0 0 .008|0 .2985 .002 0 .0125|0 .294 .0055 0 .018|0 .285 .0105 0 .030
pipe leg-2 leg-tube-2 D@steel-black|0 .272 0 0 .008|0 .2985 .002 0 .0125|0 .294 .0055 0 .018|0 .285 .0105 0 .030
pipe leg-3 leg-tube-3 D@steel-black|0 .272 0 0 .008|0 .2985 .002 0 .0125|0 .294 .0055 0 .018|0 .285 .0105 0 .030
pipe leg-1 foot-cap-1 V@rubber-felt|.268 .299 0 0 .0105|-|-|-
pipe leg-2 foot-cap-2 V@rubber-felt|.268 .299 0 0 .0105|-|-|-
pipe leg-3 foot-cap-3 V@rubber-felt|.268 .299 0 0 .0105|-|-|-
pipe slide inner-rail-bell C@chrome-nickel|.074 .736 0 0 .0062|.074 .738 0 0 .0095|-|-
pipe slide inner-rail-mouth C@chrome-nickel|.074 .736 0 .098 .0062|.074 .738 0 .098 .0095|-|-
pipe slide barrel-bell H@nickel-silver|-.004 .078 0 0 .0120|-|-|-
pipe slide barrel-mouth H@nickel-silver|-.006 .078 0 .098 .0120|-|-|-
horn mouthpiece cup C@silver-plate|.0065 .05 .0085 .08 .0195|.009 .05 .0130 .08 .0215|-|-
pipe outer-slide outer-rail-bell L@nickel-silver|0 .660 0 0 .0090|-|-|-
pipe outer-slide outer-rail-mouth L@nickel-silver|0 .660 0 .098 .0090|-|-|-
pipe outer-slide knob C|.727 .744 0 .049 .0070|-|-|-
pipe bell-section neck O|-.185 0 0 0 .0080|-|-|-
pipe bell-section neck-ferrule L@nickel-silver|-.255 -.182 0 0 .0100|-|-|-
pipe bell-section neck-wear C@brass-worn|-.150 -.060 0 0 .0094|-.142 -.056 0 0 .0150|-|-
pipe bell-section stem-ferrule L@nickel-silver|-.255 -.180 0 .125 .0130|-|-|-
horn bell stem O|.0045 -.185 .0112 .025 .0182 .145 .0290 .185 .0385|.007 -.20 .0135 .06 .0205 .175 .0370|-|-
horn bell flare C|.006 .185 .0385 .225 .0560 .255 .0790 .2775 .1036|.010 .175 .0370 .235 .0640 .2775 .1036|.016 .145 .0300 .225 .0600 .2775 .1036|.026 .18 .0550 .277 .1036
liner bell funnel D@brass-lacquer|.004 .2778 .19 .0377 .225 .0530 .255 .0730|.005 .2778 .18 .0360 .235 .0590 .25 .0730|.008 .2778 .15 .0240 .225 .0520 .245 .0680|.010 .2773 .19 .0380 .25 .0660
liner bell throat C|.011 .2783 .186 .0340 .20 .0370|.012 .2783 .177 .0290 .195 .0340|-|-
pipe bell stem-wear C@brass-worn|-.075 -.015 0 0 .0182|-.075 -.012 0 0 .0215|-|-
""")
s.finish(
    ["A tenor trombone hangs bell down on its stand beside the closed coffin case: the open octagonal flare as the one big cyan light, the dent on it as the magenta mark, the long U of the slide in navy with cyan inner rails that appear when it is pulled.",
     "Eine Tenorposaune hängt mit dem Schallstück nach unten am Ständer neben dem geschlossenen Sargkoffer: die offene achteckige Stürze als das eine grosse zyanblaue Licht, die Delle darauf als Magentazeichen, das lange U des Zugs marineblau mit zyanblauen Innenrohren, die beim Ziehen erscheinen.",
     "The slide loop of 0.10 by 0.82 m almost down to the floor, at a right angle to it the hook of the tuning bow at 1.18 m, the bell of 0.20 m sitting like a hat on the thin mast, three splayed legs, behind them the low case of 0.90 m with its wide bell end and tapered nose.",
     "Die Zugschlaufe von 0,10 auf 0,82 m fast bis zum Boden, im rechten Winkel dazu der Haken des Stimmbogens auf 1,18 m, das Schallstück von 0,20 m wie ein Hut auf dem dünnen Mast, drei gespreizte Beine, dahinter der niedrige Koffer von 0,90 m mit breitem Schallstückende und spitz zulaufender Nase."],
    [["Tubes as octagonal rails, both bows as mitred octagonal tubes; bell as open octagonal shells with a dark funnel and a cyan throat ring inside the cyan rim, stand as octagonal posts with a cyan clamp; case as coffin plates in stepped navy round a visor bed, light band and cyan latches; the 9 mm dent marked by a magenta octagon; bare brass on neck and stem, torn tolex and sticker ghost in cyan, scuffs in holo.",
      "Rohre als Achteckschienen, beide Bögen als Achteckrohre auf Gehrung; Schallstück als offene Achteckschalen mit dunklem Trichter und zyanblauem Kehlring im zyanblauen Rand, Ständer als Achteckpfosten mit zyanblauer Klemme; Koffer als Sargplatten in gestuftem Marineblau um ein Visierbett, helles Band und zyanblaue Schlösser; die 9-mm-Delle mit einem Magenta-Achteck markiert; blankes Messing an Hals und Schaft, gerissenes Tolex und Kleberspur zyan, Schrammen in Holo.",
      "Case hinges, handle posts and feet (one plinth), slide ferrules, mouthpiece receiver and lock nut (part of the barrels), key saddle, bell bead.",
      "Kofferscharniere, Griffhalter und Füsse (ein Sockel), Zugzwingen, Mundstückaufnahme und Überwurfmutter (Teil der Hülsen), Klappenbock, Schallstückwulst."],
     ["Tubes 25 mm wide, outer slide one loop; slide head one H plate, gooseneck with both braces one comb, tuning bow one hook; legs with their feet one tube; tray and lid each as rim and nose; latches 70 mm, dent 72 mm; the view into the bell in three rings, the throat 68 mm.",
      "Rohre 25 mm breit, Aussenzug eine Schlaufe; Zugkopf eine H-Platte, Halsrohr mit beiden Stegen ein Kamm, Stimmbogen ein Haken; Beine mit ihren Füssen ein Rohr; Wanne und Deckel je aus Rand und Nase; Schlösser 70 mm, Delle 72 mm; der Blick ins Schallstück in drei Ringen, die Kehle 68 mm.",
      "Plinth, case rests, torn tolex, water key, slide knob, clamp screw, ferrules, tuning-slide brace.",
      "Sockel, Kofferstützen, Tolexriss, Wasserklappe, Zugknopf, Klemmschraube, Zwingen, Steg des Stimmzugs."],
     ["Slide one loop of 34 mm over one inner fork, slide head an H plate, neck and tuning bow one hook with one brace; bell a stem and an open cyan shell with a 16 mm wall round a dark funnel of 136 mm, dent 88 mm; stand one post with a clamp light, peg and cone one spindle; case walls 35 mm, closure band only on the near side, sticker 180 mm.",
      "Zug eine Schlaufe von 34 mm über einer Innengabel, Zugkopf eine H-Platte, Hals und Stimmbogen ein Haken mit einem Steg; Schallstück aus Schaft und offener Zyanschale mit 16 mm Wand um einen dunklen Trichter von 136 mm, Delle 88 mm; Ständer ein Pfosten mit Klemmenlicht, Zapfen und Kegel eine Spindel; Kofferwände 35 mm, Schliessband nur auf der nahen Seite, Kleber 180 mm.",
      "Latches, scuffs, lid foam, bare brass bands, grip brace, hub, second bell brace, mouthpiece cup, throat ring.",
      "Schlösser, Schrammen, Deckelschaum, blanke Messingbänder, Griffsteg, Nabe, zweiter Schallstücksteg, Mundstückkessel, Kehlring."],
     ["Slide an open loop of 42 mm over one cyan fork whose head closes it on top, neck and bow one hook of 44 mm; bell in stem, magenta band of 80 mm for the dent and open cyan flare of 97 mm with a 26 mm wall round a dark funnel of 132 mm; post 75 mm with the cone as its tapered tip, legs 60 mm; case as tray and lid block with a handle lug of 180 mm.",
      "Zug eine offene Schlaufe von 42 mm über einer zyanblauen Gabel, deren Kopf sie oben schliesst, Hals und Bogen ein Haken von 44 mm; Schallstück aus Schaft, Magentaband von 80 mm für die Delle und offenem Zyantrichter von 97 mm mit 26 mm Wand um einen dunklen Trichter von 132 mm; Pfosten 75 mm mit dem Kegel als verjüngter Spitze, Beine 60 mm; Koffer als Wannen- und Deckelblock mit einer Griffnase von 180 mm.",
      "Clamp, all braces, closure band and sticker, hollow of the case, throat ring.",
      "Klemme, alle Stege, Schliessband und Kleber, Höhlung des Koffers, Kehlring."]])
fine_lines(s, {50: 0.08, 100: 0.07, 200: 0.05, 500: 0.04}, {50: 0.08, 100: 0.07, 200: 0.05, 500: 0.04})
paint_order(s)
