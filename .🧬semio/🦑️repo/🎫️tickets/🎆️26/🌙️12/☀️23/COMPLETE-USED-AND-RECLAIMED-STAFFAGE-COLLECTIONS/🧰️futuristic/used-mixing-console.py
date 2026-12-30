"""🎚️ A second-hand live desk on show in its open flight case: a navy octagonal tray with pale rims, the wedge of the desk rising out of black foam with a jagged row of cyan fader caps, the lid leaning back behind it with chamfered foam pads.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from math import atan2, cos, hypot, pi, sin, tan
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from bench_c import r4
from fine_lines import fine_lines
from paint_order import paint_order

T = tan(pi / 8)
s = Plant("used-mixing-console", "case-laminate", "knob-abs", "🔌️appliances")
s.cut("""
slab case foot-rear-r D@rubber|0 .012 -.402 -.449 -.389 -.462 -.371 -.462 -.358 -.449 -.358 -.431 -.371 -.418 -.389 -.418 -.402 -.431|-|-|-
slab case foot-rear-l D@rubber|0 .012 -.402 .431 -.389 .418 -.371 .418 -.358 .431 -.358 .449 -.371 .462 -.389 .462 -.402 .449|-|-|-
slab case foot-front-r D@rubber|0 .012 .358 -.449 .371 -.462 .389 -.462 .402 -.449 .402 -.431 .389 -.418 .371 -.418 .358 -.431|-|-|-
slab case foot-front-l D@rubber|0 .012 .358 .431 .371 .418 .389 .418 .402 .431 .402 .449 .389 .462 .371 .462 .358 .449|-|-|-
slab case plinth D@pe-foam|.032 .062 -.17 -.47 .44 -.47 .452 -.458 .452 .458 .44 .47 -.17 .47|.03 .062 -.17 -.505 .39 -.505 .445 -.45 .445 .45 .39 .505 -.17 .505|.04 .075 -.17 -.49 .36 -.49 .43 -.42 .43 .42 .36 .49 -.17 .49|-
slab case foam-end-r D@pe-foam|.032 .132 -.178 -.512 .4175 -.512 .4495 -.48 -.178 -.48|.062 .125 -.17 -.505 .39 -.505 .415 -.48 -.17 -.48|-|-
slab case foam-end-l D@pe-foam|.032 .132 -.178 .512 .4175 .512 .4495 .48 -.178 .48|.062 .125 -.17 .505 .39 .505 .415 .48 -.17 .48|-|-
sail case hinge-r L@zinc-steel|-.36 -.24 -.482 .137 -.475 .13 -.465 .13 -.458 .137 -.458 .147 -.465 .154 -.475 .154 -.482 .147|-|-|-
sail case hinge-l L@zinc-steel|.24 .36 -.482 .137 -.475 .13 -.465 .13 -.458 .137 -.458 .147 -.465 .154 -.475 .154 -.482 .147|-|-|-
cross case latch-front-r C@zinc-steel|.47 .479 .06 -.335 .075 -.35 .142 -.35 .142 -.25 .075 -.25 .06 -.265|.47 .49 .045 -.335 .065 -.355 .142 -.355 .142 -.245 .065 -.245 .045 -.265|.47 .5 .03 -.34 .06 -.37 .142 -.37 .142 -.23 .06 -.23 .03 -.26|-
cross case latch-front-l L@zinc-steel|.47 .479 .06 .265 .075 .25 .142 .25 .142 .35 .075 .35 .06 .335|.47 .49 .045 .265 .065 .245 .142 .245 .142 .355 .065 .355 .045 .335|.47 .5 .03 .26 .06 .23 .142 .23 .142 .37 .06 .37 .03 .34|-
cross lid catch-front-r C@zinc-steel|.94 .949 0 -.35 .02 -.35 .03 -.34 .03 -.26 .02 -.25 0 -.25|.94 .96 0 -.355 .025 -.355 .04 -.34 .04 -.26 .025 -.245 0 -.245|-|-
cross lid catch-front-l L@zinc-steel|.94 .949 0 .25 .02 .25 .03 .26 .03 .34 .02 .35 0 .35|.94 .96 0 .245 .025 .245 .04 .26 .04 .34 .025 .355 0 .355|-|-
facet case latch-end-r L@zinc-steel|-.539 -.53 .265 .06 .335 .06 .35 .075 .35 .142 .25 .142 .25 .075|-|-|-
facet case latch-end-l L@zinc-steel|.53 .539 .265 .06 .335 .06 .35 .075 .35 .142 .25 .142 .25 .075|-|-|-
facet lid catch-end-r L@zinc-steel|-.539 -.53 .72 0 .82 0 .82 .02 .81 .03 .73 .03 .72 .02|-|-|-
facet lid catch-end-l L@zinc-steel|.53 .539 .72 0 .82 0 .82 .02 .81 .03 .73 .03 .72 .02|-|-|-
facet case handle-r D@zinc-steel|-.538 -.53 -.065 .032 .065 .032 .08 .047 .08 .102 .065 .117 -.065 .117 -.08 .102 -.08 .047|-.544 -.53 -.07 .02 .07 .02 .095 .045 .095 .09 .07 .115 -.07 .115 -.095 .09 -.095 .045|-.55 -.53 -.08 .02 .08 .02 .12 .06 .12 .09 .08 .13 -.08 .13 -.12 .09 -.12 .06|-
facet case handle-l D@zinc-steel|.53 .538 -.065 .032 .065 .032 .08 .047 .08 .102 .065 .117 -.065 .117 -.08 .102 -.08 .047|.53 .544 -.07 .02 .07 .02 .095 .045 .095 .09 .07 .115 -.07 .115 -.095 .09 -.095 .045|.53 .55 -.08 .02 .08 .02 .12 .06 .12 .09 .08 .13 -.08 .13 -.12 .09 -.12 .06|-
facet case grip-r O@zinc-steel|-.543 -.538 -.05 .066 .05 .066 .05 .084 -.05 .084|-.556 -.544 -.055 .055 .055 .055 .055 .085 -.055 .085|-|-
facet case grip-l O@zinc-steel|.538 .543 -.05 .066 .05 .066 .05 .084 -.05 .084|.544 .556 -.055 .055 .055 .055 .055 .085 -.055 .085|-|-
cross case torn-tape O@tape|.47 .473 .07 -.12 .1 -.12 .1 .075 .092 .1 .085 .08 .077 .095 .07 .07|-|-|-
cross case dent D|.47 .474 .012 .11 .012 .21 .03 .195 .048 .16 .03 .125|-|-|-
facet lid ghost-label O@tape|-.534 -.53 .46 .045 .64 .045 .66 .065 .66 .11 .48 .11 .46 .09|-.55 -.53 .43 .04 .65 .04 .68 .07 .68 .115 .46 .115 .43 .085|-|-
slab lid foam D@pe-foam|.118 .13 .018 -.4775 .0525 -.512 .8875 -.512 .922 -.4775 .922 .4775 .8875 .512 .0525 .512 .018 .4775|.113 .125 .025 -.46 .07 -.505 .87 -.505 .915 -.46 .915 .46 .87 .505 .07 .505 .025 .46|.112 .125 .04 -.434 .096 -.49 .844 -.49 .9 -.434 .9 .434 .844 .49 .096 .49 .04 .434|.1 .115 .07 -.401 .129 -.46 .811 -.46 .87 -.401 .87 .401 .811 .46 .129 .46 .07 .401
slab lid pad-low-r H@pe-foam|.111 .118 .045 -.46 .075 -.49 .425 -.49 .455 -.46 .455 -.195 .435 -.175 .065 -.175 .045 -.195|.105 .113 .06 -.43 .11 -.48 .4 -.48 .45 -.43 .45 -.21 .41 -.17 .1 -.17 .06 -.21|.1 .112 .08 -.38 .15 -.45 .79 -.45 .86 -.38 .86 -.09 .8 -.03 .14 -.03 .08 -.09|.085 .1 .13 -.31 .23 -.41 .71 -.41 .81 -.31 .81 .31 .71 .41 .23 .41 .13 .31
slab lid pad-low-m H@pe-foam|.111 .118 .045 -.135 .065 -.155 .435 -.155 .455 -.135 .455 .135 .435 .155 .065 .155 .045 .135|.105 .113 .06 -.09 .1 -.13 .41 -.13 .45 -.09 .45 .09 .41 .13 .1 .13 .06 .09|-|-
slab lid pad-low-l H@pe-foam|.111 .118 .045 .195 .065 .175 .435 .175 .455 .195 .455 .46 .425 .49 .075 .49 .045 .46|.105 .113 .06 .21 .1 .17 .41 .17 .45 .21 .45 .43 .4 .48 .11 .48 .06 .43|.1 .112 .08 .09 .14 .03 .8 .03 .86 .09 .86 .38 .79 .45 .15 .45 .08 .38|-
slab lid pad-high-r H@pe-foam|.111 .118 .485 -.46 .515 -.49 .865 -.49 .895 -.46 .895 -.195 .875 -.175 .505 -.175 .485 -.195|.105 .113 .49 -.43 .54 -.48 .83 -.48 .88 -.43 .88 -.21 .84 -.17 .53 -.17 .49 -.21|-|-
slab lid pad-high-m H@pe-foam|.111 .118 .485 -.135 .505 -.155 .875 -.155 .895 -.135 .895 .135 .875 .155 .505 .155 .485 .135|.105 .113 .49 -.09 .53 -.13 .84 -.13 .88 -.09 .88 .09 .84 .13 .53 .13 .49 .09|-|-
slab lid pad-high-l H@pe-foam|.111 .118 .485 .195 .505 .175 .875 .175 .895 .195 .895 .46 .865 .49 .515 .49 .485 .46|.105 .113 .49 .21 .53 .17 .84 .17 .88 .21 .88 .43 .83 .48 .54 .48 .49 .43|-|-
slab lid pocket O@tape|.107 .111 .16 -.115 .36 -.115 .36 .095 .34 .115 .16 .115|.099 .105 .17 -.1 .37 -.1 .37 .06 .33 .1 .17 .1|-|-
sail console chassis H@panel-steel|-.45 .45 -.17 .062 .45 .062 .45 .118 .405 .118 .4 .137 -.155 .2246 -.17 .205|-.45 .45 -.17 .062 .445 .062 .445 .11 .41 .11 .4 .137 -.145 .223 -.17 .195|-.48 .48 -.17 .075 .43 .075 .43 .1 .4 .13 -.13 .213 -.17 .175|-.45 .45 -.17 .04 .4 .04 .4 .13 -.1 .205 -.17 .15
sail console cheek-r L@cheek-abs|-.48 -.45 -.17 .062 .45 .062 .45 .125 .43 .146 .38 .152 -.135 .238 -.17 .21|-.48 -.45 -.17 .062 .445 .062 .445 .125 .42 .147 .38 .154 -.12 .238 -.17 .195|-|-
sail console cheek-l L@cheek-abs|.45 .48 -.17 .062 .45 .062 .45 .125 .43 .146 .38 .152 -.135 .238 -.17 .21|.45 .48 -.17 .062 .445 .062 .445 .125 .42 .147 .38 .154 -.12 .238 -.17 .195|-|-
sail console cheek-light-r C@cheek-abs|-.485 -.48 -.13 .213 .29 .147 .3 .158 -.12 .224|-.492 -.48 -.12 .2 .23 .146 .25 .164 -.1 .22|-.52 -.48 -.13 .153 .2 .153 .11 .176 -.1 .209 -.13 .185|-
sail console cheek-light-l C@cheek-abs|.48 .485 -.13 .213 .29 .147 .3 .158 -.12 .224|.48 .492 -.12 .2 .23 .146 .25 .164 -.1 .22|.48 .52 -.13 .153 .2 .153 .11 .176 -.1 .209 -.13 .185|-
sail console armrest V@armrest-vinyl|-.45 .45 .405 .118 .45 .118 .45 .13 .44 .14 .412 .14 .405 .134|-.45 .45 .405 .11 .445 .11 .445 .135 .43 .147 .405 .147|-.44 .44 .37 .1 .43 .1 .43 .13 .405 .155 .37 .155|-
sail console armrest-worn O@armrest-vinyl|.04 .2 .414 .14 .438 .14 .438 .143 .414 .143|-|-|-
sail psu supply L@psu-steel|-.49 -.18 -.435 .032 -.222 .032 -.222 .095 -.237 .11 -.42 .11 -.435 .095|-.475 -.17 -.42 .03 -.21 .03 -.21 .1 -.235 .125 -.395 .125 -.42 .1|-.45 -.12 -.41 .04 -.23 .04 -.23 .1 -.27 .14 -.37 .14 -.41 .1|-.4 -.1 -.39 .04 -.19 .04 -.19 .1 -.23 .14 -.35 .14 -.39 .1
sail psu supply-front O@psu-alu|-.485 -.185 -.222 .036 -.214 .036 -.214 .1 -.222 .1|-|-|-
sail psu supply-light C@psu-alu|-.46 -.26 -.262 .11 -.24 .11 -.24 .114 -.262 .114|-.45 -.2 -.27 .125 -.235 .125 -.235 .134 -.27 .134|-|-
slab psu supply-fan V@psu-steel|.088 .093 .06 -.0125 .0825 -.035 .1175 -.035 .14 -.0125 .14 .0225 .1175 .045 .0825 .045 .06 .0225|-|-|-
slab case link-coil V@cable-rubber|.032 .06 -.215 .09 -.215 .0565 -.2715 0 -.3585 0 -.415 .0565 -.415 .1435 -.3585 .2 -.2715 .2 -.215 .1435 -.215 .11 -.249 .11 -.249 .1273 -.2877 .166 -.3423 .166 -.381 .1273 -.381 .0727 -.3423 .034 -.2877 .034 -.249 .0727 -.249 .09|.03 .065 -.205 .085 -.205 .0544 -.2594 0 -.3506 0 -.41 .0544 -.41 .1456 -.3506 .205 -.2594 .205 -.205 .1456 -.205 .115 -.245 .115 -.245 .127 -.283 .165 -.337 .165 -.375 .127 -.375 .073 -.337 .035 -.283 .035 -.245 .073 -.245 .085|.04 .08 -.2 .08 -.2 .056 -.256 0 -.354 0 -.41 .056 -.41 .154 -.354 .21 -.256 .21 -.2 .154 -.2 .13 -.255 .13 -.281 .155 -.329 .155 -.355 .129 -.355 .081 -.329 .055 -.281 .055 -.255 .08|-
slab case mains-coil D@cable-rubber|.032 .058 -.215 .33 -.215 .2965 -.2715 .24 -.3585 .24 -.415 .2965 -.415 .3835 -.3585 .44 -.2715 .44 -.215 .3835 -.215 .35 -.249 .35 -.249 .3673 -.2877 .406 -.3423 .406 -.381 .3673 -.381 .3127 -.3423 .274 -.2877 .274 -.249 .3127 -.249 .33|.03 .062 -.205 .325 -.205 .2944 -.2594 .24 -.3506 .24 -.41 .2944 -.41 .3856 -.3506 .445 -.2594 .445 -.205 .3856 -.205 .355 -.245 .355 -.245 .367 -.283 .405 -.337 .405 -.375 .367 -.375 .313 -.337 .275 -.283 .275 -.245 .313 -.245 .325|.04 .08 -.2 .33 -.2 .306 -.256 .25 -.354 .25 -.41 .306 -.41 .404 -.354 .46 -.256 .46 -.2 .404 -.2 .38 -.255 .38 -.281 .405 -.329 .405 -.355 .379 -.355 .331 -.329 .305 -.281 .305 -.255 .33|-
slab case mains-plug C@cable-rubber|.032 .056 -.34 .33 -.325 .315 -.305 .315 -.29 .33 -.29 .35 -.305 .365 -.325 .365 -.34 .35|.03 .06 -.35 .325 -.33 .305 -.29 .305 -.27 .325 -.27 .355 -.29 .375 -.33 .375 -.35 .355|-|-
slab case link-lead V@cable-rubber|.032 .046 -.325 -.18 -.305 -.18 -.305 .006 -.325 .006|.03 .055 -.33 -.17 -.3 -.17 -.3 .01 -.33 .01|-|-
slab case link-tail V@cable-rubber|.06 .076 -.24 .09 -.17 .09 -.17 .11 -.24 .11|-|-|-
""")

SLOPE = [((-.17, .227), (.40, .137)), ((-.17, .227), (.40, .137)), ((-.17, .2193), (.40, .13)), ((-.17, .2155), (.40, .13))]


def on_slope(index, along, proud):
    """📐 The point `along` metres down the control surface of a scale and `proud` metres above it."""
    (ax, ay), (bx, by) = SLOPE[index]
    run = hypot(bx - ax, by - ay)
    dx, dy = (bx - ax) / run, (by - ay) / run
    return ax + dx * along - dy * proud, ay + dy * along + dx * proud


def block(index, bone, name, swatch, material, s0, s1, n0, n1, z0, z1, views="fp"):
    """🔲 A plate or cap that lies on the control surface."""
    sheet, lateral = s.sheets[index], s.fig.frames[bone]["o"][2]
    side = [on_slope(index, *p) for p in ((s0, n0), (s1, n0), (s1, n1), (s0, n1))]
    sheet.plate(bone, name, swatch, s.fig.sag(bone, side), z0 - lateral, z1 - lateral, role="body", mat=material, views=views)


def knobs(index, name, swatch, down, radius, neck, n0, n1, centres):
    """📿 A row of octagonal knobs on one spine, cut in the plane of the control surface; a longer stretch of bare spine is a missing knob."""
    sheet, bone = s.sheets[index], "console"
    ox, oy, oz = s.fig.frames[bone]["o"]
    edge = [p for c in centres for p in ((neck, c - radius), (radius * T, c - radius), (radius, c - radius * T), (radius, c + radius * T), (radius * T, c + radius), (neck, c + radius))]
    outline = [(down - a, z) for a, z in edge] + [(down + a, z) for a, z in reversed(edge)]
    (ax, ay), (bx, by) = SLOPE[index]
    half = atan2(by - ay, bx - ax) / 2
    sheet._solid(bone, name, swatch, "knob-abs", "body", {"kind": "extrude", "plane": "zx", "profile": [[r4(z - oz), r4(a)] for a, z in outline], "from": n0, "to": n1, "transform": {"translation": [r4(ax - ox), r4(ay - oy), 0], "rotation": [0, 0, round(sin(half), 6), round(cos(half), 6)]}})
    corners = [[on_slope(index, a, n)[0] - ox, on_slope(index, a, n)[1] - oy, z - oz] for a, z in outline for n in (n0, n1)]
    order = sheet._order(bone, corners, 0)
    spans = [(r4(min(c[i] for c in corners)), r4(max(c[i] for c in corners))) for i in range(3)]
    (u0, u1), (v0, v1), (w0, w1) = spans
    sheet._shape(bone, name, swatch, "body", order, {"kind": "poly", "points": [[r4(on_slope(index, a, n1)[0] - ox), r4(z - oz)] for a, z in outline], "closed": True, "solid": {"kind": "extruded", "sweep": "v", "z0": v0, "z1": v1}}, "p")
    sheet._shape(bone, name, swatch, "body", order, {"kind": "poly", "points": [[v0, w0], [v0, w1], [v1, w1], [v1, w0]], "closed": True, "solid": {"kind": "extruded", "sweep": "u", "z0": u0, "z1": u1}}, "f")


def shell(index, bone, name, swatch, material, rear, front, half, cut, wall, low, high):
    """🧰 The four walls of an octagonal tray as a rear and a front bracket, mitred at the 45° corners."""
    k, middle = wall * T, (rear + front) / 2
    for part, end, inward in (("rear", rear, 1), ("front", front, -1)):
        arm = [(middle, half), (end + inward * cut, half), (end, half - cut)]
        inner = [(end + inward * wall, half - cut - k), (end + inward * (cut + k), half - wall), (middle, half - wall)]
        outline = [(x, -z) for x, z in arm] + [(x, z) for x, z in reversed(arm)] + [(x, z) for x, z in reversed(inner)] + [(x, -z) for x, z in inner]
        s.sheets[index].slab(bone, f"{name}-{part}", swatch, outline, low, high, role="body", mat=material)


def octagon(index, bone, name, swatch, material, rear, front, half, cut, low, high):
    """🛑 A plate with four 45° corners."""
    outline = [(rear, -half + cut), (rear + cut, -half), (front - cut, -half), (front, -half + cut), (front, half - cut), (front - cut, half), (rear + cut, half), (rear, half - cut)]
    s.sheets[index].slab(bone, name, swatch, outline, low, high, role="body", mat=material)


def corner(index, bone, name, swatch, material, end, inward, side, half, cut, leg, proud, low, high):
    """📐 A steel corner blade that wraps the 45° corner of tray or lid from outside."""
    k = proud * T
    outline = [(-proud, leg), (-proud, cut - k), (cut - k, -proud), (leg, -proud), (leg, .006), (.006, leg)]
    s.sheets[index].slab(bone, name, swatch, [(end + inward * a, side * (half - b)) for a, b in outline], low, high, role="body", mat=material)


octagon(0, "case", "floor", "hull", "case-laminate", -.452, .452, .512, .0345, .012, .032)
shell(0, "case", "wall", "hull", "case-laminate", -.47, .47, .53, .045, .018, .012, .122)
shell(0, "case", "rim", "hull-lift", "aluminium", -.47, .47, .53, .045, .018, .122, .142)
octagon(0, "lid", "lid-top", "hull", "case-laminate", 0, .94, .53, .045, .13, .15)
shell(0, "lid", "lid-wall", "hull", "case-laminate", 0, .94, .53, .045, .018, .02, .13)
shell(0, "lid", "lid-rim", "hull-lift", "aluminium", 0, .94, .53, .045, .018, 0, .02)

octagon(1, "case", "floor", "hull", "case-laminate", -.445, .445, .505, .045, 0, .03)
shell(1, "case", "wall", "hull", "case-laminate", -.47, .47, .53, .06, .025, 0, .114)
shell(1, "case", "rim", "hull-lift", "aluminium", -.47, .47, .53, .06, .025, .114, .142)
octagon(1, "lid", "lid-top", "hull", "case-laminate", 0, .94, .53, .06, .125, .15)
shell(1, "lid", "lid-wall", "hull", "case-laminate", 0, .94, .53, .06, .025, .028, .125)
shell(1, "lid", "lid-rim", "hull-lift", "aluminium", 0, .94, .53, .06, .025, 0, .028)

octagon(2, "case", "floor", "hull-deep", "case-laminate", -.43, .43, .49, .056, 0, .04)
shell(2, "case", "wall", "hull", "case-laminate", -.47, .47, .53, .08, .04, 0, .142)
octagon(2, "lid", "lid-top", "hull", "case-laminate", 0, .94, .53, .08, .125, .15)
shell(2, "lid", "lid-wall", "hull-lift", "aluminium", 0, .94, .53, .08, .04, 0, .125)

octagon(3, "case", "floor", "hull-deep", "case-laminate", -.4, .4, .46, .059, 0, .04)
shell(3, "case", "wall", "hull", "case-laminate", -.47, .47, .53, .1, .07, 0, .142)
octagon(3, "lid", "lid-top", "hull", "case-laminate", 0, .94, .53, .1, .115, .15)
shell(3, "lid", "lid-wall", "hull-lift", "aluminium", 0, .94, .53, .1, .07, 0, .115)

for index, cut, leg, proud, tray, lid in ((0, .045, .065, .005, (.007, .062), (.098, .155)), (1, .06, .09, .01, (0, .075), (.085, .158))):
    for tag, side in (("r", -1), ("l", 1)):
        corner(index, "case", f"corner-rear-{tag}", "holo", "zinc-steel", -.47, 1, side, .53, cut, leg, proud, *tray)
        corner(index, "case", f"corner-front-{tag}", "holo", "zinc-steel", .47, -1, side, .53, cut, leg, proud, *tray)
        corner(index, "lid", f"lid-corner-rear-{tag}", "holo", "zinc-steel", 0, 1, side, .53, cut, leg, proud, *lid)
    corner(index, "lid", "lid-corner-front-l", "holo", "zinc-steel", .94, -1, 1, .53, cut, leg, proud, *lid)
corner(0, "lid", "lid-corner-lost", "hull-deep", "case-laminate", .94, -1, -1, .53, .045, .055, .001, .11, .15)

for bank, z in enumerate((-.445, -.355, -.265, -.175, -.085, .005, .095, .185)):
    block(0, "console", f"bank-{bank + 1}", "hull-lift", "panel-steel", .014, .405, 0, .004, z, z + .08)
ROWS = [(.035, "holo"), (.075, "hull-deep"), (.108, "hull-deep"), (.141, "hull-deep"), (.174, "hull-deep"), (.215, "holo"), (.248, "holo"), (.281, "holo"), (.314, "holo"), (.360, "hull-deep")]
CHANNELS = [-.435, -.405, -.375, -.345, -.315, -.285, -.255, -.225, -.195, -.165, -.135, -.105, -.075, -.045, -.015, .015, .045, .075, .105, .135, .165, .195, .225, .255]
for row, (down, swatch) in enumerate(ROWS):
    knobs(0, f"knobs-{row + 1}", swatch, down, .0095, .003, .004, .016, [z for z in CHANNELS if (row, z) != (7, .105)])
block(0, "console", "fader-field", "hull-deep", "panel-steel", .418, .549, 0, .003, -.445, .265)
FADERS = [.462, .474, .447, .492, .470, .505, None, .466, .444, .458, .482, .464, .531, .496, .472, .531, .452, .486, .531, .531, .478, .466, .531, .531]
for channel, (down, z) in enumerate(zip(FADERS, CHANNELS)):
    if down is None:
        block(0, "console", "fader-stem", "hull-lift", "zinc-steel", .527, .537, .003, .01, z - .005, z + .005)
    else:
        fresh = channel == 14
        block(0, "console", f"fader-{channel + 1}", "holo" if fresh else "cyan", "knob-abs", down - .014, down + .014, .003, .014, z - .0095, z + .0095)
block(0, "console", "scribble", "holo", "tape", .554, .573, 0, .002, -.445, .148)
block(0, "console", "master-plate", "visor", "panel-steel", .014, .549, 0, .003, .275, .445)
for row, down in enumerate((.05, .1, .15)):
    knobs(0, f"master-knobs-{row + 1}", "hull-deep", down, .0095, .003, .003, .015, [.295, .321, .347, .373, .399, .425])
knobs(0, "master-dials", "holo", .24, .024, .005, .003, .02, [.32, .4])
block(0, "console", "group-field", "hull-deep", "panel-steel", .418, .54, .003, .005, .281, .439)
for group, (down, z) in enumerate(((.468, .295), (.468, .321), (.484, .347), (.526, .373))):
    block(0, "console", f"group-{group + 1}", "cyan", "knob-abs", down - .013, down + .013, .005, .015, z - .009, z + .009)
block(0, "master-faders", "master-caps", "magenta", "knob-abs", .52, .55, .005, .017, .393, .431)

for bank, z in enumerate((-.445, -.265, -.085, .095)):
    block(1, "console", f"bank-{bank + 1}", "hull-lift", "panel-steel", .02, .4, 0, .006, z, z + .16)
PAIRS = [-.415, -.355, -.295, -.235, -.175, -.115, -.055, .005, .065, .125, .185, .245]
for row, (down, swatch) in enumerate(((.055, "holo"), (.145, "hull-deep"), (.245, "holo"), (.345, "hull-deep"))):
    knobs(1, f"knobs-{row + 1}", swatch, down, .0195, .006, .006, .018, [z for z in PAIRS if (row, z) != (2, .125)])
block(1, "console", "fader-field", "hull-deep", "panel-steel", .412, .566, 0, .006, -.445, .27)
for pair, (down, z) in enumerate(zip((.462, .5, .445, None, .455, .49, .53, .475, .515, .455, .5, .53), PAIRS)):
    if down is not None:
        block(1, "console", f"fader-{pair + 1}", "holo" if pair == 7 else "cyan", "knob-abs", down - .021, down + .021, .006, .02, z - .018, z + .018)
block(1, "console", "master-plate", "visor", "panel-steel", .02, .566, 0, .006, .29, .445)
knobs(1, "master-knobs", "hull-deep", .09, .0195, .006, .006, .018, [.32, .3675, .415])
knobs(1, "master-dials", "holo", .22, .033, .008, .006, .02, [.33, .405])
block(1, "console", "group-caps", "cyan", "knob-abs", .45, .492, .006, .02, .302, .362)
block(1, "master-faders", "master-caps", "magenta", "knob-abs", .505, .55, .006, .022, .382, .435)

block(2, "console", "channel-plate", "hull-lift", "panel-steel", .05, .35, 0, .012, -.44, .235)
block(2, "console", "master-plate", "visor", "panel-steel", .05, .35, 0, .012, .275, .44)
SIXES = [-.38, -.27, -.16, -.05, .06, .17]
for row, (down, swatch) in enumerate(((.125, "hull-deep"), (.265, "holo"))):
    knobs(2, f"knobs-{row + 1}", swatch, down, .038, .013, .012, .026, SIXES)
knobs(2, "master-dial", "hull-deep", .19, .05, .01, .012, .026, [.3575])
for six, (down, z) in enumerate(zip((.42, .47, .4, .49, .43, .48), SIXES)):
    block(2, "console", f"fader-{six + 1}", "cyan", "knob-abs", down - .035, down + .035, 0, .03, z - .036, z + .036)
block(2, "console", "master-cap", "magenta", "knob-abs", .425, .505, 0, .03, .315, .4)

block(3, "console", "knob-band", "hull-lift", "knob-abs", .09, .28, 0, .025, -.45, .45)
block(3, "console", "fader-band", "cyan", "knob-abs", .33, .48, 0, .055, -.45, .45, "efp")

s.finish(
    ["A used 24-channel live desk on show in its open flight case: an octagonal navy tray with pale rims, the wedge of the desk rising out of black foam with rows of octagonal knobs and a jagged line of cyan fader caps, the magenta masters at its end, and the lid leaning back at 100 degrees with chamfered foam pads.",
     "Ein gebrauchtes 24-Kanal-Livepult, ausgestellt im offenen Flightcase: eine achteckige marineblaue Wanne mit hellen Profilrändern, der Keil des Pults aus schwarzem Schaumstoff aufsteigend mit Reihen achteckiger Knöpfe und einer gezackten Linie zyanblauer Faderkappen, die Summenfader in Magenta an seinem Ende, und der um 100 Grad zurückgelehnte Deckel mit gefasten Schaumstoffpolstern.",
     "Case 0.94 m by 1.06 m, tray 142 mm and lid 150 mm deep, all corners cut at 45 degrees; desk 0.62 m deep and 0.96 m long, 165 mm high at the rear and 75 mm in front; the lid turns about its rear edge and shuts over the desk, the master caps slide up the panel.",
     "Case 0,94 m mal 1,06 m, Wanne 142 mm und Deckel 150 mm tief, alle Ecken unter 45 Grad geschnitten; Pult 0,62 m tief und 0,96 m lang, hinten 165 mm und vorn 75 mm hoch; der Deckel dreht um seine Hinterkante und schließt über dem Pult, die Summenkappen gleiten die Platte hinauf."],
    [["Tray and lid as hollow octagonal shells of 18 mm with a pale closing rim and holo corner blades, the lost blade of the lid as a dark scar; one front latch cyan for the replaced one, the old one pale; dent as a dark facet, torn tape and label as holo plates. Desk as a wedge between two paler cheeks, each with a cyan edge light; eight raised channel banks with ten rows of octagonal knobs, one knob missing on its spine; a cyan cap per channel at its own height, one bare stem, one holo replacement cap, torn scribble strip; master plate in visor with three knob rows, two dials, four group caps and the magenta master caps on their own bone. Rear compartment with supply, fan octagon and status light, two open octagonal cable rings, link lead and cyan plug.",
      "Wanne und Deckel als hohle achteckige Schalen von 18 mm mit hellem Schließrand und Eckklingen in Holo, die verlorene Klinge des Deckels als dunkle Narbe; ein vorderer Verschluss zyanblau für den ersetzten, der alte hell; Delle als dunkle Facette, abgerissenes Klebeband und Etikett als Holo-Platten. Pult als Keil zwischen zwei helleren Wangen mit je einem zyanblauen Kantenlicht; acht erhabene Kanalbänke mit zehn Reihen achteckiger Knöpfe, ein Knopf fehlt auf seinem Steg; je Kanal eine zyanblaue Kappe auf eigener Höhe, ein blanker Schaft, eine Ersatzkappe in Holo, abgerissener Beschriftungsstreifen; Summenplatte im Visierton mit drei Knopfreihen, zwei großen Reglern, vier Gruppenkappen und den Summenkappen in Magenta an ihrem eigenen Knochen. Hinteres Fach mit Netzteil, Lüfterachteck und Statuslicht, zwei offenen achteckigen Kabelringen, Verbindungsleitung und zyanblauem Stecker.",
      "Mute buttons, fader slots and worn tracks, scratches, screws, connectors on the rear panel, lid stays.",
      "Mute-Tasten, Faderschlitze und abgegriffene Bahnen, Kratzer, Schrauben, Buchsen an der Rückwand, Deckelstützen."],
     ["Shells of 25 mm with rim and corner blades, front latches, handles; six foam pads and the pocket in the lid; desk with cheeks and edge light, four banks, four rows of twelve knobs of 39 mm, eleven caps of 36 by 42 mm for the 24 faders with one gap and one holo cap, master plate with knobs, dials, one group cap and the magenta master cap; supply with a light strip, two cable rings, plug and lead.",
      "Schalen von 25 mm mit Rand und Eckklingen, vordere Verschlüsse, Griffe; sechs Schaumstoffpolster und die Tasche im Deckel; Pult mit Wangen und Kantenlicht, vier Bänke, vier Reihen zu zwölf Knöpfen von 39 mm, elf Kappen von 36 mal 42 mm für die 24 Fader mit einer Lücke und einer Holo-Kappe, Summenplatte mit Knöpfen, Reglern, einer Gruppenkappe und der Summenkappe in Magenta; Netzteil mit Lichtstreifen, zwei Kabelringe, Stecker und Leitung.",
      "Feet, hinges, end latches, dent, torn tape, lost corner scar, scribble strip, worn armrest, fan.",
      "Füße, Scharniere, seitliche Verschlüsse, Delle, abgerissenes Klebeband, Narbe der verlorenen Ecke, Beschriftungsstreifen, blanke Handauflage, Lüfter."],
     ["Shells of 40 mm with the lid walls as one pale frame, two latches, handles, two foam pads; desk as one wedge with armrest and a light on each flank, two plates, two rows of six knobs of 76 mm, six uneven cyan caps, one dial and one magenta cap that stands with the desk; supply and two cable rings.",
      "Schalen von 40 mm mit den Deckelwänden als einem hellen Rahmen, zwei Verschlüsse, Griffe, zwei Schaumstoffpolster; Pult als ein Keil mit Handauflage und einem Licht an jeder Flanke, zwei Platten, zwei Reihen zu sechs Knöpfen von 76 mm, sechs ungleiche zyanblaue Kappen, ein Regler und eine Kappe in Magenta, die fest am Pult steht; Netzteil und zwei Kabelringe.",
      "Rims, corner blades, catches, cheeks, pocket, label, plug and lead, status light, movement of the masters.",
      "Profilränder, Eckklingen, Gegenstücke, Wangen, Tasche, Etikett, Stecker und Leitung, Statuslicht, Bewegung der Summenfader."],
     ["Tray and lid as shells of 70 mm with cut corners, the lid with one foam pad; desk as one wedge with a pale knob band and the fader row as a cyan band of 150 mm across its whole length, the only light; the supply as one box.",
      "Wanne und Deckel als Schalen von 70 mm mit geschnittenen Ecken, der Deckel mit einem Schaumstoffpolster; Pult als ein Keil mit hellem Knopfband und der Faderreihe als zyanblauem Band von 150 mm über die ganze Länge, dem einzigen Licht; das Netzteil als ein Kasten.",
      "Single knobs and caps, master section, cable rings, latches, handles, armrest.",
      "Einzelne Knöpfe und Kappen, Summensektion, Kabelringe, Verschlüsse, Griffe, Handauflage."]])
fine_lines(s, {50: 0.1, 100: 0.08, 200: 0.06, 500: 0.04}, {50: 0.07, 100: 0.07, 200: 0.06, 500: 0.04})
paint_order(s)
