"""🌀 Six used spiral ducts as a pyramid of octagonal bores in two magenta straps: the plugged-in tee and the mitred bend glow cyan, slanting seam blades run along the navy hulls, two dents bite dark facets into them.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from math import dist, hypot
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from bench_c import T, octa, r4
from fine_lines import fine_lines
from paint_order import paint_order

TONES = dict(D="hull-deep", H="hull", L="hull-lift", V="visor", O="holo", C="cyan", M="magenta")
HULL = [[0, -.1817], [.0926, -.2743], [.2236, -.2743], [.4535, -.0836], [.527, -.0101], [.6153, .1667], [.6153, .2333], [.527, .4101], [.4535, .4836], [.2236, .6743], [.0926, .6743], [0, .5817]]


def dress(finish):
    """🎨 Swatch and material of a finish letter."""
    tone, _, material = finish.partition("@")
    return TONES[tone], material or None


def ring(sheet, bone, sid, finish, along, a0, a1, outer, inner):
    """🕳️ An open ring pushed along the length (`u`: points up, left) or the height (`v`: points ahead, left) of its bone; the drawings cut it once at its first corner."""
    swatch, material = dress(finish)
    turn = (lambda p: [r4(p[0]), r4(p[1])]) if along == "u" else (lambda p: [r4(p[1]), r4(p[0])])
    sheet._solid(bone, sid, swatch, material, "body", {"kind": "extrude", "plane": "yz" if along == "u" else "zx", "profile": [turn(p) for p in outer], "holes": [[turn(p) for p in reversed(inner)]], "from": r4(a0), "to": r4(a1)})
    near = min(range(len(inner)), key=lambda i: dist(inner[i], outer[0]))
    loop = inner[near:] + inner[:near]
    points = [*outer, outer[0], loop[0], *loop[:0:-1], loop[0]]
    order = sheet._order(bone, [[a, *p] if along == "u" else [p[0], a, p[1]] for p in outer for a in (a0, a1)], 0)
    sheet._shape(bone, sid, swatch, "body", order, {"kind": "poly", "points": [[r4(a), r4(b)] for a, b in points], "closed": True, "solid": {"kind": "extruded", "sweep": along, "z0": r4(a0), "z1": r4(a1)}})


def duct(sheet, bone, sid, finish, u0, u1, up, left, radius, wall):
    """🌀 One octagonal pipe along the bone."""
    ring(sheet, bone, sid, finish, "u", u0, u1, octa(up, left, radius), octa(up, left, radius - wall))


def half(sheet, bone, sid, finish, u0, u1, up, left, radius, wall, side=1, bite=0):
    """🌗 The upper (1) or lower (-1) half of an octagonal pipe; `bite` pushes the shoulder towards the viewer of the elevation in."""
    swatch, material = dress(finish)
    arch = lambda r: [(0, -r), (r * T - bite, -r), (r, -r * T + bite), (r, r * T), (r * T, r), (0, r)]
    sheet.bar(bone, sid, swatch, [(up + side * a, left + b) for a, b in arch(radius) + arch(radius - wall)[::-1]], u0, u1, role="body", mat=material)


def blades(sheet, bone, sid, finish, face, teeth, width, spine, base, top, depth):
    """🗡️ The lock seam as a row of slanting blades on one spine, on the side (`e`) or the top (`p`) of a duct; every blade leans by its own height."""
    swatch, material = dress(finish)
    foot, lean = base + spine, top - base - spine
    points = [(teeth[0], base), (teeth[-1] + width, base)]
    for u in reversed(teeth):
        points += [(u + width, foot), (u + width + lean, top), (u + lean, top), (u, foot)]
    (sheet.plate if face == "e" else sheet.slab)(bone, sid, swatch, points, *depth, role="body", mat=material, views=face)


def strap(sheet, sid, u0, u1, thick):
    """🎀 A taut strap round the pyramid, `thick` on the flanks and thin under the bottom row."""
    outer = []
    for i, (v, w) in enumerate(HULL):
        (a, b), (c, d) = HULL[i - 1], HULL[(i + 1) % len(HULL)]
        e, f = hypot(v - a, w - b), hypot(c - v, d - w)
        p, q = ((w - b) / e, (a - v) / e), ((d - w) / f, (v - c) / f)
        k = thick / (1 + p[0] * q[0] + p[1] * q[1])
        outer.append([max(v + k * (p[0] + q[0]), -.008), w + k * (p[1] + q[1])])
    ring(sheet, "bundle", sid, "M@pet-strap", "u", u0, u1, outer, HULL)


def elbow(sheet, finish, axis, radius, wall):
    """🦾 The bend as an open mitred octagonal pipe along four stations of its `axis` (ahead, up): level, slanting, upright."""
    swatch, material = dress(finish)
    (a, b), (c, d), (e, f), (g, h) = axis
    tilt = [(0, 1), (T, 1), (1, T), (1, 0)]
    rings = [[[r4(x + n[0] * q), r4(y + n[1] * q), r4(w)] for q, w in octa(0, 0, r)] for r in (radius, radius - wall) for (x, y), n in zip(axis, tilt)]
    faces = []
    quad = lambda i, j, k, l: faces.extend([[i, j, k], [i, k, l]])
    at = lambda s, k: s * 8 + k % 8
    for k in range(8):
        for s in range(3):
            quad(at(s, k), at(s + 1, k), at(s + 1, k + 1), at(s, k + 1))
            quad(at(s + 4, k), at(s + 4, k + 1), at(s + 5, k + 1), at(s + 5, k))
        quad(at(0, k), at(0, k + 1), at(4, k + 1), at(4, k))
        quad(at(3, k), at(7, k), at(7, k + 1), at(3, k + 1))
    sheet._solid("run", "bend", swatch, material, "body", {"kind": "polyhedron", "vertices": [p for r in rings for p in r], "triangles": faces})
    order = sheet._order("run", [p for r in rings[:4] for p in r], 0)
    t = radius * T
    side = [(a, b - radius), (c - t, d - radius), (e - radius, f - t), (g - radius, h), (g + radius, h), (e + radius, f + t), (c + t, d + radius), (a, b + radius)]
    face = [(h, -radius), (b - t, -radius), (b - radius, -t), (b - radius, t), (b - t, radius), (h, radius)]
    top = [(a, -radius), (g - t, -radius), (g - radius, -t), (g - radius, t), (g - t, radius), (a, radius)]
    lateral = sheet.fig.frames["run"]["o"][2]
    for view, points, sweep, span in (("e", side, "w", (lateral - radius, lateral + radius)), ("f", face, "u", (g - radius, a)), ("p", top, "v", (b - radius, h))):
        sheet._shape("run", "bend", swatch, "body", order, {"kind": "poly", "points": [[r4(p), r4(q)] for p, q in points], "closed": True, "solid": {"kind": "extruded", "sweep": sweep, "z0": r4(span[0]), "z1": r4(span[1])}}, view)


def bitten(up, left, radius, bite):
    """🦷 An octagon whose shoulder towards the viewer of the elevation is pushed in."""
    points = octa(up, left, radius)
    points[7][0] -= bite
    points[0][1] += bite
    return points


ZINC, TIMBER = "galvanised-steel-white-rust", "@yard-softwood"
s = Plant("used-spiral-duct-bundle", ZINC, ZINC, "🧱️components")
fine, medium, coarse, speck = s.sheets
s.cut("""
cross bearer-a bearer-a D@yard-softwood|-.04 .04 0 -.665 0 .765 .01 .775 .07 .775 .08 .765 .08 -.665 .07 -.675 .01 -.675|-.04 .04 0 -.675 0 .775 .08 .775 .08 .728 .155 .728 .155 .66 .08 .585 .08 -.185 .155 -.26 .155 -.32 .13 -.345 .13 -.378 .08 -.428 .08 -.4995 .13 -.5495 .13 -.6 .08 -.6 .08 -.675|-.05 .05 0 -.675 0 .775 .08 .775 .155 .74 .155 .66 .08 .585 .08 -.185 .155 -.26 .155 -.34 .08 -.42 .08 -.675|-.0625 .0625 0 -.675 0 .775 .06 .775 .08 .755 .08 -.655 .06 -.675
cross bearer-a chock-a-left L@yard-softwood|-.035 .035 .08 .585 .155 .66 .155 .728 .08 .728|-|-|-
cross bearer-a chock-a-middle L@yard-softwood|-.035 .035 .08 -.185 .155 -.26 .155 -.32 .13 -.345 .13 -.378 .08 -.428|-|-|-
cross bearer-a chock-a-right L@yard-softwood|-.035 .035 .08 -.4995 .13 -.5495 .13 -.6 .08 -.6|-|-|-
cross bearer-b bearer-b D@yard-softwood|-.04 .04 0 -.665 0 .765 .01 .775 .07 .775 .08 .765 .08 -.665 .07 -.675 .01 -.675|-.04 .04 0 -.675 0 .775 .08 .775 .08 .728 .155 .728 .155 .66 .08 .585 .08 -.185 .155 -.26 .155 -.32 .13 -.345 .13 -.378 .08 -.428 .08 -.4995 .13 -.5495 .13 -.6 .08 -.6 .08 -.675|-.05 .05 0 -.675 0 .775 .08 .775 .155 .74 .155 .66 .08 .585 .08 -.185 .155 -.26 .155 -.34 .08 -.42 .08 -.675|-.0625 .0625 0 -.675 0 .775 .06 .775 .08 .755 .08 -.655 .06 -.675
cross bearer-b chock-b-left L@yard-softwood|-.035 .035 .08 .585 .155 .66 .155 .728 .08 .728|-|-|-
cross bearer-b chock-b-middle L@yard-softwood|-.035 .035 .08 -.185 .155 -.26 .155 -.32 .13 -.345 .13 -.378 .08 -.428|-|-|-
cross bearer-b chock-b-right L@yard-softwood|-.035 .035 .08 -.4995 .13 -.5495 .13 -.6 .08 -.6|-|-|-
facet truck portal V@painted-truck-steel|-.03 .03 -.33 0 -.27 0 -.27 .9 -.23 .94 .23 .94 .27 .9 .27 0 .33 0 .33 .98 .31 1 -.31 1 -.33 .98|-.03 .03 -.33 0 -.27 0 -.27 .9 -.23 .94 .23 .94 .27 .9 .27 0 .33 0 .33 .97 .3 1 -.3 1 -.33 .97|-.03 .04 -.335 0 -.265 0 -.265 .88 -.215 .93 .215 .93 .265 .88 .265 0 .335 0 .335 .96 .295 1 -.295 1 -.335 .96|-.03 .06 -.3475 0 -.2575 0 -.2575 .85 -.1975 .91 .1975 .91 .2575 .85 .2575 0 .3475 0 .3475 .93 .2775 1 -.2775 1 -.3475 .93
facet truck tie D@painted-truck-steel|-.025 .025 -.27 .03 .27 .03 .27 .09 -.27 .09|-|-|-
cross truck leg-a D@painted-truck-steel|-.33 -.27 0 -1.07 0 -.03 .03 -.03 .03 -1.03 .012 -1.07|-.33 -.27 0 -1.07 0 -.03 .03 -.03 .03 -1.07|-.335 -.265 0 -1.07 0 -.03 .03 -.03 .03 -1.07|-
cross truck leg-b D@painted-truck-steel|.27 .33 0 -1.07 0 -.03 .03 -.03 .03 -1.03 .012 -1.07|.27 .33 0 -1.07 0 -.03 .03 -.03 .03 -1.07|.265 .335 0 -1.07 0 -.03 .03 -.03 .03 -1.07|-
cross truck wheel-a D@painted-truck-steel|-.37 -.33 .15 -.0311 .15 .0311 .1061 .075 .0439 .075 0 .0311 0 -.0311 .0439 -.075 .1061 -.075|-.37 -.33 .15 -.0311 .15 .0311 .1061 .075 .0439 .075 0 .0311 0 -.0311 .0439 -.075 .1061 -.075|-|-
cross truck wheel-b D@painted-truck-steel|.33 .37 .15 -.0311 .15 .0311 .1061 .075 .0439 .075 0 .0311 0 -.0311 .0439 -.075 .1061 -.075|.33 .37 .15 -.0311 .15 .0311 .1061 .075 .0439 .075 0 .0311 0 -.0311 .0439 -.075 .1061 -.075|-|-
cross truck winch L@painted-truck-steel|-.08 .08 .88 .03 .88 .115 .905 .14 .975 .14 1 .115 1 .03|-.08 .08 .88 .03 .88 .11 .91 .14 .97 .14 1 .11 1 .03|-.09 .09 .87 .04 .87 .1 .91 .14 .96 .14 1 .1 1 .04|-.1 .1 .85 .06 .85 .14 .93 .14 1 .07 1 .06
facet fork carriage L@painted-truck-steel|-.07 -.03 -.36 .05 -.34 .03 .34 .03 .36 .05 .36 .2 .33 .23 -.33 .23 -.36 .2|-.07 -.03 -.36 .05 -.34 .03 .34 .03 .36 .05 .36 .19 .32 .23 -.32 .23 -.36 .19|-.08 -.03 -.36 .03 .36 .03 .36 .18 .31 .23 -.31 .23 -.36 .18|-.105 -.03 -.36 .08 .36 .08 .36 .16 .29 .23 -.29 .23 -.36 .16
cross fork tine-a L@painted-truck-steel|-.35 -.25 .058 -1.07 .08 -1.07 .08 -.07 .03 -.07 .03 -.3|-.35 -.25 .05 -1.07 .08 -1.07 .08 -.07 .03 -.07 .03 -.3|-|-
cross fork tine-b L@painted-truck-steel|.25 .35 .058 -1.07 .08 -1.07 .08 -.07 .03 -.07 .03 -.3|.25 .35 .05 -1.07 .08 -1.07 .08 -.07 .03 -.07 .03 -.3|-|-
slab fork tines L@painted-truck-steel|-|-|.03 .08 -.36 -.03 -.36 -1.07 -.24 -1.07 -.24 -.1 .24 -.1 .24 -1.07 .36 -1.07 .36 -.03|.005 .08 -.37 -.03 -.37 -1.07 -.24 -1.07 -.24 -.12 .24 -.12 .24 -1.07 .37 -1.07 .37 -.03
slab frame-a posts-a H@yard-softwood|0 .04 0 -.24 .02 -.26 2.513 -.26 2.513 -.13 2.463 -.18 .13 -.18 .08 -.13 .08 .13 .13 .18 2.463 .18 2.513 .13 2.513 .26 .02 .26 0 .24|-|-|-
slab frame-a head-a D@yard-softwood|0 .04 2.513 -.26 2.573 -.26 2.593 -.24 2.593 .24 2.573 .26 2.513 .26|-|-|-
slab frame-b posts-b L@yard-softwood|-.08 -.04 0 -.24 .02 -.26 2.513 -.26 2.513 -.13 2.463 -.18 .13 -.18 .08 -.13 .08 .13 .13 .18 2.463 .18 2.513 .13 2.513 .26 .02 .26 0 .24|-|-|-
slab frame-b head-b H@yard-softwood|-.08 -.04 2.513 -.26 2.573 -.26 2.593 -.24 2.593 .24 2.573 .26 2.513 .26|-|-|-
facet run rod-a C|-.01 .01 .59 .17 .61 .17 .61 .333 .59 .326|-|-|-
facet run rod-b C|-.01 .01 2.39 .17 2.41 .17 2.41 .326 2.39 .333|-|-|-
slab bundle tee-floor D|.532 .536 3.196 .3307 3.196 .3855 3.1574 .4241 3.1026 .4241 3.064 .3855 3.064 .3307 3.1026 .2921 3.1574 .2921|.532 .54 3.19 .3332 3.19 .383 3.1549 .4181 3.1051 .4181 3.07 .383 3.07 .3332 3.1051 .2981 3.1549 .2981|-|-
slab run bend-floor D|.2 .204 -.109 -.0265 -.109 .0265 -.1465 .064 -.1995 .064 -.237 .0265 -.237 -.0265 -.1995 -.064 -.1465 -.064|.2 .208 -.115 -.024 -.115 .024 -.149 .058 -.197 .058 -.231 .024 -.231 -.024 -.197 -.058 -.149 -.058|-|-
facet bundle tape-315 O@sealing-tape|-.2773 -.2743 .03 .0926 .082 .0926 .074 .13 .085 .17 .076 .2236 .03 .2236|-.2793 -.2743 .02 .0926 .1 .0926 .08 .15 .1 .2236 .02 .2236|-|-
slab bundle tape-250 V@sealing-tape|.527 .53 2.945 .3061 2.998 .3061 2.998 .4101 2.952 .4101 2.94 .37 2.955 .345|-|-|-
facet bundle rust-near O|-.0866 -.0836 .7 .36 .8 .372 .86 .365 .82 .41 .84 .435 .74 .44 .72 .405|-|-|-
facet bundle rust-far O|-.0866 -.0836 2.0 .39 2.06 .362 2.18 .375 2.15 .42 2.05 .44|-|-|-
slab bundle rust-top O|.527 .53 1.72 .32 1.8 .335 1.86 .318 1.88 .37 1.83 .4 1.75 .385|-|-|-
cross bundle row-bottom H|-|-|-|0 3 0 -.1817 .0926 -.2743 .2236 -.2743 .3162 -.1817 .3162 .5817 .2236 .6743 .0926 .6743 0 .5817
cross bundle row-upper L|-|-|-|0 3 .3162 -.0836 .4535 -.0836 .527 -.0101 .527 .4101 .4535 .4836 .3162 .4836
cross bundle row-apex O|-|-|-|0 3 .527 .1 .6153 .16 .6153 .24 .527 .3
cross bundle strap-a M@pet-strap|-|-|-|.84 .96 0 -.19 .0843 -.2943 .2319 -.2943 .465 -.1008 .5423 -.0234 .6353 .1617 .6353 .2383 .5423 .4234 .465 .5008 .2319 .6943 .0843 .6943 0 .59
cross bundle strap-b M@pet-strap|-|-|-|2.04 2.16 0 -.19 .0843 -.2943 .2319 -.2943 .465 -.1008 .5423 -.0234 .6353 .1617 .6353 .2383 .5423 .4234 .465 .5008 .2319 .6943 .0843 .6943 0 .59
cross bundle tee C|-|-|-|3 3.3 .527 .3061 .527 .4101 .4535 .4836 .3495 .4836 .276 .4101 .276 .3061 .3495 .2326 .4535 .2326
slab bundle tee-branch C|-|-|-|.5 .6153 3.21 .325 3.21 .3912 3.1631 .4381 3.0969 .4381 3.05 .3912 3.05 .325 3.0969 .2781 3.1631 .2781
cross run run O|-|-|-|0 3 .161 -.0333 .161 .0333 .1138 .0805 .0472 .0805 0 .0333 0 -.0333 .0472 -.0805 .1138 -.0805
facet run hanger-a V|-|-|-|-.045 .045 .52 .15 .635 .15 .62 .333 .54 .333
facet run hanger-b V|-|-|-|-.045 .045 2.4 .15 2.505 .15 2.49 .333 2.415 .333
""")

for sid, left in (("duct-315-left", .5162), ("duct-315-middle", .2)):
    half(fine, "bundle", sid, "H", 0, 3, .1581, left, .1581, .016)
    half(fine, "bundle", sid + "-under", "D", 0, 3, .1581, left, .1581, .016, -1)
half(fine, "bundle", "duct-315-right", "H", 0, 1.05, .1581, -.1162, .1581, .016)
half(fine, "bundle", "duct-315-right-dent", "D", 1.05, 1.55, .1581, -.1162, .1581, .016, bite=.045)
half(fine, "bundle", "duct-315-right-far", "H", 1.55, 3, .1581, -.1162, .1581, .016)
half(fine, "bundle", "duct-315-right-under", "D", 0, 3, .1581, -.1162, .1581, .016, -1)
half(fine, "bundle", "duct-250-left", "L", 0, 3, .4015, .3581, .1255, .016)
half(fine, "bundle", "duct-250-left-under", "H", 0, 3, .4015, .3581, .1255, .016, -1)
half(fine, "bundle", "duct-250-right", "L", 0, 2.78, .4015, .0419, .1255, .016)
half(fine, "bundle", "duct-250-right-dent", "D", 2.78, 3, .4015, .0419, .1255, .016, bite=.045)
half(fine, "bundle", "duct-250-right-under", "H", 0, 3, .4015, .0419, .1255, .016, -1)
half(fine, "bundle", "duct-160-apex", "O", 0, 3, .5348, .2, .0805, .014)
half(fine, "bundle", "duct-160-apex-under", "V", 0, 3, .5348, .2, .0805, .014, -1)
half(fine, "run", "run-duct", "O", 0, 3, .0805, 0, .0805, .014)
half(fine, "run", "run-duct-under", "V", 0, 3, .0805, 0, .0805, .014, -1)
duct(fine, "bundle", "lip-315-left", "O", 2.97, 3.006, .1581, .5162, .1591, .03)
duct(fine, "bundle", "lip-315-right", "O", 2.97, 3.006, .1581, -.1162, .1591, .03)
ring(fine, "bundle", "lip-250-right", "O", "u", 2.97, 3.006, bitten(.4015, .0419, .1265, .045), bitten(.4015, .0419, .0985, .036))
duct(fine, "bundle", "lip-160-apex", "C", 2.97, 3.006, .5348, .2, .0815, .026)
duct(fine, "run", "lip-run", "O", 2.982, 3.006, .0805, 0, .0815, .026)
duct(fine, "bundle", "sleeve-middle", "O", 3, 3.054, .1581, .2, .1575, .03)
duct(fine, "bundle", "sleeve-left", "O", -.054, 0, .1581, .5162, .1575, .03)
duct(fine, "bundle", "tee", "C", 3, 3.3, .4015, .3581, .1305, .03)
ring(fine, "bundle", "tee-branch", "C", "v", .5, .6165, octa(3.13, .3581, .08), octa(3.13, .3581, .064))
duct(fine, "bundle", "tee-collar", "L", 3.246, 3.266, .4015, .3581, .1365, .02)
blades(fine, "bundle", "seam-315-side", "L", "e", [.12, .4, .68, 1.62, 1.9, 2.2, 2.48, 2.76], .02, .008, .0926, .2236, (-.2763, -.2743))
blades(fine, "bundle", "seam-250-side", "H", "e", [.05, .33, .61, 1.0, 1.28, 1.56, 1.84, 2.26, 2.54], .02, .008, .3495, .4535, (-.0856, -.0836))
blades(fine, "bundle", "seam-160-side", "V", "e", [.2, .48, .76, 1.04, 1.32, 1.6, 1.88, 2.16, 2.44, 2.72], .02, .006, .5015, .5681, (.1175, .1195))
blades(fine, "run", "seam-run-side", "V", "e", [.12, .4, .68, .96, 1.24, 1.52, 1.8, 2.08, 2.5, 2.78], .02, .006, .0472, .1138, (-.0825, -.0805))
blades(fine, "bundle", "seam-250-left-top", "H", "p", [.08, .36, .64, 1.0, 1.28, 1.56, 1.92, 2.2, 2.48, 2.76], .02, .008, .3061, .4101, (.527, .529))
blades(fine, "bundle", "seam-160-top", "V", "p", [.2, .48, .76, 1.04, 1.32, 1.6, 1.88, 2.16, 2.44, 2.72], .02, .006, .1667, .2333, (.6153, .6173))
blades(fine, "bundle", "seam-250-right-top", "H", "p", [.05, .33, .61, 1.0, 1.28, 1.56, 1.84, 2.26, 2.54], .02, .008, -.0101, .0939, (.527, .529))
blades(fine, "bundle", "seam-315-left-top", "L", "p", [.2, .48, .76, 1.04, 1.32, 1.6, 1.88, 2.16, 2.44, 2.72], .02, .008, .4836, .5817, (.3162, .3182))
blades(fine, "bundle", "seam-315-right-top", "L", "p", [.12, .4, .68, 1.62, 1.9, 2.2, 2.48, 2.76], .02, .008, -.1817, -.0836, (.3162, .3182))
blades(fine, "run", "seam-run-top", "V", "p", [.12, .4, .68, .96, 1.24, 1.52, 1.8, 2.08, 2.5, 2.78], .02, .006, -.0333, .0333, (.161, .163))
strap(fine, "strap-a", .884, .916, .015)
strap(fine, "strap-b", 2.084, 2.116, .015)
elbow(fine, "C", [(0, .0805), (-.107, .0805), (-.173, .1465), (-.173, .2935)], .0805, .014)
duct(fine, "run", "bend-collar", "L", -.02, 0, .0805, 0, .088, .02)
duct(fine, "run", "tape-run", "D@sealing-tape", 2.93, 2.98, .0805, 0, .084, .0035)
for name, u in (("a", .6), ("b", 2.4)):
    ring(fine, "run", "clamp-" + name, "D", "u", u - .0175, u + .0175, [[.173, -.0383], [.173, .0383], [.1188, .0925], [.0925, .0925], [.0925, .104], [.0685, .104], [.0685, .0925], [.0422, .0925], [-.012, .0383], [-.012, -.0383], [.0422, -.0925], [.0685, -.0925], [.0685, -.104], [.0925, -.104], [.0925, -.0925], [.1188, -.0925]], octa(.0805, 0, .0805))

duct(medium, "bundle", "duct-315-left", "H", 0, 3, .1581, .5162, .1581, .037)
duct(medium, "bundle", "duct-315-middle", "D", 0, 3, .1581, .2, .1581, .037)
duct(medium, "bundle", "duct-315-right", "H", 0, 1.03, .1581, -.1162, .1581, .037)
ring(medium, "bundle", "duct-315-right-dent", "D", "u", 1.03, 1.57, bitten(.1581, -.1162, .1581, .055), bitten(.1581, -.1162, .1211, .042))
duct(medium, "bundle", "duct-315-right-far", "H", 1.57, 3, .1581, -.1162, .1581, .037)
duct(medium, "bundle", "duct-250-left", "L", 0, 3, .4015, .3581, .1255, .037)
duct(medium, "bundle", "duct-250-right", "L", 0, 2.75, .4015, .0419, .1255, .037)
ring(medium, "bundle", "duct-250-right-dent", "D", "u", 2.75, 3, bitten(.4015, .0419, .1255, .05), bitten(.4015, .0419, .0885, .036))
duct(medium, "bundle", "duct-160-apex", "O", 0, 3, .5348, .2, .0805, .032)
duct(medium, "run", "run-duct", "O", 0, 3, .0805, 0, .0805, .032)
duct(medium, "bundle", "sleeve-middle", "O", 3, 3.054, .1581, .2, .1575, .037)
duct(medium, "bundle", "sleeve-left", "O", -.054, 0, .1581, .5162, .1575, .037)
duct(medium, "bundle", "tee", "C", 3, 3.3, .4015, .3581, .1305, .042)
ring(medium, "bundle", "tee-branch", "C", "v", .5, .6165, octa(3.13, .3581, .083), octa(3.13, .3581, .06))
blades(medium, "bundle", "seam-315-side", "L", "e", [.2, .6, 1.7, 2.2, 2.65], .035, .016, .0926, .2236, (-.2783, -.2743))
blades(medium, "bundle", "seam-250-side", "H", "e", [.1, .5, 1.0, 1.4, 1.8, 2.3], .035, .016, .3495, .4535, (-.0876, -.0836))
blades(medium, "run", "seam-run-side", "V", "e", [.2, .75, 1.15, 1.55, 1.95, 2.55], .035, .012, .0472, .1138, (-.0845, -.0805))
blades(medium, "bundle", "seam-250-left-top", "H", "p", [.2, .6, 1.0, 1.4, 1.8, 2.3, 2.7], .035, .016, .3061, .4101, (.527, .531))
blades(medium, "bundle", "seam-250-right-top", "H", "p", [.1, .5, 1.0, 1.4, 1.8, 2.3], .035, .016, -.0101, .0939, (.527, .531))
blades(medium, "bundle", "seam-315-left-top", "L", "p", [.4, 1.0, 1.4, 1.8, 2.2, 2.6], .035, .016, .4836, .5817, (.3162, .3202))
strap(medium, "strap-a", .875, .925, .022)
strap(medium, "strap-b", 2.075, 2.125, .022)
elbow(medium, "C", [(0, .0805), (-.107, .0805), (-.173, .1465), (-.173, .2935)], .0805, .032)
for name, u in (("a", .6), ("b", 2.4)):
    ring(medium, "run", "hanger-" + name, "V", "u", u - .02, u + .02, [[.1805, -.0414], [.1805, -.015], [.333, -.015], [.333, .015], [.1805, .015], [.1805, .0414], [.1219, .1], [.0391, .1], [-.0195, .0414], [-.0195, -.0414], [.0391, -.1], [.1219, -.1]], octa(.0805, 0, .0805))

duct(coarse, "bundle", "duct-315-left", "H", -.054, 3, .1581, .5162, .1581, .055)
duct(coarse, "bundle", "duct-315-middle", "D", 0, 3.054, .1581, .2, .1581, .055)
duct(coarse, "bundle", "duct-315-right", "H", 0, 3, .1581, -.1162, .1581, .055)
duct(coarse, "bundle", "duct-250-left", "L", 0, 3, .4015, .3581, .1255, .055)
duct(coarse, "bundle", "duct-250-right", "L", 0, 3, .4015, .0419, .1255, .055)
duct(coarse, "bundle", "duct-160-apex", "O", 0, 3, .5348, .2, .0805, .045)
duct(coarse, "run", "run-duct", "O", 0, 3, .0805, 0, .0805, .045)
duct(coarse, "bundle", "tee", "C", 3, 3.3, .4015, .3581, .1305, .065)
ring(coarse, "bundle", "tee-branch", "C", "v", .5, .6165, octa(3.13, .3581, .085), octa(3.13, .3581, .045))
strap(coarse, "strap-a", .86, .94, .032)
strap(coarse, "strap-b", 2.06, 2.14, .032)
elbow(coarse, "C", [(0, .0805), (-.107, .0805), (-.173, .1465), (-.173, .2935)], .0825, .035)
blades(coarse, "bundle", "seam-250-side", "H", "e", [.15, 1.1, 1.6, 2.3], .06, .03, .3495, .4535, (-.0936, -.0836))
blades(coarse, "bundle", "seam-250-left-top", "H", "p", [.25, 1.1, 1.6, 2.35], .06, .03, .3061, .4101, (.527, .537))
for name, u in (("a", .6), ("b", 2.4)):
    ring(coarse, "run", "hanger-" + name, "V", "u", u - .0275, u + .0275, [[.186, -.0437], [.186, -.025], [.333, -.025], [.333, .025], [.186, .025], [.186, .0437], [.1242, .1055], [.0368, .1055], [-.025, .0437], [-.025, -.0437], [.0368, -.1055], [.1242, -.1055]], octa(.0805, 0, .0805))
elbow(speck, "C", [(0, .0805), (-.107, .0805), (-.173, .1465), (-.173, .2935)], .0805, .05)

for name, tone, low, high in (("a", "H", 0, .04), ("b", "L", -.08, -.04)):
    ring(medium, "frame-" + name, "frame-" + name, tone + TIMBER, "v", low, high, [[.03, -.26], [2.563, -.26], [2.593, -.23], [2.593, .23], [2.563, .26], [.03, .26], [0, .23], [0, -.23]], [[.12, -.18], [2.473, -.18], [2.513, -.14], [2.513, .14], [2.473, .18], [.12, .18], [.08, .14], [.08, -.14]])
    ring(coarse, "frame-" + name, "frame-" + name, tone + TIMBER, "v", low, high, [[.05, -.26], [2.543, -.26], [2.593, -.21], [2.593, .21], [2.543, .26], [.05, .26], [0, .21], [0, -.21]], [[.15, -.17], [2.443, -.17], [2.503, -.11], [2.503, .11], [2.443, .17], [.15, .17], [.09, .11], [.09, -.11]])
for name, tone, low, high in (("a", "H", 0, .075), ("b", "L", -.15, -.075)):
    ring(speck, "frame-" + name, "frame-" + name, tone + TIMBER, "v", low, high, [[.08, -.26], [2.513, -.26], [2.593, -.18], [2.593, .18], [2.513, .26], [.08, .26], [0, .18], [0, -.18]], [[.18, -.15], [2.413, -.15], [2.483, -.08], [2.483, .08], [2.413, .15], [.18, .15], [.11, .08], [.11, -.08]])

s.finish(
    ["A used lot of spiral ducts as a stack of light barrels: six octagonal navy and holo pipes, open from end to end, lie three, two and one in two magenta straps; the plugged-in tee and the mitred bend of the lone run glow cyan.",
     "Ein gebrauchter Posten Wickelfalzrohre als Stapel von Lichtläufen: sechs achteckige Rohre in Marineblau und Holo, von Ende zu Ende offen, liegen zu dritt, zu zweit und einzeln in zwei magentafarbenen Bändern; das eingesteckte T-Stück und der Segmentbogen des einzelnen Strangs leuchten zyanblau.",
     "Octagons of 0.316, 0.251 and 0.161 m across flats and 3.00 m long nest shoulder on shoulder, so the upper rows sit 8 and 9 mm higher than round pipes would; run, frames and truck keep the places and heights of the rig.",
     "Achtecke von 0,316, 0,251 und 0,161 m Schlüsselweite und 3,00 m Länge liegen Schulter an Schulter, darum sitzen die oberen Lagen 8 und 9 mm höher als runde Rohre; Strang, Rahmen und Stapler behalten Lage und Höhe des Gerüsts."],
    [["Each pipe is a lit upper and a dark lower half shell of 14 to 16 mm with a holo lip round its mouth, cyan on the apex pipe; the lock seam is a row of slanting blades on the flanks and crowns; the two dents are dark pressed-in shoulders; tape remnants with torn edges, three pale blooms of white rust; chocks cut at 45 degrees to the flanks of the octagons; the cut hanger rods are cyan.",
      "Jedes Rohr ist eine helle obere und eine dunkle untere Halbschale von 14 bis 16 mm mit einer Holo-Lippe um die Mündung, zyanblau am Scheitelrohr; der Falz ist eine Reihe schräger Klingen auf Flanken und Scheiteln; die zwei Beulen sind dunkle, eingedrückte Schultern; Dichtbandreste mit gerissenen Rändern, drei helle Flecken Weissrost; Keile unter 45 Grad an die Flanken der Achtecke geschnitten; die gekappten Gewindestangen sind zyanblau.",
      "Most turns of the lock seam, the stop beads of sleeves and bend, crank and rope of the winch, plank joints of the frames except at the head.",
      "Die meisten Windungen des Falzes, die Anschlagsicken von Muffen und Bogen, Kurbel und Seil der Winde, die Bohlenstösse der Rahmen ausser am Kopf."],
     ["Each pipe one open ring with a wall of 32 to 37 mm in one swatch; both dents as dark lengths; blades 35 mm wide; bearer and chocks one toothed profile; clamp and rod one plate; each frame one octagonal ring.",
      "Jedes Rohr ein offener Ring mit 32 bis 37 mm Wand in einem Farbton; beide Beulen als dunkle Längen; Klingen 35 mm breit; Unterleger und Keile ein gezahntes Profil; Schelle und Stange eine Platte; jeder Rahmen ein achteckiger Ring.",
      "Lips, collars, white rust, two of the three tape remnants, the seam on the apex pipe, the lower tie of the truck.",
      "Lippen, Bunde, Weissrost, zwei der drei Dichtbandreste, der Falz auf dem Scheitelrohr, die untere Traverse des Staplers."],
     ["Six open pipes with walls of 45 to 55 mm, the sleeves merged into their pipes; tee, bend and two straps of 80 mm; one flank and one crown carry four wide blades; carriage and tines two plates.",
      "Sechs offene Rohre mit Wänden von 45 bis 55 mm, die Muffen mit ihren Rohren verschmolzen; T-Stück, Bogen und zwei Bänder von 80 mm; eine Flanke und ein Scheitel tragen vier breite Klingen; Hubschlitten und Zinken zwei Platten.",
      "Dents, tape, wheels, the outer chock of the run, the dark floors in branch and bend.",
      "Beulen, Dichtband, Räder, der äussere Keil des Strangs, die dunklen Böden in Abzweig und Bogen."],
     ["The pyramid is three stepped bars, navy, light navy and holo, held by two magenta bands of 120 mm; tee and bend are its cyan ends; the hangers are wedges, truck and frames are portals of 90 to 110 mm bars.",
      "Die Pyramide besteht aus drei gestuften Balken in Marineblau, hellem Marineblau und Holo, gehalten von zwei magentafarbenen Bändern von 120 mm; T-Stück und Bogen sind ihre zyanblauen Enden; die Aufhänger sind Keile, Stapler und Rahmen sind Portale aus Balken von 90 bis 110 mm.",
      "The bores of the pyramid, whose walls would touch at this scale, seam blades, chocks, sleeves, the ground legs of the truck.",
      "Die Bohrungen der Pyramide, deren Wände sich in diesem Massstab berühren würden, Falzklingen, Keile, Muffen, die Radarme des Staplers."]])
fine_lines(s, {50: 0.1, 100: 0.08, 200: 0.06, 500: 0.04}, {50: 0.1, 100: 0.1, 200: 0.08, 500: 0.06})
paint_order(s)
