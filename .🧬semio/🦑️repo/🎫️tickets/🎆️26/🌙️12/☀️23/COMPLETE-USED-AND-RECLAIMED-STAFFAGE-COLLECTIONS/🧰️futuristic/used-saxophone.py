"""🎷 An alto saxophone leans in its tripod stand before the contoured case: the open octagonal flare is the one big cyan light, six cyan pearls run down the holo cone, the magenta strap hangs down its back.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import re
import sys
from math import hypot
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from bench_c import octa, r4
from fine_lines import fine_lines
from paint_order import paint_order
import engine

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


def strut(sheet, bone, name, swatch, mat, u0, v0, w0, u1, v1, w1, r0, r1):
    """🦵 A round tapered bar between two points of its bone, drawn as the same loft."""
    loft = {"kind": "loft", "sections": [{"at": [u0, v0, w0], "rx": r0, "ry": r0}, {"at": [u1, v1, w1], "rx": r1, "ry": r1}], "capStart": True, "capEnd": True}
    sheet._solid(bone, name, swatch, mat, "body", loft)
    order = sheet._order(bone, [[u + a, v + b, w + c] for u, v, w, r in ((u0, v0, w0, r0), (u1, v1, w1, r1)) for a in (-r, r) for b in (-r, r) for c in (-r, r)], 0)
    sheet._shape(bone, name, swatch, "body", order, loft)


def bend(sheet, bone, name, swatch, mat, values):
    """🪝 A mitred octagonal tube in the plane of its bone through (u, v, radius) points."""
    path = list(zip(values[::3], values[1::3], values[2::3]))
    ways = [((c - a) / hypot(c - a, d - b), (d - b) / hypot(c - a, d - b)) for (a, b, _), (c, d, _) in zip(path, path[1:])]
    mitres = []
    for (a, b), (c, d) in zip([ways[0], *ways], [*ways, ways[-1]]):
        share = 1 + a * c + b * d
        mitres.append((-(b + d) / share, (a + c) / share))
    sheet._solid(bone, name, swatch, mat, "body", skin([[[u + x * a, v + y * a, b] for a, b in octa(0, 0, r)] for (u, v, r), (x, y) in zip(path, mitres)]))
    edge = [[r4(u + side * r * x), r4(v + side * r * y)] for side, run in ((1, 1), (-1, -1)) for (u, v, r), (x, y) in list(zip(path, mitres))[::run]]
    wide = max(r for _, _, r in path)
    order = sheet._order(bone, [[u, v, w] for u, v in edge for w in (-wide, wide)], 0)
    depth = sheet.fig.frames[bone]["o"][2]
    sheet._shape(bone, name, swatch, "body", order, {"kind": "poly", "points": edge, "closed": True, "solid": {"kind": "extruded", "sweep": "w", "z0": r4(depth - wide), "z1": r4(depth + wide)}})


def tubes(plant, design):
    """🎺 `pipe` (u0 u1 v w r) is an octagonal tube beside the axis of its bone, `disc` (v0 v1 u w r) an octagonal puck across its normal, `coin` (w0 w1 u v r) one across its lateral axis, `shell` (wall, then u r pairs) an open octagonal horn, `liner` (wall, plane, then u r pairs) the dark inside of the bell with its floor, drawn as the disc of its mouth at `plane`, `bend` (u v r triples) a mitred tube, `strut` (u0 v0 w0 u1 v1 w1 r0 r1) an oblique round bar."""
    for line in design.strip().splitlines():
        label, *cells = line.split("|")
        kind, bone, name, finish = label.split()
        tone, _, material = finish.partition("@")
        swatch, mat = TONES[tone], material or None
        for sheet, cell in zip(plant.sheets, cells, strict=True):
            if cell.strip() == "-":
                continue
            values = list(map(float, cell.split()))
            if kind == "pipe":
                u0, u1, v, w, r = values
                sheet.bar(bone, name, swatch, octa(v, w, r), u0, u1, role="body", mat=mat)
            elif kind == "disc":
                v0, v1, u, w, r = values
                sheet.slab(bone, name, swatch, octa(u, w, r), v0, v1, role="body", mat=mat)
            elif kind == "coin":
                w0, w1, u, v, r = values
                sheet.plate(bone, name, swatch, octa(u, v, r), w0, w1, role="body", mat=mat)
            elif kind == "strut":
                strut(sheet, bone, name, swatch, mat, *values)
            elif kind == "bend":
                bend(sheet, bone, name, swatch, mat, values)
            else:
                wall, *pairs = values
                plane = pairs.pop(0) if kind == "liner" else 0
                steps = list(zip(pairs[::2], pairs[1::2]))
                rings = lambda inset: [[[u, v, w] for v, w in octa(0, 0, r - inset)] for u, r in steps]
                sheet._solid(bone, name, swatch, mat, "body", skin(rings(0), rings(wall)))
                order = sheet._order(bone, [[u, a, b] for u, r in steps for a in (-r, r) for b in (-r, r)], 0)
                if kind == "liner":
                    u0, r0 = steps[0]
                    sheet._solid(bone, f"{name}-floor", swatch, mat, "body", {"kind": "extrude", "plane": "yz", "profile": [[r4(a), r4(b)] for a, b in octa(0, 0, r0)], "from": r4(u0 - 0.006), "to": u0})
                drawn = [(r4(plane - 0.0005), steps[-1][1]), (plane, steps[-1][1])] if kind == "liner" else steps
                half = [[drawn[0][0], 0], *map(list, drawn), [drawn[-1][0], 0]]
                sheet._shape(bone, name, swatch, "body", order, {"kind": "poly", "points": half, "closed": True, "solid": {"kind": "revolved", "axisBone": bone, "axis": "u", "axisX": 0.0, "axisZ": 0.0, "mirror": True}})


def open_mouth(plant):
    """🕳 Paints the mouth of the bell directly after its flare in every view: nothing of the rim lies behind the opening, so `paint_order` cannot rank the two."""
    file = engine.rendition(plant.fig.folder, "futuristic")[1]
    lines = file.read_text(encoding="utf-8").split("\n")
    ranked = lambda name: [i for i, line in enumerate(lines) if f'"id": "{name}"' in line and '"z": ' in line]
    for rim, mouth in zip(ranked("bell-flare"), ranked("bell-mouth"), strict=True):
        z = float(re.search(r'"z": ([\d.]+)', lines[rim])[1]) + 0.02
        lines[mouth] = re.sub(r'"z": [\d.]+', f'"z": {z:.2f}', lines[mouth])
    file.write_text("\n".join(lines), encoding="utf-8")


s = Plant("used-saxophone", "case-ply-tolex", "brass-lacquer", "🪑️objects")
s.cut("""
slab case bottom D|-.072 -.060 0 .054 .026 .028 .650 .028 .686 .064 .686 .262 .627 .321 .030 .321 0 .291|-.072 -.047 0 .058 .030 .028 .646 .028 .686 .068 .686 .251 .616 .321 .035 .321 0 .286|-.072 -.040 0 .068 .040 .028 .636 .028 .686 .078 .686 .231 .596 .321 .040 .321 0 .281|-
slab case tray D|-|-|-|-.072 .023 0 .088 .060 .028 .616 .028 .686 .098 .686 .201 .566 .321 .060 .321 0 .261
slab case wall-neck H|-.060 .023 .30 .028 .026 .028 0 .054 0 .291 .030 .321 .30 .321 .30 .3085 .0352 .3085 .0125 .2858 .0125 .0592 .0312 .0405 .30 .0405|-.047 .023 .30 .028 .030 .028 0 .058 0 .286 .035 .321 .30 .321 .30 .296 .0454 .296 .025 .2756 .025 .0684 .0404 .053 .30 .053|-.040 .023 .30 .028 .040 .028 0 .068 0 .281 .040 .321 .30 .321 .30 .281 .0566 .281 .04 .2644 .04 .0846 .0566 .068 .30 .068|-
slab case wall-bow D|-.060 .023 .30 .028 .650 .028 .686 .064 .686 .262 .627 .321 .30 .321 .30 .3085 .6218 .3085 .6735 .2568 .6735 .0692 .6448 .0405 .30 .0405|-.047 .023 .30 .028 .646 .028 .686 .068 .686 .251 .616 .321 .30 .321 .30 .296 .6056 .296 .661 .2406 .661 .0784 .6356 .053 .30 .053|-.040 .023 .30 .028 .636 .028 .686 .078 .686 .231 .596 .321 .30 .321 .30 .281 .5794 .281 .646 .2144 .646 .0946 .6194 .068 .30 .068|-
slab case bed V@foam-plush|-.060 -.048 .0125 .0592 .0312 .0405 .6448 .0405 .6735 .0692 .6735 .2568 .6218 .3085 .0352 .3085 .0125 .2858|-.047 -.035 .025 .0684 .0404 .053 .6356 .053 .661 .0784 .661 .2406 .6056 .296 .0454 .296 .025 .2756|-|-
slab case bed-block O@foam-plush|-.048 -.025 .5385 .0535 .650 .0535 .6715 .075 .6715 .2295 .5385 .2295|-|-|-
facet case latch-1 C@nickel-steel|.022 .0285 .135 .008 .142 .001 .164 .001 .171 .008 .171 .032 .164 .039 .142 .039 .135 .032|.018 .029 .123 .010 .133 0 .173 0 .183 .010 .183 .030 .173 .040 .133 .040 .123 .030|-|-
facet case latch-2 C@nickel-steel|.022 .0285 .515 .008 .522 .001 .544 .001 .551 .008 .551 .032 .544 .039 .522 .039 .515 .032|.018 .029 .503 .010 .513 0 .553 0 .563 .010 .563 .030 .553 .040 .513 .040 .503 .030|-|-
slab case handle L@handle-pvc|-.009 .009 .275 .028 .275 .003 .287 -.009 .399 -.009 .411 .003 .411 .028 .399 .028 .399 .009 .393 .003 .293 .003 .287 .009 .287 .028|-.0125 .0125 .268 .028 .268 .005 .285 -.012 .401 -.012 .418 .005 .418 .028|-.02 .02 .258 .028 .258 .008 .278 -.012 .408 -.012 .428 .008 .428 .028|-
facet case scuff O@tolex-worn|.025 .0285 .456 -.072 .596 -.072 .584 -.048 .468 -.048|.022 .029 .44 -.072 .61 -.072 .59 -.040 .46 -.040|.016 .030 .40 -.072 .636 -.072 .636 -.025 .40 -.025|-
slab lid lid-neck D|0 .051 .30 -.293 .026 -.293 0 -.267 0 -.030 .030 0 .30 0 .30 -.0125 .0352 -.0125 .0125 -.0352 .0125 -.2618 .0312 -.2805 .30 -.2805|0 .043 .30 -.293 .030 -.293 0 -.263 0 -.035 .035 0 .30 0 .30 -.025 .0454 -.025 .025 -.0454 .025 -.2526 .0404 -.268 .30 -.268|0 .038 .30 -.293 .040 -.293 0 -.253 0 -.040 .040 0 .30 0 .30 -.04 .0566 -.04 .04 -.0566 .04 -.2364 .0566 -.253 .30 -.253|-
slab lid lid-bow H|0 .051 .30 -.293 .650 -.293 .686 -.257 .686 -.059 .627 0 .30 0 .30 -.0125 .6218 -.0125 .6735 -.0642 .6735 -.2518 .6448 -.2805 .30 -.2805|0 .043 .30 -.293 .646 -.293 .686 -.253 .686 -.070 .616 0 .30 0 .30 -.025 .6056 -.025 .661 -.0804 .661 -.2426 .6356 -.268 .30 -.268|0 .038 .30 -.293 .636 -.293 .686 -.243 .686 -.090 .596 0 .30 0 .30 -.04 .5794 -.04 .646 -.1066 .646 -.2264 .6194 -.253 .30 -.253|-
slab lid lid-top L|.051 .063 0 -.267 .026 -.293 .650 -.293 .686 -.257 .686 -.059 .627 0 .030 0 0 -.030|.043 .063 0 -.263 .030 -.293 .646 -.293 .686 -.253 .686 -.070 .616 0 .035 0 0 -.035|.038 .063 0 -.253 .040 -.293 .636 -.293 .686 -.243 .686 -.090 .596 0 .040 0 0 -.040|0 .063 0 -.233 .060 -.293 .616 -.293 .686 -.223 .686 -.120 .566 0 .060 0 0 -.060
slab lid lid-pad V@foam-plush|.041 .051 .0125 -.2618 .0312 -.2805 .6448 -.2805 .6735 -.2518 .6735 -.0642 .6218 -.0125 .0352 -.0125 .0125 -.0352|-|-|-
slab lid sticker C@tolex-worn|.063 .065 .273 -.1915 .373 -.1915 .383 -.1815 .383 -.1165 .283 -.1165 .273 -.1265|.063 .067 .26 -.20 .38 -.20 .40 -.18 .40 -.11 .28 -.11 .26 -.13|.063 .071 .24 -.22 .40 -.22 .42 -.20 .42 -.09 .26 -.09 .24 -.11|-
slab stand cradle-pad V@foam-rubber|.108 .130 -.224 -.024 -.168 -.024 -.168 .024 -.224 .024|.118 .130 -.226 -.024 -.166 -.024 -.166 .024 -.226 .024|-|-
slab stand cradle H@steel-black|-|-|.08 .13 -.226 -.025 .012 -.025 .012 .025 -.226 .025|.07 .13 -.23 -.03 .02 -.03 .02 .03 -.23 .03
slab stand yoke H@steel-black|-|.3955 .4205 .0125 -.0748 .0125 .0748 -.112 .0748 -.112 .0498 -.0125 .0498 -.0125 -.0498 -.112 -.0498 -.112 -.0748|.378 .418 .02 -.098 .02 .098 -.12 .098 -.12 .048 -.03 .048 -.03 -.048 -.12 -.048 -.12 -.098|.372 .422 .03 -.11 .03 .11 -.12 .11 -.12 .05 -.03 .05 -.03 -.05 -.12 -.05 -.12 -.11
slab stand yoke-pad V@foam-rubber|.397 .419 -.0215 -.03 -.007 -.03 -.007 .03 -.0215 .03|-|-|-
turn sax body O|1 0 .030 .26 .021 .50 .0125|1 0 .030 .50 .014|1 0 .032 .51 .019|1 0 .034 .52 .024
turn sax socket C|1 .492 .0165 .522 .0165|1 .485 .020 .522 .020|-|-
facet sax brace L@brass-lacquer|-.005 .005 .194 -.020 .2065 -.020 .2065 -.090 .194 -.090|-.008 .008 .19 -.02 .215 -.02 .215 -.092 .19 -.092|-|-
turn sax wear-thumb V@brass-worn|1 .17 .0265 .245 .0240|1 .165 .029 .25 .026|-|-
facet sax thumb-hook L@nickel-plate|-.005 .005 .195 .020 .215 .020 .215 .037 .209 .043 .195 .043|-|-|-
facet sax strap-ring C@nickel-plate|-.003 .003 .257 .019 .273 .019 .273 .0295 .267 .0355 .257 .0355|-|-|-
slab sax thumb-rest D@ebonite|.012 .020 .396 -.009 .414 -.009 .420 -.006 .456 -.006 .456 .006 .420 .006 .414 .009 .396 .009|-|-|-
facet sax palm-keys L@nickel-plate|.016 .030 .402 -.006 .470 -.006 .478 .002 .478 .016 .410 .016 .402 .008|.014 .034 .40 -.008 .48 -.008 .48 .017 .40 .017|-|-
facet sax side-keys L@nickel-plate|-.036 -.019 .243 0 .310 0 .318 .008 .318 .018 .251 .018 .243 .010|-.040 -.018 .24 -.004 .32 -.004 .32 .021 .24 .021|-|-
slab sax table-keys H@nickel-plate|-.028 -.016 .285 .012 .322 .012 .330 .020 .330 .046 .293 .046 .285 .038|-|-|-
slab sax pinky-keys H@nickel-plate|-.040 -.028 .065 -.050 .097 -.050 .105 -.042 .105 -.016 .073 -.016 .065 -.024|-|-|-
slab key-b arm-b H@nickel-plate|-.011 .004 -.00625 -.004 .00625 -.004 .00625 .012 -.00625 .012|-|-|-
slab key-a arm-a H@nickel-plate|-.011 .004 -.00625 -.004 .00625 -.004 .00625 .012 -.00625 .012|-|-|-
slab key-g arm-g H@nickel-plate|-.012 .004 -.00625 -.004 .00625 -.004 .00625 .012 -.00625 .012|-|-|-
slab key-f arm-f H@nickel-plate|-.013 .004 -.00625 -.004 .00625 -.004 .00625 .013 -.00625 .013|-|-|-
slab key-e arm-e H@nickel-plate|-.014 .004 -.00625 -.004 .00625 -.004 .00625 .013 -.00625 .013|-|-|-
slab key-d arm-d H@nickel-plate|-.014 .004 -.00625 -.004 .00625 -.004 .00625 .014 -.00625 .014|-|-|-
slab key-a keys-upper C@nickel-plate|-|-|-.0252 -.0052 -.06 .0096 -.05 -.0004 .068 -.0004 .078 .0096 .078 .0256 .068 .0356 -.05 .0356 -.06 .0256|-
slab key-e keys-lower C@nickel-plate|-|-|-.0275 -.0075 -.12 .0152 -.11 .0052 .055 .0052 .065 .0152 .065 .0312 .055 .0412 -.11 .0412 -.12 .0312|-
facet bell guard-upper H@nickel-plate|-.060 -.034 .088 .0175 .208 .0175 .214 .0235 .214 .030 .094 .030 .088 .024|-|-|-
facet bell guard-lower H@nickel-plate|-.060 -.034 .088 -.024 .094 -.030 .214 -.030 .214 -.0235 .208 -.0175 .088 -.0175|-|-|-
facet bell bell-keys L@nickel-plate|-|-.060 -.036 .09 -.018 .102 -.030 .200 -.030 .212 -.018 .212 .018 .200 .030 .102 .030 .09 .018|-.064 -.038 .085 -.02 .097 -.032 .203 -.032 .215 -.02 .215 .02 .203 .032 .097 .032 .085 .02|-
facet octave-key octave-lever L@nickel-plate|-.005 .005 -.0236 -.0153 .0194 .0205 .0274 .0109 -.0156 -.0249|-|-|-
turn mouthpiece cork L@cork|1 -.013 .0095 0 .0095|-|-|-
turn mouthpiece mouthpiece D@ebonite|1 0 .013 .050 .0125 .094 .0045|1 -.012 .0135 .055 .014 .094 .0065|1 -.012 .0165 .05 .0165 .094 .010|-
turn mouthpiece ligature C@nickel-plate|1 .036 .0150 .060 .0148|1 .03 .017 .06 .017|-|-
turn strap strap-hook L@nickel-plate|1 -.003 .00625 .055 .00625|1 -.003 .009 .055 .009|-|-
beam strap cord-left M@nylon-strap|.05 .405 .008 .059 .00625 .00625 .004|.05 .405 .010 .056 .0125 .0125 .006|-|-
beam strap cord-right M@nylon-strap|.05 .405 -.008 -.059 .00625 .00625 .004|.05 .405 -.010 -.056 .0125 .0125 .006|-|-
slab strap strap-cords M@nylon-strap|-|-|-.008 .008 0 -.02 0 .02 .40 .068 .40 .018 .07 0 .40 -.018 .40 -.068|-
beam strap strap-band M@nylon-strap|-|-|-|0 .46 0 0 .0275 .0275 .012
slab strap pad D@neoprene-pad|-.017 .017 .40 -.062 .44 -.062 .462 -.040 .462 .040 .44 .062 .40 .062 .40 .0495 .435 .0495 .4495 .035 .4495 -.035 .435 -.0495 .40 -.0495|-.017 .017 .40 -.0685 .437 -.0685 .462 -.0435 .462 .0435 .437 .0685 .40 .0685 .40 .0435 .427 .0435 .437 .0335 .437 -.0335 .427 -.0435 .40 -.0435|-.02 .02 .40 -.068 .432 -.068 .462 -.038 .462 .038 .432 .068 .40 .068|-
""")
tubes(s, """
disc stand hub H@steel-black|.084 .122 0 0 .017|-|-|-
disc stand column D@steel-black|.122 .401 0 0 .0095|.084 .3955 0 0 .0125|.07 .378 0 0 .025|.06 .372 0 0 .03
strut stand leg-front D@steel-black|0 .10 0 .150 .0125 0 .0095 .0075|0 .10 0 .150 .0125 0 .0135 .0125|0 .095 0 .145 .025 0 .025 .025|0 .09 0 .14 .03 0 .03 .03
strut stand leg-left D@steel-black|0 .10 0 -.27 .0125 .15 .0095 .0075|0 .10 0 -.27 .0125 .15 .0135 .0125|0 .095 0 -.262 .025 .142 .025 .025|0 .09 0 -.26 .03 .138 .03 .03
strut stand leg-right D@steel-black|0 .10 0 -.27 .0125 -.15 .0095 .0075|0 .10 0 -.27 .0125 -.15 .0135 .0125|0 .095 0 -.262 .025 -.142 .025 .025|0 .09 0 -.26 .03 -.138 .03 .03
disc stand foot-front V@foam-rubber|0 .025 .150 0 .0135|-|-|-
disc stand foot-left V@foam-rubber|0 .025 -.27 .15 .0135|-|-|-
disc stand foot-right V@foam-rubber|0 .025 -.27 -.15 .0135|-|-|-
pipe stand cradle-arm H@steel-black|-.222 0 .103 0 .007|-.224 0 .1075 0 .0125|-|-
coin stand yoke-bar H@steel-black|-.0693 .0693 0 .408 .007|-|-|-
pipe stand prong-left V@foam-rubber|-.111 0 .408 .0623 .008|-|-|-
pipe stand prong-right V@foam-rubber|-.111 0 .408 -.0623 .008|-|-|-
bend sax bow O|.012 0 .030 -.034 -.010 .031 -.054 -.052 .032 -.034 -.094 .033 .012 -.1057 .034|.015 0 .030 -.052 -.018 .032 -.052 -.088 .033 .015 -.1061 .034|.02 0 .032 -.05 -.02 .034 -.05 -.086 .035 .02 -.1068 .036|-
bend sax hook O|-|-|-|.02 0 .034 -.05 -.02 .035 -.05 -.088 .036 .03 -.1082 .037 .1683 -.1276 .044
bend sax wear-bow V@brass-worn|-.047 -.030 .0335 -.0545 -.052 .0345 -.047 -.074 .0355|-|-|-
disc sax key-c L@nickel-plate|-.021 -.012 .468 0 .0095|-|-|-
disc sax key-g-sharp L@nickel-plate|-.0265 -.017 .305 0 .0125|-|-|-
disc sax key-e-flat L@nickel-plate|-.034 -.025 .085 0 .016|-|-|-
coin sax key-low-c L@nickel-plate|-.046 -.031 -.040 -.0855 .0215|-.050 -.030 -.040 -.0855 .0225|-|-
disc key-b cup-b L@nickel-plate|-.0143 -.0078 0 .0166 .0105|-.019 -.004 0 .0166 .015|-|-
disc key-b pearl-b C@pearl|-.0185 -.0143 0 .0166 .007|-.029 -.019 0 .0166 .009|-|-
disc key-a cup-a L@nickel-plate|-.0147 -.0082 0 .0176 .012|-.019 -.004 0 .0176 .015|-|-
disc key-a pearl-a C@pearl|-.0189 -.0147 0 .0176 .007|-.029 -.019 0 .0176 .009|-|-
disc key-g cup-g L@nickel-plate|-.0153 -.0088 0 .0188 .0135|-.020 -.005 0 .0188 .0165|-|-
disc key-g pearl-g C@pearl|-.0195 -.0153 0 .0188 .007|-.030 -.020 0 .0188 .009|-|-
disc key-f cup-f L@nickel-plate|-.0168 -.0103 0 .022 .016|-.022 -.006 0 .022 .018|-|-
disc key-f pearl-f C@pearl|-.021 -.0168 0 .022 .007|-.032 -.022 0 .022 .009|-|-
disc key-e cup-e L@nickel-plate|-.0173 -.0108 0 .0232 .017|-.022 -.006 0 .0232 .019|-|-
disc key-e pearl-e C@pearl|-.0215 -.0173 0 .0232 .007|-.032 -.022 0 .0232 .009|-|-
disc key-d cup-d L@nickel-plate|-.018 -.0115 0 .0246 .018|-.023 -.007 0 .0246 .020|-|-
disc key-d pearl-d C@pearl|-.0222 -.018 0 .0246 .007|-.033 -.023 0 .0246 .009|-|-
shell bell bell-stem O|.004 0 .034 .12 .0388 .20 .0435|.006 0 .034 .20 .0435|.010 0 .035 .19 .044|-
shell bell bell-flare C|.004 .20 .0435 .27 .0505 .305 .0575 .325 .0635|.006 .20 .0435 .28 .052 .325 .0635|.012 .19 .044 .28 .053 .325 .065|-
liner bell bell-mouth D@brass-lacquer|.002 .326 .206 .040 .27 .0465 .305 .0535 .324 .0590|.003 .326 .21 .038 .28 .046 .324 .0570|.004 .326 .20 .033 .28 .041 .324 .052|-
shell bell wear-bell V@brass-worn|.003 .255 .051 .27 .0525 .300 .0585|.007 .25 .0528 .28 .056 .305 .0624|.009 .24 .054 .28 .058 .31 .066|-
bend sax wear-band V@brass-worn|-|-|-|.1683 -.1276 .048 .2426 -.1381 .052
bend sax bell-cone C|-|-|-|.2426 -.1381 .050 .3218 -.1492 .066
coin bell key-low-b L@nickel-plate|-.049 -.037 .120 0 .022|-|-|-
coin bell key-low-b-flat L@nickel-plate|-.0525 -.040 .182 0 .023|-|-|-
bend neck neck-tube O|0 0 .0125 .034 0 .0115 .070 .030 .0105 .0831 .0965 .0085|0 0 .0125 .036 0 .0125 .072 .032 .0125 .0831 .0965 .0125|0 0 .0165 .038 0 .0165 .074 .034 .0165 .0831 .0965 .0165|0 0 .022 .038 0 .022 .075 .034 .022 .084 .10 .022 .099 .185 .019
""")
s.finish(
    ["An alto saxophone leans in its folding tripod before the closed contoured case: the J of slim holo cone, mitred bow and open octagonal bell whose flare is the one big cyan light, six nickel cups with cyan pearls down the front, the black mouthpiece on the neck that swings back, the magenta strap down its back.",
     "Ein Altsaxophon lehnt im klappbaren Dreibein vor dem geschlossenen Formkoffer: das J aus schlankem Holo-Konus, Knie auf Gehrung und offenem achteckigem Schallbecher, dessen Stürze das eine grosse zyanblaue Licht ist, sechs Nickeldeckel mit zyanblauen Perlen an der Vorderseite, das schwarze Mundstück am zurückschwingenden S-Bogen, der magentafarbene Gurt am Rücken.",
     "Body tube of 0.52 m leaning 12 degrees, 60 mm at the bow and 25 mm at the socket; bell of 0.325 m beside it, 127 mm across the rim; mouthpiece tip at 0.87 m; tripod with feet 0.42 by 0.30 m apart and the yoke at 0.41 m; case 0.69 by 0.29 by 0.16 m with one large and three small cut corners.",
     "Korpusrohr von 0,52 m, 12 Grad geneigt, 60 mm am Knie und 25 mm an der Aufnahme; Schallbecher von 0,325 m daneben, 127 mm am Rand; Mundstückspitze auf 0,87 m; Dreibein mit Füssen im Abstand von 0,42 auf 0,30 m und der Gabel auf 0,41 m; Koffer 0,69 auf 0,29 auf 0,16 m mit einer grossen und drei kleinen gekappten Ecken."],
    [["Tubes as octagonal cones, bow and neck as mitred octagonal tubes, bell as two open octagonal shells with a dark liner and floor; cups as octagonal pucks on hinge blocks with a cyan pearl each, bell guard as two navy rails over the low cups; bare brass as visor bands on thumb, bow and under the rim; case as two hollow halves of stepped navy with cut corners, cyan latches and sticker ghost, holo scuff; stand as octagonal posts with visor pads.",
      "Rohre als Achteckkonen, Knie und S-Bogen als Achteckrohre auf Gehrung, Becher als zwei offene Achteckschalen mit dunkler Auskleidung und Boden; Deckel als Achteckscheiben auf Achsblöcken mit je einer zyanblauen Perle, Becherschutz als zwei marineblaue Schienen über den tiefen Deckeln; blankes Messing als Visierbänder an Daumen, Knie und unter dem Rand; Koffer als zwei hohle Hälften in gestuftem Marineblau mit gekappten Ecken, zyanblauen Schlössern und Kleberspur, Schramme in Holo; Ständer als Achteckpfosten mit Visierpolstern.",
      "Hinge rods and posts, tone-hole chimneys, guard feet and the guard of the low C, strap slider, neck tenon and octave post, hinges and neck saddle of the case, sleeves of the prongs, chips and rust spots.",
      "Achsen und Säulchen, Tonlochkamine, Schutzfüsse und der Schutz des tiefen C, Gurtschieber, Bogenzapfen und Oktavsäulchen, Scharniere und Bogensattel des Koffers, Hüllen der Gabelzinken, Abplatzer und Rostflecken."],
     ["Cups 30 to 40 mm and 15 mm deep down to the tube, pearls 18 mm; the two low bell keys and their guard one plate, palm and side keys one fin each; bow in two mitres; yoke one U plate of 25 mm, column from the floor joint, legs 25 mm with their feet; case walls 25 mm, latches 60 mm, handle a lug; strap cords 25 mm.",
      "Deckel 30 bis 40 mm und 15 mm tief bis ans Rohr, Perlen 18 mm; die zwei tiefen Becherklappen samt Schutz eine Platte, Palm- und Seitenklappen je eine Finne; Knie in zwei Gehrungen; Gabel eine U-Platte von 25 mm, Säule ab dem Beingelenk, Beine 25 mm mit ihren Füssen; Kofferwände 25 mm, Schlösser 60 mm, Griff eine Nase; Gurtschnüre 25 mm.",
      "Hinge blocks, fixed cups, table and little-finger plates, thumb hook and rest, strap ring, octave lever, cork, bare bow, bow block, lid pad, hub, feet, yoke pad.",
      "Achsblöcke, feste Deckel, Tisch- und Kleinfingerplatten, Daumenhaken und -auflage, Gurtring, Oktavhebel, Kork, blankes Knie, Knieblock, Deckelpolster, Nabe, Füsse, Gabelpolster."],
     ["Upper and lower stack one cyan strip each on the A and the E key, bell keys one plate; bell as stem, open cyan flare with a 12 mm wall and the bare band 70 mm wide; tubes at least 36 mm, neck 33 mm with the mouthpiece as its black end; cradle one block, yoke a U of 50 mm prongs, column and legs 50 mm; case walls 40 mm, handle lug 170 mm, sticker 180 mm, scuff a band along the near edge; strap one V plate and a solid pad.",
      "Oberer und unterer Stapel je ein zyanblauer Streifen auf der A- und der E-Klappe, Becherklappen eine Platte; Becher aus Schaft, offener Zyanstürze mit 12 mm Wand und dem blanken Band von 70 mm; Rohre mindestens 36 mm, S-Bogen 33 mm mit dem Mundstück als schwarzem Ende; Auflage ein Block, Gabel ein U von 50 mm, Säule und Beine 50 mm; Kofferwände 40 mm, Griffnase 170 mm, Kleber 180 mm, Schramme ein Band an der vorderen Kante; Gurt eine V-Platte und ein volles Polster.",
      "Single cups and pearls, socket, brace, thumb band, low C, palm and side keys, ligature, hook, latches, plush bed.",
      "Einzelne Deckel und Perlen, Aufnahme, Steg, Daumenband, tiefes C, Palm- und Seitenklappen, Blattschraube, Haken, Schlösser, Plüschbett."],
     ["Body one cone of 48 to 68 mm, bow and bell stem one hook, the bare band 75 mm and the closed cyan flare 80 mm long; neck and mouthpiece one bent tube of 44 mm; strap one magenta band of 55 mm; stand as post, three legs of 60 mm, cradle block and yoke U; case as tray and lid block with corners cut 60 to 120 mm.",
      "Korpus ein Konus von 48 bis 68 mm, Knie und Becherschaft ein Haken, das blanke Band 75 mm und die geschlossene Zyanstürze 80 mm lang; S-Bogen und Mundstück ein gebogenes Rohr von 44 mm; Gurt ein Magentaband von 55 mm; Ständer aus Pfosten, drei Beinen von 60 mm, Auflageblock und Gabel-U; Koffer als Wannen- und Deckelblock mit 60 bis 120 mm gekappten Ecken.",
      "All keys, the hollows of bell and case, handle, sticker and scuff, strap pad.",
      "Alle Klappen, die Höhlungen von Becher und Koffer, Griff, Kleber und Schramme, Gurtpolster."]])
fine_lines(s, {50: 0.08, 100: 0.07, 200: 0.05, 500: 0.04}, {50: 0.07, 100: 0.06, 200: 0.05, 500: 0.04})
paint_order(s)
open_mouth(s)
