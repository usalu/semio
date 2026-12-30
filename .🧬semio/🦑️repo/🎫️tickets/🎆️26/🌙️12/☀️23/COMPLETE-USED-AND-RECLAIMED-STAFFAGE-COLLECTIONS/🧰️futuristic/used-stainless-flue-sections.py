"""🧯 Used stainless flue sections as octagonal light barrels in dark yokes: a cyan lock ring at every joint, holo tee, bend and hood, magenta heat tint where the gas enters and leaves.

See ../styles-brief.md, ../style-notes-futuristic.md and ../reports/used-stainless-flue-sections.md.
"""
import sys
from math import dist
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from bench_c import T, octa, r4
from fine_lines import fine_lines
from paint_order import paint_order

TONES = dict(D="hull-deep", H="hull", L="hull-lift", V="visor", O="holo", C="cyan", M="magenta")


def dress(finish):
    """🎨 Swatch and material of a finish letter."""
    tone, _, material = finish.partition("@")
    return TONES[tone], material or None


def pierced(sheet, bone, sid, finish, along, a0, a1, outer, *holes):
    """🕳️ A plate with holes pushed along the length (`u`: points normal, left) or the normal (`v`: points along, left) of its bone; the drawing slits it from an outline point to the first point of each hole."""
    swatch, material = dress(finish)
    turn = (lambda p: [r4(p[0]), r4(p[1])]) if along == "u" else (lambda p: [r4(p[1]), r4(p[0])])
    sheet._solid(bone, sid, swatch, material, "body", {"kind": "extrude", "plane": "yz" if along == "u" else "zx", "profile": [turn(p) for p in outer], "holes": [[turn(p) for p in reversed(loop)] for loop in holes], "from": r4(a0), "to": r4(a1)})
    slits = {min(range(len(outer)), key=lambda i: dist(outer[i], loop[0])): loop for loop in holes}
    points = []
    for i, p in enumerate(outer):
        points.append(p)
        if i in slits:
            loop = slits[i]
            points += [loop[0], *loop[:0:-1], loop[0], p]
    order = sheet._order(bone, [[a, *p] if along == "u" else [p[0], a, p[1]] for p in outer for a in (a0, a1)], 0)
    sheet._shape(bone, sid, swatch, "body", order, {"kind": "poly", "points": [[r4(a), r4(b)] for a, b in points], "closed": True, "solid": {"kind": "extruded", "sweep": along, "z0": r4(a0), "z1": r4(a1)}})


def pipe(sheet, bone, sid, finish, a0, a1, radius, wall, along="u", at=0):
    """🌀 An open octagonal pipe about the bone, or about its normal at `at`."""
    pierced(sheet, bone, sid, finish, along, a0, a1, octa(at, 0, radius), octa(at, 0, radius - wall))


def half(sheet, bone, sid, finish, u0, u1, radius, wall, side=1):
    """🌗 The upper (1) or lower (-1) half of an octagonal pipe."""
    swatch, material = dress(finish)
    arch = lambda r: [(0, -r), (r * T, -r), (r, -r * T), (r, r * T), (r * T, r), (0, r)]
    sheet.bar(bone, sid, swatch, [(side * a, b) for a, b in arch(radius) + arch(radius - wall)[::-1]], u0, u1, role="body", mat=material)


def elbow(sheet, bone, sid, finish, stations, radius, wall):
    """🦾 A mitred octagonal pipe through stations (along, normal, tilt along, tilt normal); the drawings take its flank, its face and its top."""
    swatch, material = dress(finish)
    rings = [[(u + a * q, v + b * q, w) for q, w in octa(0, 0, r)] for r in (radius, radius - wall) for u, v, a, b in stations]
    n, faces = len(stations), []
    at = lambda s, k: s * 8 + k % 8
    quad = lambda i, j, k, l: faces.extend([[i, k, j], [i, l, k]])
    for k in range(8):
        for s in range(n - 1):
            quad(at(s, k), at(s + 1, k), at(s + 1, k + 1), at(s, k + 1))
            quad(at(s + n, k), at(s + n, k + 1), at(s + n + 1, k + 1), at(s + n + 1, k))
        quad(at(0, k), at(0, k + 1), at(n, k + 1), at(n, k))
        quad(at(n - 1, k), at(2 * n - 1, k), at(2 * n - 1, k + 1), at(n - 1, k + 1))
    vertices = [p for r in rings for p in r]
    turned = sum(a[0] * (b[1] * c[2] - b[2] * c[1]) + a[1] * (b[2] * c[0] - b[0] * c[2]) + a[2] * (b[0] * c[1] - b[1] * c[0]) for a, b, c in ([vertices[i] for i in f] for f in faces)) < 0
    sheet._solid(bone, sid, swatch, material, "body", {"kind": "polyhedron", "vertices": [[r4(c) for c in p] for p in vertices], "triangles": [f[::-1] if turned else f for f in faces]})
    order = sheet._order(bone, [p for r in rings[:n] for p in r], 0)
    u, v, a, b = stations[-1]
    t = radius * T
    flank = [(p + c * q, s + d * q) for q, row in ((-radius, stations), (radius, stations[::-1])) for p, s, c, d in row]
    face = [(0, -radius), (u - a * t, -radius), (u - a * radius, -t), (u - a * radius, t), (u - a * t, radius), (0, radius)]
    top = [(-radius, -t), (-t, -radius), (v + b * t, -radius), (v + b * radius, -t), (v + b * radius, t), (v + b * t, radius), (-t, radius), (-radius, t)]
    lateral = sheet.fig.frames[bone]["o"][2]
    for view, points, sweep, span in (("e", flank, "w", (lateral - radius, lateral + radius)), ("f", face, "v", (-radius, v + b * radius)), ("p", top, "u", (0, u - a * radius))):
        sheet._shape(bone, sid, swatch, "body", order, {"kind": "poly", "points": [[r4(p), r4(q)] for p, q in points], "closed": True, "solid": {"kind": "extruded", "sweep": sweep, "z0": r4(span[0]), "z1": r4(span[1])}}, view)


STEEL, BAND, LINER, WOOD, ROD, TINT, LABEL = "@stainless-shell", "@stainless-band", "@stainless-liner", "@softwood", "@galvanised-rod", "@heat-tint", "@label-residue"
s = Plant("used-stainless-flue-sections", "stainless-shell", "stainless-band", "🧱️components")
fine, medium, coarse, speck = s.sheets
s.cut("""
sail pallet runner-right D@softwood|-.5 -.4 0 .014 .014 0 1.186 0 1.2 .014 1.2 .1 1.055 .1 1.055 .05 1.027 .022 .7005 .022 .6725 .05 .6725 .1 .5275 .1 .5275 .05 .4995 .022 .173 .022 .145 .05 .145 .1 0 .1|-.5 -.4 0 .02 .02 0 1.18 0 1.2 .02 1.2 .084 1.05 .084 1.05 .06 1.02 .03 .705 .03 .675 .06 .675 .084 .525 .084 .525 .06 .495 .03 .18 .03 .15 .06 .15 .084 0 .084|-.5 -.38 0 .03 .03 0 1.17 0 1.2 .03 1.2 .1 1.04 .1 1.04 .07 1.005 .035 .715 .035 .68 .07 .68 .1 .52 .1 .52 .07 .485 .035 .195 .035 .16 .07 .16 .1 0 .1|-
sail pallet runner-middle D@softwood|-.05 .05 0 .014 .014 0 1.186 0 1.2 .014 1.2 .1 1.055 .1 1.055 .05 1.027 .022 .7005 .022 .6725 .05 .6725 .1 .5275 .1 .5275 .05 .4995 .022 .173 .022 .145 .05 .145 .1 0 .1|-.05 .05 0 .02 .02 0 1.18 0 1.2 .02 1.2 .084 1.05 .084 1.05 .06 1.02 .03 .705 .03 .675 .06 .675 .084 .525 .084 .525 .06 .495 .03 .18 .03 .15 .06 .15 .084 0 .084|-.06 .06 0 .03 .03 0 1.17 0 1.2 .03 1.2 .1 1.04 .1 1.04 .07 1.005 .035 .715 .035 .68 .07 .68 .1 .52 .1 .52 .07 .485 .035 .195 .035 .16 .07 .16 .1 0 .1|-
sail pallet runner-left D@softwood|.4 .5 0 .014 .014 0 1.186 0 1.2 .014 1.2 .1 1.055 .1 1.055 .05 1.027 .022 .7005 .022 .6725 .05 .6725 .1 .5275 .1 .5275 .05 .4995 .022 .173 .022 .145 .05 .145 .1 0 .1|.4 .5 0 .02 .02 0 1.18 0 1.2 .02 1.2 .084 1.05 .084 1.05 .06 1.02 .03 .705 .03 .675 .06 .675 .084 .525 .084 .525 .06 .495 .03 .18 .03 .15 .06 .15 .084 0 .084|.38 .5 0 .03 .03 0 1.17 0 1.2 .03 1.2 .1 1.04 .1 1.04 .07 1.005 .035 .715 .035 .68 .07 .68 .1 .52 .1 .52 .07 .485 .035 .195 .035 .16 .07 .16 .1 0 .1|-
slab pallet cross-back V@softwood|.1 .122 0 -.488 .012 -.5 .133 -.5 .145 -.488 .145 .488 .133 .5 .012 .5 0 .488|.084 .114 0 -.48 .02 -.5 .15 -.5 .15 .5 .02 .5 0 .48|-|-
slab pallet cross-middle V@softwood|.1 .122 .5275 -.488 .5395 -.5 .6605 -.5 .6725 -.488 .6725 .488 .6605 .5 .5395 .5 .5275 .488|.084 .114 .525 -.5 .675 -.5 .675 .5 .525 .5|-|-
slab pallet cross-front V@softwood|.1 .122 1.055 -.488 1.067 -.5 1.188 -.5 1.2 -.488 1.2 .488 1.188 .5 1.067 .5 1.055 .488|.084 .114 1.05 -.5 1.18 -.5 1.2 -.48 1.2 .48 1.18 .5 1.05 .5|-|-
slab pallet deck-1 H@softwood|.122 .144 0 -.488 .012 -.5 1.188 -.5 1.2 -.488 1.2 -.352 1.188 -.34 .012 -.34 0 -.352|.114 .144 0 -.48 .02 -.5 1.18 -.5 1.2 -.48 1.2 -.34 0 -.34|-|-
slab pallet deck-2 H@softwood|.122 .144 0 -.278 .012 -.29 1.188 -.29 1.2 -.278 1.2 -.142 1.188 -.13 .012 -.13 0 -.142|.114 .144 0 -.29 1.2 -.29 1.2 -.13 0 -.13|-|-
slab pallet deck-3 H@softwood|.122 .144 0 -.068 .012 -.08 1.188 -.08 1.2 -.068 1.2 .068 1.188 .08 .012 .08 0 .068|.114 .144 0 -.08 1.2 -.08 1.2 .08 0 .08|-|-
slab pallet deck-4 H@softwood|.122 .144 0 .142 .012 .13 1.188 .13 1.2 .142 1.2 .278 1.188 .29 .012 .29 0 .278|.114 .144 0 .13 1.2 .13 1.2 .29 0 .29|-|-
slab pallet deck-5 L@softwood|.122 .144 0 .352 .012 .34 1.188 .34 1.2 .352 1.2 .42 1.17 .432 1.15 .465 1.115 .5 .012 .5 0 .488|.114 .144 0 .34 1.2 .34 1.2 .41 1.11 .5 .02 .5 0 .48|-|-
slab pallet base D@softwood|-|-|-|0 .07 0 -.46 .04 -.5 1.16 -.5 1.2 -.46 1.2 .46 1.16 .5 .04 .5 0 .46
slab pallet deck H@softwood|-|-|-|.07 .144 0 -.46 .04 -.5 1.16 -.5 1.2 -.46 1.2 .46 1.16 .5 .04 .5 0 .46
cross frames yoke-low-1 D@softwood|.25 .31 .144 -.5 .244 -.5 .244 -.4785 .194 -.4285 .194 -.3415 .244 -.2915 .244 -.2485 .194 -.1985 .194 -.1115 .244 -.0615 .244 -.0185 .194 .0315 .194 .1185 .244 .1685 .244 .2 .144 .2|.245 .315 .144 -.5 .234 -.5 .234 -.4685 .194 -.4285 .194 -.3415 .239 -.2965 .239 -.2435 .194 -.1985 .194 -.1115 .239 -.0665 .239 -.0135 .194 .0315 .194 .1185 .234 .1585 .234 .2 .144 .2|-|-
cross frames yoke-low-2 D@softwood|.6 .66 .144 -.5 .21 -.5 .225 -.485 .244 -.4785 .194 -.4285 .194 -.3415 .244 -.2915 .244 -.2485 .194 -.1985 .194 -.1115 .244 -.0615 .244 -.0185 .194 .0315 .194 .1185 .244 .1685 .244 .2 .144 .2|.595 .665 .144 -.5 .234 -.5 .234 -.4685 .194 -.4285 .194 -.3415 .239 -.2965 .239 -.2435 .194 -.1985 .194 -.1115 .239 -.0665 .239 -.0135 .194 .0315 .194 .1185 .234 .1585 .234 .2 .144 .2|-|-
cross frames yoke-low-3 D@softwood|.95 1.01 .144 -.5 .244 -.5 .244 -.4785 .194 -.4285 .194 -.3415 .244 -.2915 .244 -.2485 .194 -.1985 .194 -.1115 .244 -.0615 .244 -.0185 .194 .0315 .194 .1185 .244 .1685 .244 .2 .144 .2|.945 1.015 .144 -.5 .234 -.5 .234 -.4685 .194 -.4285 .194 -.3415 .239 -.2965 .239 -.2435 .194 -.1985 .194 -.1115 .239 -.0665 .239 -.0135 .194 .0315 .194 .1185 .234 .1585 .234 .2 .144 .2|-|-
cross frames yoke-top-1 D@softwood|.25 .31 .364 -.5 .504 -.5 .504 -.4785 .454 -.4285 .454 -.3415 .504 -.2915 .504 -.2485 .454 -.1985 .454 -.1115 .504 -.0615 .504 -.0185 .454 .0315 .454 .1185 .504 .1685 .504 .2 .364 .2 .364 .1585 .404 .1185 .404 .0315 .364 -.0085 .364 -.0715 .404 -.1115 .404 -.1985 .364 -.2385 .364 -.3015 .404 -.3415 .404 -.4285 .364 -.4685|.245 .315 .364 -.5 .494 -.5 .494 -.4685 .454 -.4285 .454 -.3415 .499 -.2965 .499 -.2435 .454 -.1985 .454 -.1115 .499 -.0665 .499 -.0135 .454 .0315 .454 .1185 .494 .1585 .494 .2 .364 .2 .364 .1585 .404 .1185 .404 .0315 .364 -.0085 .364 -.0715 .404 -.1115 .404 -.1985 .364 -.2385 .364 -.3015 .404 -.3415 .404 -.4285 .364 -.4685|-|-
cross frames yoke-top-2 D@softwood|.6 .66 .364 -.5 .504 -.5 .504 -.4785 .454 -.4285 .454 -.3415 .504 -.2915 .504 -.2485 .454 -.1985 .454 -.1115 .504 -.0615 .504 -.0185 .454 .0315 .454 .1185 .504 .1685 .504 .2 .364 .2 .364 .1585 .404 .1185 .404 .0315 .364 -.0085 .364 -.0715 .404 -.1115 .404 -.1985 .364 -.2385 .364 -.3015 .404 -.3415 .404 -.4285 .364 -.4685|.595 .665 .364 -.5 .494 -.5 .494 -.4685 .454 -.4285 .454 -.3415 .499 -.2965 .499 -.2435 .454 -.1985 .454 -.1115 .499 -.0665 .499 -.0135 .454 .0315 .454 .1185 .494 .1585 .494 .2 .364 .2 .364 .1585 .404 .1185 .404 .0315 .364 -.0085 .364 -.0715 .404 -.1115 .404 -.1985 .364 -.2385 .364 -.3015 .404 -.3415 .404 -.4285 .364 -.4685|-|-
cross frames yoke-top-3 D@softwood|.95 1.01 .364 -.5 .504 -.5 .504 -.4785 .454 -.4285 .454 -.3415 .504 -.2915 .504 -.2485 .454 -.1985 .454 -.1115 .504 -.0615 .504 -.0185 .454 .0315 .454 .1185 .504 .1685 .504 .2 .364 .2 .364 .1585 .404 .1185 .404 .0315 .364 -.0085 .364 -.0715 .404 -.1115 .404 -.1985 .364 -.2385 .364 -.3015 .404 -.3415 .404 -.4285 .364 -.4685|.945 1.015 .364 -.5 .494 -.5 .494 -.4685 .454 -.4285 .454 -.3415 .499 -.2965 .499 -.2435 .454 -.1985 .454 -.1115 .499 -.0665 .499 -.0135 .454 .0315 .454 .1185 .494 .1585 .494 .2 .364 .2 .364 .1585 .404 .1185 .404 .0315 .364 -.0085 .364 -.0715 .404 -.1115 .404 -.1985 .364 -.2385 .364 -.3015 .404 -.3415 .404 -.4285 .364 -.4685|-|-
facet pipe-1 label-1 O@label-residue|-.1075 -.105 .36 -.035 .5 -.035 .5 .012 .477 .035 .36 .035|-.109 -.105 .33 -.042 .53 -.042 .53 .01 .498 .042 .33 .042|-|-
facet pipe-3 label-3 O@label-residue|-.1075 -.105 .36 -.035 .485 -.035 .5 -.02 .5 .035 .385 .035 .36 .01|-.109 -.105 .33 -.042 .53 -.042 .53 .042 .362 .042 .33 .01|-|-
facet pipe-1 clasp-1 O|-.013 .013 .915 .112 .965 .112 .965 .118 .959 .124 .921 .124 .915 .118|-|-|-
facet pipe-2 clasp-2 O|-.013 .013 .915 .112 .965 .112 .965 .118 .959 .124 .921 .124 .915 .118|-|-|-
facet pipe-3 clasp-3 O|-.013 .013 .915 .112 .965 .112 .965 .118 .959 .124 .921 .124 .915 .118|-|-|-
facet pipe-4 clasp-4 O|-.013 .013 .915 .112 .965 .112 .965 .118 .959 .124 .921 .124 .915 .118|-|-|-
facet pipe-5 clasp-5 O|-.013 .013 .915 .112 .965 .112 .965 .118 .959 .124 .921 .124 .915 .118|-|-|-
facet tee clasp-tee O|-.013 .013 .475 .112 .525 .112 .525 .118 .519 .124 .481 .124 .475 .118|-|-|-
slab pipe-1 seam-1 V@stainless-shell|.105 .107 .08 -.005 .815 -.005 .815 .005 .08 .005|-|-|-
slab pipe-2 seam-2 V@stainless-shell|.105 .107 .08 -.005 .815 -.005 .815 .005 .08 .005|-|-|-
facet tee saddle-right O@stainless-shell|-.105 -.076 .2065 .0435 .2935 .0435 .355 .105 .145 .105|-.105 -.0745 .2065 .0435 .2935 .0435 .355 .105 .145 .105|-|-
facet tee saddle-left O@stainless-shell|.076 .105 .2065 .0435 .2935 .0435 .355 .105 .145 .105|-|-|-
slab tee branch-floor D@stainless-liner|.106 .112 .3255 -.0313 .3255 .0313 .2813 .0755 .2187 .0755 .1745 .0313 .1745 -.0313 .2187 -.0755 .2813 -.0755|.106 .116 .3245 -.0309 .3245 .0309 .2809 .0745 .2191 .0745 .1755 .0309 .1755 -.0309 .2191 -.0745 .2809 -.0745|.108 .13 .32 -.029 .32 .029 .279 .07 .221 .07 .18 .029 .18 -.029 .221 -.07 .279 -.07|-
slab tee branch M@heat-tint|-|-|-|.09 .295 .355 -.0435 .355 .0435 .2935 .105 .2065 .105 .145 .0435 .145 -.0435 .2065 -.105 .2935 -.105
cross bend-out bend-floor D@stainless-liner|.07 .076 .0755 -.0313 .0755 .0313 .0313 .0755 -.0313 .0755 -.0755 .0313 -.0755 -.0313 -.0313 -.0755 .0313 -.0755|.07 .08 .0745 -.0309 .0745 .0309 .0309 .0745 -.0309 .0745 -.0745 .0309 -.0745 -.0309 -.0309 -.0745 .0309 -.0745|-|-
turn cap cone V@stainless-shell|1 .16 .105 .2 .08|1 .155 .105 .2 .078|-|-
turn cap mouth D@stainless-liner|1 .2 .068 .203 .068|-|-|-
facet cap strap-ahead L|-.0125 .0125 .18 -.092 .275 -.092 .275 -.082 .18 -.082|-|-|-
facet cap strap-behind L|-.0125 .0125 .18 .082 .275 .082 .275 .092 .18 .092|-|-|-
slab cap strap-right L|-.0125 .0125 .18 -.092 .275 -.092 .275 -.082 .18 -.082|-.015 .015 .17 -.1 .27 -.1 .27 -.075 .17 -.075|-|-
slab cap strap-left L|-.0125 .0125 .18 .082 .275 .082 .275 .092 .18 .092|-.015 .015 .17 .075 .27 .075 .27 .1 .17 .1|-|-
turn cap neck D@stainless-shell|-|-|1 .15 .08 .262 .08|-
turn cap stem O@stainless-shell|-|-|-|1 -.06 .1 .25 .1
turn cap hood-rim C@stainless-shell|1 .275 .15 .287 .1223|1 .272 .15 .287 .115|1 .256 .15 .282 .15|1 .245 .15 .285 .15
turn cap hood-tint M@heat-tint|1 .287 .1223 .314 .06|1 .287 .115 .315 .058|-|-
turn cap hood O@stainless-shell|1 .314 .06 .34 .006|1 .315 .058 .34 .01|1 .282 .15 .34 .015|-
turn cap hood-speck C@stainless-shell|-|-|-|1 .285 .15 .34 .03
slab console plate L|-.01 0 -.155 -.118 -.143 -.13 .118 -.13 .13 -.118 .13 .118 .118 .13 -.143 .13 -.155 .118|-.02 0 -.155 -.13 .115 -.13 .13 -.115 .13 .115 .115 .13 -.155 .13|-.04 0 -.155 -.13 .1 -.13 .13 -.1 .13 .1 .1 .13 -.155 .13|-
facet console arm-right H|-.13 -.12 -.155 -.3 -.125 -.3 .13 -.03 .13 -.01 -.155 -.01|-.13 -.11 -.155 -.3 -.12 -.3 .13 -.045 .13 -.02 -.155 -.02|-.13 -.09 -.155 -.3 -.11 -.3 .13 -.06 .13 -.04 -.155 -.04|-
facet console arm-left V|.12 .13 -.155 -.3 -.125 -.3 .13 -.03 .13 -.01 -.155 -.01|.11 .13 -.155 -.3 -.12 -.3 .13 -.045 .13 -.02 -.155 -.02|.09 .13 -.155 -.3 -.11 -.3 .13 -.06 .13 -.04 -.155 -.04|-
slab console drain O|-.05 -.01 .015 -.0062 .015 .0062 .0062 .015 -.0062 .015 -.015 .0062 -.015 -.0062 -.0062 -.015 .0062 -.015|-|-|-
facet console wedge V|-|-|-|-.13 .13 -.155 -.3 -.1 -.3 .13 -.07 .13 0 .113 0 .113 .075 -.113 .075 -.113 0 -.155 0
slab clamp-1 wall-plate-1 H|0 .04 -.155 -.094 -.149 -.1 -.147 -.1 -.147 .1 -.149 .1 -.155 .094|-|-|-
slab clamp-2 wall-plate-2 H|0 .04 -.155 -.094 -.149 -.1 -.147 -.1 -.147 .1 -.149 .1 -.155 .094|-|-|-
slab clamp-1 clamp-1 L|-|-|-|0 .07 .122 -.05 .122 .05 .05 .122 -.05 .122 -.09 .1 -.155 .1 -.155 -.1 -.09 -.1 -.05 -.122 .05 -.122
slab clamp-2 clamp-2 L|-|-|-|0 .07 .125 -.052 .125 .052 .052 .125 -.052 .125 -.09 .1 -.155 .1 -.155 -.1 -.09 -.1 -.052 -.125 .052 -.125
""")

for name, x in (("1", .28), ("2", .63), ("3", .98)):
    for side, left in (("a", -.27), ("b", -.04)):
        fine.bar("frames", f"rod-{name}{side}", "holo", [[.194, left - .007], [.194, left + .007], [.514, left + .007], [.514, left - .007]], x - .007, x + .007, role="body", mat="galvanised-rod")
        medium.bar("frames", f"rod-{name}{side}", "holo", [[.194, left - .011], [.194, left + .011], [.51, left + .011], [.51, left - .011]], x - .0125, x + .0125, role="body", mat="galvanised-rod")

for name in "12345":
    bone = "pipe-" + name
    pipe(fine, bone, f"foot-{name}", "V" + TINT, 0, .06, .105, .029)
    half(fine, bone, f"shell-{name}", "L" + STEEL, .06, .835, .105, .029)
    half(fine, bone, f"shell-{name}-under", "H" + STEEL, .06, .835, .105, .029, -1)
    pipe(fine, bone, f"socket-{name}", "V" + TINT, .835, .94, .105, .029)
    pipe(fine, bone, f"liner-{name}", "D" + LINER, -.06, .88, .076, .011)
    pipe(fine, bone, f"lock-{name}", "C" + BAND, .922, .957, .114, .03)

for name, tone in (("1", "L"), ("2", "H"), ("3", "L"), ("4", "H"), ("5", "L")):
    bone = "pipe-" + name
    pipe(medium, bone, f"shell-{name}", tone + STEEL, 0, .84, .105, .0305)
    pipe(medium, bone, f"socket-{name}", "V" + TINT, .84, .94, .105, .0305)
    pipe(medium, bone, f"liner-{name}", "D" + LINER, -.06, .86, .0745, .018)
    pipe(medium, bone, f"lock-{name}", "C" + BAND, .905, .957, .115, .04)
    pipe(coarse, bone, f"shell-{name}", tone + STEEL, 0, .94, .105, .034)
    pipe(coarse, bone, f"spigot-{name}", "D" + LINER, -.06, .3, .0745, .016)
    pipe(coarse, bone, f"lock-{name}", "C" + BAND, .885, .957, .115, .046)
    speck.bar(bone, f"shell-{name}", TONES[tone], octa(0, 0, .105), 0, .9, role="body", mat="stainless-shell")
    pipe(speck, bone, f"lock-{name}", "C" + BAND, .845, .957, .115, .065)

pipe(fine, "tee", "foot-tee", "V" + TINT, 0, .06, .105, .029)
half(fine, "tee", "shell-tee", "O" + STEEL, .06, .395, .105, .029)
half(fine, "tee", "shell-tee-under", "V" + STEEL, .06, .395, .105, .029, -1)
pipe(fine, "tee", "socket-tee", "V" + TINT, .395, .5, .105, .029)
pipe(fine, "tee", "liner-tee", "D" + LINER, -.06, .44, .076, .011)
pipe(fine, "tee", "lock-tee", "C" + BAND, .482, .517, .114, .03)
pipe(fine, "tee", "branch-shell", "O" + STEEL, .08, .14, .105, .029, "v", .25)
pipe(fine, "tee", "branch-tint", "M" + TINT, .14, .255, .105, .029, "v", .25)
pipe(fine, "tee", "branch-liner", "D" + LINER, .112, .295, .076, .011, "v", .25)
pipe(fine, "tee", "branch-lock", "C" + BAND, .237, .272, .114, .009, "v", .25)

pipe(medium, "tee", "shell-tee", "O" + STEEL, 0, .5, .105, .0305)
pipe(medium, "tee", "liner-tee", "D" + LINER, -.06, .42, .0745, .018)
pipe(medium, "tee", "lock-tee", "C" + BAND, .465, .517, .115, .04)
pipe(medium, "tee", "branch", "M" + TINT, .08, .25, .105, .0305, "v", .25)
pipe(medium, "tee", "branch-spigot", "D" + LINER, .116, .295, .0745, .018, "v", .25)
pipe(medium, "tee", "branch-lock", "C" + BAND, .225, .272, .115, .012, "v", .25)

pipe(coarse, "tee", "shell-tee", "O" + STEEL, 0, .5, .105, .034)
pipe(coarse, "tee", "spigot-tee", "D" + LINER, -.06, .2, .0745, .016)
pipe(coarse, "tee", "lock-tee", "C" + BAND, .445, .517, .115, .046)
pipe(coarse, "tee", "branch", "M" + TINT, .06, .295, .105, .04, "v", .25)

speck.bar("tee", "shell-tee", "holo", octa(0, 0, .105), 0, .46, role="body", mat="stainless-shell")
pipe(speck, "tee", "lock-tee", "C" + BAND, .405, .517, .115, .065)

pipe(fine, "bend", "bend-foot", "V" + TINT, 0, .06, .105, .029)
elbow(fine, "bend", "knee", "O" + STEEL, [(.06, 0, 0, 1), (.1218, 0, -.1989, 1), (.1989, .0319, -.5665, .8478), (.2285, .0615, -.7071, .7071)], .105, .029)
pipe(fine, "bend-out", "bend-lip", "L" + STEEL, 0, .08, .105, .029)
pipe(fine, "bend-out", "bend-spigot", "D" + LINER, .076, .14, .0755, .011)
elbow(medium, "bend", "knee", "O" + STEEL, [(0, 0, 0, 1), (.1218, 0, -.1989, 1), (.1989, .0319, -.5665, .8478), (.2851, .1181, -.7071, .7071)], .105, .0305)
pipe(medium, "bend-out", "bend-spigot", "D" + LINER, .08, .14, .0745, .018)
elbow(coarse, "bend", "knee", "O" + STEEL, [(0, 0, 0, 1), (.167, 0, -.4142, 1), (.2851, .1181, -.7071, .7071)], .105, .04)
pipe(coarse, "bend-out", "bend-spigot", "D" + LINER, .04, .14, .0745, .035)
elbow(speck, "bend", "knee", "O" + STEEL, [(0, 0, 0, 1), (.167, 0, -.4142, 1), (.3063, .1393, -.7071, .7071)], .105, .06)

pipe(fine, "cap", "cap-spigot", "D" + LINER, -.06, 0, .076, .011)
pipe(fine, "cap", "collar", "O" + STEEL, 0, .16, .105, .029)
pipe(medium, "cap", "cap-spigot", "D" + LINER, -.06, 0, .0745, .02)
pipe(medium, "cap", "collar", "O" + STEEL, 0, .155, .105, .0305)
pipe(coarse, "cap", "collar", "O" + STEEL, -.06, .16, .1045, .04)

pipe(fine, "console", "stub", "O" + STEEL, 0, .06, .105, .015, "v")
pipe(fine, "console", "console-lock", "C" + BAND, .042, .077, .114, .009, "v")
pipe(medium, "console", "stub", "C" + BAND, 0, .075, .113, .03, "v")
pipe(coarse, "console", "stub", "C" + BAND, 0, .075, .113, .045, "v")

for name in "12":
    bone = "clamp-" + name
    pierced(fine, bone, bone, "L" + BAND, "v", 0, .04, [[.114, -.0472], [.114, .0472], [.0472, .114], [-.0472, .114], [-.0892, .072], [-.147, .072], [-.147, .06], [-.1012, .06], [-.114, .0472], [-.114, -.0472], [-.1012, -.06], [-.147, -.06], [-.147, -.072], [-.0892, -.072], [-.0472, -.114], [.0472, -.114]], octa(0, 0, .105))
    pierced(medium, bone, bone, "L" + BAND, "v", 0, .04, [[.12, -.0497], [.12, .0497], [.0497, .12], [-.0497, .12], [-.0947, .075], [-.135, .075], [-.135, .1], [-.155, .1], [-.155, -.1], [-.135, -.1], [-.135, -.075], [-.0947, -.075], [-.0497, -.12], [.0497, -.12]], octa(0, 0, .105))
    pierced(coarse, bone, bone, "L" + BAND, "v", 0, .04, [[.125, -.0518], [.125, .0518], [.0518, .125], [-.0518, .125], [-.0768, .1], [-.155, .1], [-.155, -.1], [-.0768, -.1], [-.0518, -.125], [.0518, -.125]], octa(0, 0, .105))

pierced(coarse, "pallet", "deck", "H" + WOOD, "v", .1, .144, [[0, -.47], [0, -.16], [0, .16], [0, .47], [.03, .5], [1.17, .5], [1.2, .47], [1.2, -.47], [1.17, -.5], [.03, -.5]], [[.16, -.16], [.16, -.12], [1.04, -.12], [1.04, -.2], [.16, -.2]], [[.16, .16], [.16, .2], [1.04, .2], [1.04, .12], [.16, .12]])
for name, x in (("1", .28), ("2", .63), ("3", .98)):
    pierced(coarse, "frames", "yoke-" + name, "D" + WOOD, "u", x - .035, x + .035, [[.144, .2], [.144, -.155], [.144, -.5], [.244, -.5], [.244, -.4785], [.194, -.4285], [.194, -.3415], [.244, -.2915], [.354, -.2915], [.404, -.3415], [.404, -.4285], [.364, -.4685], [.364, -.5], [.504, -.5], [.504, -.4785], [.454, -.4285], [.454, -.3415], [.504, -.2915], [.504, -.2485], [.454, -.1985], [.454, -.1115], [.504, -.0615], [.504, -.0185], [.454, .0315], [.454, .1185], [.504, .1685], [.504, .2], [.364, .2], [.364, .1585], [.404, .1185], [.404, .0315], [.354, -.0185], [.244, -.0185], [.194, .0315], [.194, .1185], [.244, .1685], [.244, .2]], [[.194, -.155], [.194, -.1985], [.244, -.2485], [.354, -.2485], [.404, -.1985], [.404, -.1115], [.354, -.0615], [.244, -.0615], [.194, -.1115]])
for name, x in (("1", .28), ("2", .63), ("3", .95)):
    pierced(speck, "frames", "yoke-" + name, "D" + WOOD, "u", x - .05, x + .05, [[.144, .2], [.144, -.155], [.144, -.5], [.23, -.5], [.23, -.476], [.194, -.44], [.194, -.3415], [.23, -.305], [.368, -.305], [.404, -.3415], [.404, -.44], [.375, -.469], [.375, -.5], [.485, -.5], [.485, -.471], [.454, -.44], [.454, -.3415], [.49, -.305], [.49, -.235], [.454, -.1985], [.454, -.1115], [.49, -.075], [.49, -.005], [.454, .0315], [.454, .14], [.485, .171], [.485, .2], [.375, .2], [.375, .169], [.404, .14], [.404, .0315], [.368, -.005], [.23, -.005], [.194, .0315], [.194, .14], [.23, .176], [.23, .2]], [[.194, -.155], [.194, -.1985], [.23, -.235], [.368, -.235], [.404, -.1985], [.404, -.1115], [.368, -.075], [.23, -.075], [.194, -.1115]])

s.finish(
    ["A dismantled stainless flue as a rack of light barrels: five octagonal navy pipes and a holo tee, open from end to end, lie three over three in dark notched yokes; a cyan lock ring marks every joint, bend and rain cap glow holo, and the heat tint turns magenta where the gas entered and left.",
     "Ein abgebauter Edelstahlkamin als Gestell aus Lichtläufen: fünf achteckige Rohre in Marineblau und ein T-Stück in Holo, von Ende zu Ende offen, liegen drei über drei in dunklen, ausgeklinkten Jochen; ein zyanblauer Spannring zeigt jeden Stoss, Bogen und Regenhaube leuchten in Holo, und die Anlauffarbe wird magenta, wo das Gas eintrat und austrat.",
     "Octagons of 0.210 m across flats keep the diameter, length and axis of every element, so the stack closes joint on joint in the reinstalled poses; the lock rings stand 9 mm proud, one millimetre more than the bands of the rig.",
     "Achtecke von 0,210 m Schlüsselweite behalten Durchmesser, Länge und Achse jedes Elements, darum schliesst der Kamin in den montierten Stellungen Stoss auf Stoss; die Spannringe stehen 9 mm vor, einen Millimeter mehr als die Bänder des Gerüsts."],
    [["Each pipe is a lit upper and a darker lower half shell between two visor-blue tinted ends, with a sooted dark liner standing out as spigot; two torn label ghosts in holo, weld seams on the two free crowns; the tee sits on flat saddle cheeks; the bend is mitred in three cuts; the cap hangs on four straps; pallet of five bevelled boards on toothed runners, the last board with a broken corner.",
      "Jedes Rohr ist eine helle obere und eine dunklere untere Halbschale zwischen zwei angelaufenen Enden in Visierblau, der verrusste dunkle Innenmantel steht als Steckende vor; zwei eingerissene Etikettenspuren in Holo, Schweissnähte auf den zwei freien Scheiteln; das T-Stück sitzt auf flachen Sattelwangen; der Bogen ist in drei Gehrungen geschnitten; die Haube hängt an vier Bügeln; Palette aus fünf gefasten Brettern auf gezahnten Kufen, das letzte mit ausgebrochener Ecke.",
      "Mineral wool, wall flanges and nuts, the seams of the hidden pipes, the clasp of the branch, pallet nails.",
      "Mineralwolle, Wandflansche und Muttern, die Nähte der verdeckten Rohre, das Schloss am Abzweig, Palettennägel."],
     ["One shell per pipe, light and dark in turn, with one tinted end; lock rings 52 mm wide; labels grown to 200 mm; the whole branch in magenta; two straps under the hood; each clamp one piece; rods 25 mm.",
      "Ein Mantel je Rohr, abwechselnd hell und dunkel, mit einem angelaufenen Ende; Spannringe 52 mm breit; Etiketten auf 200 mm gewachsen; der ganze Abzweig in Magenta; zwei Bügel unter der Haube; jede Schelle ein Stück; Stangen 25 mm.",
      "Clasps, weld seams, foot tints, the drain of the console, the second saddle cheek.",
      "Schlösser, Schweissnähte, Anlauffarbe am Fuss, der Ablauf der Konsole, die zweite Sattelwange."],
     ["Open pipes with walls of 34 mm, a dark spigot and a cyan ring of 72 mm; low yoke, top yoke and rods of a station one pierced plate; deck one plate with two slots on three runners; the hood an upright cyan rim with a holo cone on a dark neck.",
      "Offene Rohre mit 34 mm Wand, dunklem Steckende und einem zyanblauen Ring von 72 mm; unteres Joch, oberes Joch und Stangen einer Achse sind eine durchbrochene Platte; das Deck eine Platte mit zwei Schlitzen auf drei Kufen; die Haube ein senkrechter zyanblauer Rand mit Holo-Kegel auf dunklem Hals.",
      "Labels, heat tint of the pipes and the hood, straps, cross boards, the band of the branch.",
      "Etiketten, Anlauffarbe der Rohre und der Haube, Bügel, Querbretter, das Band am Abzweig."],
     ["Filled octagonal bars, each ending in an open cyan ring of 112 mm; the branch one magenta block; the cap a holo stem under a cyan hood; the console one wedge, each clamp one block 70 mm high; yokes 100 mm wide; pallet in two layers.",
      "Gefüllte achteckige Stäbe, jeder mit einem offenen zyanblauen Ring von 112 mm am Ende; der Abzweig ein magentafarbener Block; die Haube ein Holo-Schaft unter zyanblauem Dach; die Konsole ein Keil, jede Schelle ein Block von 70 mm Höhe; Joche 100 mm breit; Palette in zwei Schichten.",
      "Spigots, bores behind the rings, runners and gaps of the pallet, the arms of console and clamps.",
      "Steckenden, Bohrungen hinter den Ringen, Kufen und Fugen der Palette, die Arme von Konsole und Schellen."]])
fine_lines(s, {50: 0.1, 100: 0.08, 200: 0.06, 500: 0.04}, {50: 0.1, 100: 0.1, 200: 0.09, 500: 0.05})
paint_order(s)
