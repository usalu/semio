"""🔊 A second-hand small PA waits in the depot: two navy speaker wedges on tripods with a cyan woofer ring behind each dark grille, the powered mixer on the floor between them, cables coiled at the stand feet.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from math import cos, radians, sin
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from bench_c import r4
from fine_lines import fine_lines
from paint_order import paint_order

s = Plant("used-pa-system", "painted-plywood", "grille-steel", "🔌️appliances")
s.cut("""
sail mixer case H@case-vinyl|-.14 .14 -.24 .02 .24 .02 .24 .27 .21 .3 -.21 .3 -.24 .27|-.14 .14 -.24 0 .24 0 .24 .26 .2 .3 -.2 .3 -.24 .26|-.14 .14 -.24 0 .24 0 .24 .24 .18 .3 -.18 .3 -.24 .24|-.14 .14 -.24 0 .24 0 .24 .2 .14 .3 -.14 .3 -.24 .2
sail mixer skid-left D@rubber|-.12 .12 -.22 0 -.16 0 -.16 .02 -.22 .02|-|-|-
sail mixer skid-right D@rubber|-.12 .12 .16 0 .22 0 .22 .02 .16 .02|-|-|-
sail mixer panel L@panel-steel|-.146 -.14 -.225 .04 .225 .04 .225 .265 .205 .285 -.205 .285 -.225 .265|-.152 -.14 -.22 .04 .22 .04 .22 .25 .19 .28 -.19 .28 -.22 .25|-|-.19 -.14 -.2 .08 .2 .08 .2 .22 -.2 .22
sail mixer channel-1 D@knob-plastic|-.158 -.146 -0.209 .1 -0.191 .1 -0.191 .265 -0.209 .265|-.164 -.152 -.209 .1 -.156 .1 -.156 .26 -.209 .26|-.18 -.14 -.2 .09 .05 .09 .05 .25 -.2 .25|-
sail mixer channel-2 D@knob-plastic|-.158 -.146 -0.174 .1 -0.156 .1 -0.156 .265 -0.174 .265|-|-|-
sail mixer channel-3 D@knob-plastic|-.158 -.146 -0.139 .1 -0.121 .1 -0.121 .265 -0.139 .265|-.164 -.152 -.139 .1 -.086 .1 -.086 .26 -.139 .26|-|-
sail mixer channel-4 D@knob-plastic|-.158 -.146 -0.104 .1 -0.086 .1 -0.086 .265 -0.104 .265|-|-|-
sail mixer channel-5 D@knob-plastic|-.158 -.146 -0.069 .1 -0.051 .1 -0.051 .265 -0.069 .265|-.164 -.152 -.069 .1 -.016 .1 -.016 .26 -.069 .26|-|-
sail mixer channel-6 D@knob-plastic|-.158 -.146 -0.034 .1 -0.016 .1 -0.016 .265 -0.034 .265|-|-|-
sail mixer channel-7 D@knob-plastic|-.158 -.146 0.001 .1 0.019 .1 0.019 .265 0.001 .265|-.164 -.152 .001 .1 .054 .1 .054 .26 .001 .26|-|-
sail mixer channel-8 D@knob-plastic|-.158 -.146 0.036 .1 0.054 .1 0.054 .265 0.036 .265|-|-|-
sail mixer scribble O@gaffer-tape|-.149 -.146 -.215 .06 .06 .06 .06 .085 -.215 .085|-|-|-
sail mixer master M@knob-plastic|-.16 -.146 .095 .09 .155 .09 .165 .1 .165 .125 .155 .135 .095 .135 .085 .125 .085 .1|-.166 -.152 .09 .08 .17 .08 .17 .14 .09 .14|-|-
sail mixer power C@panel-steel|-.156 -.146 .09 .235 .2 .235 .2 .25 .09 .25|-.166 -.152 .08 .22 .2 .22 .2 .25 .08 .25|-.18 -.14 .09 .19 .2 .19 .2 .25 .09 .25|-
sail mixer handle D@handle-rubber|-.015 .015 -.09 .3 -.07 .324 .07 .324 .09 .3|-.02 .02 -.1 .3 -.07 .33 .07 .33 .1 .3|-|-
cross mixer fan V@panel-steel|.48 .486 .24 -.009 .24 .049 .199 .09 .141 .09 .1 .049 .1 -.009 .141 -.05 .199 -.05|.48 .49 .25 -.01 .25 .05 .2 .1 .14 .1 .09 .05 .09 -.01 .14 -.06 .2 -.06|-|-
slab mixer cord D@cable-rubber|0 .016 .4 .14 .42 .14 .42 .318 .752 .388 .752 .383 .8 .383 .8 .423 .752 .423 .752 .408 .4 .334|0 .025 .395 .14 .425 .14 .425 .312 .75 .382 .8 .382 .8 .423 .75 .423 .395 .343|0 .05 .385 .14 .435 .14 .435 .3 .74 .372 .8 .372 .8 .423 .74 .423 .385 .35|0 .075 .37 .14 .445 .14 .445 .29 .73 .348 .8 .348 .8 .423 .73 .423 .37 .366
cross spk-l cap-bottom-l L@corner-plastic|-.008 .03 .18 -.175 .2 -.155 .134 .155 .114 .175 -.114 .175 -.134 .155 -.2 -.155 -.18 -.175|-|-|-
cross spk-l cabinet-l H@painted-plywood|.03 .585 .1725 -.1675 .1925 -.1475 .1265 .1475 .1065 .1675 -.1065 .1675 -.1265 .1475 -.1925 -.1475 -.1725 -.1675|0 .615 .1675 -.1675 .1925 -.1425 .131 .1425 .106 .1675 -.106 .1675 -.131 .1425 -.1925 -.1425 -.1675 -.1675|0 .615 .1925 -.1425 .1345 .1275 .0945 .1675 -.0945 .1675 -.1345 .1275 -.1925 -.1425|0 .615 .19 -.1325 .125 .1675 -.125 .1675 -.19 -.1325
cross spk-l cap-top-l L@corner-plastic|.585 .621 .18 -.175 .2 -.155 .134 .155 .114 .175 -.114 .175 -.134 .155 -.2 -.155 -.18 -.175|-|-|-
cross spk-l grille-l V@grille-steel|.045 .57 -.1725 -.1675 -.14 -.1825 .14 -.1825 .1725 -.1675|.04 .575 -.1725 -.1675 -.15 -.1875 .15 -.1875 .1725 -.1675|0 .615 -.1925 -.1425 -.1525 -.1825 .1525 -.1825 .1925 -.1425|0 .615 -.19 -.1325 -.14 -.1825 .14 -.1825 .19 -.1325
facet spk-l horn-l O@grille-steel|-.1925 -.1825 .4 -.08 .43 -.11 .49 -.11 .52 -.08 .52 .08 .49 .11 .43 .11 .4 .08|-.2075 -.1875 .4 -.08 .43 -.11 .5 -.11 .53 -.08 .53 .08 .5 .11 .43 .11 .4 .08|-|-
facet spk-l dent-l D@grille-steel|-.1875 -.1825 .388 -.1 .36 -.072 .332 -.1 .36 -.128|-.1975 -.1875 .4 -.1 .36 -.06 .32 -.1 .36 -.14|-|-
cross spk-l handle-l-a D@black-steel|.35 .53 .1721 -.07 .1841 -.0675 .1549 .0725 .1429 .07|-|-|-
cross spk-l handle-l-b D@black-steel|.35 .53 -.1721 -.07 -.1841 -.0675 -.1549 .0725 -.1429 .07|-|-|-
facet spk-l jack-plate-l D@black-steel|.1675 .1775 .13 -.035 .145 -.05 .255 -.05 .27 -.035 .27 .035 .255 .05 .145 .05 .13 .035|-|-|-
facet spk-l jack-l C@plug-metal|.1775 .2205 .212 0 .2 .012 .188 0 .2 -.012|-|-|-
cross spk-l tape-l O@gaffer-tape|.621 .623 -.03 -.1375 .07 -.1375 .07 -.0895 -.03 -.0895|-|-|-
facet spk-l woofer-node-l C@grille-steel|-|-|-|-.2325 -.1825 .36 -.045 .36 .045 .295 .11 .205 .11 .14 .045 .14 -.045 .205 -.11 .295 -.11
turn stand-l mast-l H@stand-steel|1 .12 .023 .575 .019|1 .1 .025 .56 .021|1 .1 .028 1.04 .025|1 .08 .04 1.04 .035
turn stand-l hinge-l L@collar-nylon|1 .575 .04 .625 .03|1 .56 .045 .64 .03|-|-
turn stand-l mast-upper-l H@stand-steel|1 .625 .021 1 .019|1 .64 .021 .99 .019|-|-
turn stand-l clamp-l C@collar-nylon|1 1 .03 1.04 .024|1 .99 .034 1.05 .024|-|-
turn stand-l slider-l L@collar-nylon|1 .31 .034 .35 .026|-|-|-
cross stand-l spider-l L@stand-steel|.29 .31  .03 -.05 .015 -.29 -.015 -.29 -.03 -.05 -.0583 -.001 -.2586 .132 -.2436 .158 -.0283 .051 .0283 .051 .2436 .158 .2586 .132 .0583 -.001|.28 .31 .035 -.05 .02 -.29 -.02 -.29 -.035 -.05 -.0608 .0052 -.2611 .1277 -.2411 .1623 -.0258 .0553 .0258 .0553 .2411 .1623 .2611 .1277 .0608 .0052|-|-
turn pole-l pole-l O@pole-steel|1 0 .0175 .98 .0165|1 0 .0175 .98 .0175|1 0 .025 .98 .025|1 0 .035 .98 .035
cross cable-l coil-l D@cable-rubber|0 .03 .13 .02 .13 .05395 .05395 .13 -.05395 .13 -.13 .05395 -.13 -.05395 -.05395 -.13 .05395 -.13 .13 -.05395 .13 -.02 .09 -.02 .09 -.03735 .03735 -.09 -.03735 -.09 -.09 -.03735 -.09 .03735 -.03735 .09 .03735 .09 .09 .03735 .09 .02|0 .04 .135 .025 .135 .056025 .056025 .135 -.056025 .135 -.135 .056025 -.135 -.056025 -.056025 -.135 .056025 -.135 .135 -.056025 .135 -.025 .08 -.025 .08 -.0332 .0332 -.08 -.0332 -.08 -.08 -.0332 -.08 .0332 -.0332 .08 .0332 .08 .08 .0332 .08 .025|-|-
turn cable-l drop-l D@cable-rubber|1 .03 .008 1.21 .008|1 .04 .0125 1.21 .0125|-|-
facet cable-l run-l D@cable-rubber|-.008 .008 0 -.09 .016 -.09 .016 -.94 .158 -1.04 .158 -1.06 .142 -1.06 0 -.96|-.0125 .0125 0 -.08 .025 -.08 .025 -.93 .16 -1.03 .16 -1.06 .135 -1.06 0 -.965|-.025 .025 0 .025 1.21 .025 1.21 -.025 .05 -.025 .05 -1 .15 -1.06 0 -1.06|-.035 .035 0 .035 .95 .035 .95 -.035 .07 -.035 .07 -1.06 0 -1.06
facet cable-l mixer-plug-l C@plug-metal|-.0725 .008 .162 -1.05 .15 -1.038 .138 -1.05 .15 -1.062|-.0725 .0125 .17 -1.05 .15 -1.03 .13 -1.05 .15 -1.07|-|-
cross spk-r cap-bottom-r L@corner-plastic|-.008 .03 -.18 -.175 -.2 -.155 -.134 .155 -.114 .175 .114 .175 .134 .155 .2 -.155 .18 -.175|-|-|-
cross spk-r cabinet-r H@painted-plywood|.03 .585 -.1725 -.1675 -.1925 -.1475 -.1265 .1475 -.1065 .1675 .1065 .1675 .1265 .1475 .1925 -.1475 .1725 -.1675|0 .615 -.1675 -.1675 -.1925 -.1425 -.131 .1425 -.106 .1675 .106 .1675 .131 .1425 .1925 -.1425 .1675 -.1675|0 .615 -.1925 -.1425 -.1345 .1275 -.0945 .1675 .0945 .1675 .1345 .1275 .1925 -.1425|0 .615 -.19 -.1325 -.125 .1675 .125 .1675 .19 -.1325
cross spk-r cap-top-r L@corner-plastic|.585 .621 -.18 -.175 -.2 -.155 -.134 .155 -.114 .175 .114 .175 .134 .155 .2 -.155 .18 -.175|-|-|-
cross spk-r grille-r V@grille-steel|.045 .57 .1725 -.1675 .14 -.1825 -.14 -.1825 -.1725 -.1675|.04 .575 .1725 -.1675 .15 -.1875 -.15 -.1875 -.1725 -.1675|0 .615 .1925 -.1425 .1525 -.1825 -.1525 -.1825 -.1925 -.1425|0 .615 .19 -.1325 .14 -.1825 -.14 -.1825 -.19 -.1325
facet spk-r horn-r O@grille-steel|-.1925 -.1825 .4 .08 .43 .11 .49 .11 .52 .08 .52 -.08 .49 -.11 .43 -.11 .4 -.08|-.2075 -.1875 .4 .08 .43 .11 .5 .11 .53 .08 .53 -.08 .5 -.11 .43 -.11 .4 -.08|-|-
facet spk-r dent-r D@grille-steel|-.1875 -.1825 .103 .105 .075 .133 .047 .105 .075 .077|-.1975 -.1875 .115 .105 .075 .145 .035 .105 .075 .065|-|-
cross spk-r handle-r-a D@black-steel|.35 .53 -.1721 -.07 -.1841 -.0675 -.1549 .0725 -.1429 .07|-|-|-
cross spk-r handle-r-b D@black-steel|.35 .53 .1721 -.07 .1841 -.0675 .1549 .0725 .1429 .07|-|-|-
facet spk-r jack-plate-r D@black-steel|.1675 .1775 .13 .035 .145 .05 .255 .05 .27 .035 .27 -.035 .255 -.05 .145 -.05 .13 -.035|-|-|-
facet spk-r jack-r C@plug-metal|.1775 .2205 .212 0 .2 -.012 .188 0 .2 .012|-|-|-
cross spk-r tape-r O@gaffer-tape|.621 .623 -.13 -.1375 -.03 -.1375 -.03 -.0895 -.13 -.0895|-|-|-
cross spk-r label-r C@gaffer-tape|.09 .17 -.1617 -.02 -.145 .06 -.147 .0604 -.1637 -.0196|-|-|-
facet spk-r woofer-node-r C@grille-steel|-|-|-|-.2325 -.1825 .36 -.045 .36 .045 .295 .11 .205 .11 .14 .045 .14 -.045 .205 -.11 .295 -.11
turn stand-r mast-r H@stand-steel|1 .12 .023 .575 .019|1 .1 .025 .56 .021|1 .1 .028 1.04 .025|1 .08 .04 1.04 .035
turn stand-r hinge-r L@collar-nylon|1 .575 .04 .625 .03|1 .56 .045 .64 .03|-|-
turn stand-r mast-upper-r H@stand-steel|1 .625 .021 1 .019|1 .64 .021 .99 .019|-|-
turn stand-r clamp-r C@collar-nylon|1 1 .03 1.04 .024|1 .99 .034 1.05 .024|-|-
turn stand-r slider-r L@collar-nylon|1 .31 .034 .35 .026|-|-|-
cross stand-r spider-r L@stand-steel|.29 .31  .03 -.05 .015 -.29 -.015 -.29 -.03 -.05 -.0583 -.001 -.2586 .132 -.2436 .158 -.0283 .051 .0283 .051 .2436 .158 .2586 .132 .0583 -.001|.28 .31 .035 -.05 .02 -.29 -.02 -.29 -.035 -.05 -.0608 .0052 -.2611 .1277 -.2411 .1623 -.0258 .0553 .0258 .0553 .2411 .1623 .2611 .1277 .0608 .0052|-|-
turn pole-r pole-r O@pole-steel|1 0 .0175 .98 .0165|1 0 .0175 .98 .0175|1 0 .025 .98 .025|1 0 .035 .98 .035
cross cable-r coil-r D@cable-rubber|0 .03 -.13 .02 -.13 .05395 -.05395 .13 .05395 .13 .13 .05395 .13 -.05395 .05395 -.13 -.05395 -.13 -.13 -.05395 -.13 -.02 -.09 -.02 -.09 -.03735 -.03735 -.09 .03735 -.09 .09 -.03735 .09 .03735 .03735 .09 -.03735 .09 -.09 .03735 -.09 .02|0 .04 -.135 .025 -.135 .056025 -.056025 .135 .056025 .135 .135 .056025 .135 -.056025 .056025 -.135 -.056025 -.135 -.135 -.056025 -.135 -.025 -.08 -.025 -.08 -.0332 -.0332 -.08 .0332 -.08 .08 -.0332 .08 .0332 .0332 .08 -.0332 .08 -.08 .0332 -.08 .025|-|-
turn cable-r drop-r D@cable-rubber|1 .03 .008 1.21 .008|1 .04 .0125 1.21 .0125|-|-
facet cable-r run-r D@cable-rubber|-.008 .008 0 .09 .016 .09 .016 .94 .158 1.04 .158 1.06 .142 1.06 0 .96|-.0125 .0125 0 .08 .025 .08 .025 .93 .16 1.03 .16 1.06 .135 1.06 0 .965|-.025 .025 0 -.025 1.21 -.025 1.21 .025 .05 .025 .05 1 .15 1.06 0 1.06|-.035 .035 0 -.035 .95 -.035 .95 .035 .07 .035 .07 1.06 0 1.06
facet cable-r mixer-plug-r C@plug-metal|-.0725 .008 .162 1.05 .15 1.038 .138 1.05 .15 1.062|-.0725 .0125 .17 1.05 .15 1.03 .13 1.05 .15 1.07|-|-
""")


def hull(points):
    """🪢 The convex outline of projected corners."""
    points = sorted(set(points))
    turn = lambda o, a, b: (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
    lower, upper = [], []
    for chain, row in ((lower, points), (upper, points[::-1])):
        for p in row:
            while len(chain) > 1 and turn(chain[-2], chain[-1], p) <= 0:
                chain.pop()
            chain.append(p)
    return lower[:-1] + upper[:-1]


def leg(sheet, bone, sid, outline, half, degrees):
    """🦵 A tripod leg: the outline (u up, w towards the front leg) is cut for the front leg, `half` thick each way, and turned by `degrees` about the mast; each view draws the outline that this prism shows it."""
    a = radians(degrees)
    geometry = {"kind": "extrude", "plane": "zx", "profile": [[r4(w), r4(u)] for u, w in outline], "from": -half, "to": half}
    if degrees:
        geometry["transform"] = {"rotation": [r4(sin(a / 2)), 0, 0, r4(cos(a / 2))]}
    sheet._solid(bone, sid, "hull", "stand-steel", "body", geometry)
    corners = [(u, v * cos(a) - w * sin(a), v * sin(a) + w * cos(a)) for u, w in outline for v in (-half, half)]
    order = sheet._order(bone, [list(c) for c in corners], 0)
    lateral = sheet.fig.frames[bone]["o"][2]
    spans = [(min(c[i] for c in corners), max(c[i] for c in corners)) for i in range(3)]
    for view, (i, j), sweep, (z0, z1) in (("e", (0, 1), "w", (lateral + spans[2][0], lateral + spans[2][1])), ("f", (0, 2), "v", spans[1]), ("p", (1, 2), "u", spans[0])):
        sheet._shape(bone, sid, "hull", "body", order, {"kind": "poly", "points": [[r4(p), r4(q)] for p, q in hull([(c[i], c[j]) for c in corners])], "closed": True, "solid": {"kind": "extruded", "sweep": sweep, "z0": r4(z0), "z1": r4(z1)}}, view)


LEGS = [([(.62, -.025), (.035, -.568), (0, -.568), (0, -.535), (.58, -.025)], .0125),
        ([(.64, -.025), (.04, -.568), (0, -.568), (0, -.525), (.585, -.025)], .0125),
        ([(.66, -.025), (.07, -.572), (0, -.572), (0, -.51), (.585, -.025)], .025),
        ([(.68, -.03), (.09, -.572), (0, -.572), (0, -.49), (.58, -.03)], .035)]
WOOFER = [(.2, .14, .115, -.1925, -.1825), (.2, .15, .12, -.2075, -.1875), (.22, .15, .1, -.2225, -.1825)]
TAIL = [(-.46, .008), (-.46, .0125), (-.46, .025), (-.5, .03)]
for side in "lr":
    for sheet, (outline, half) in zip(s.sheets, LEGS):
        for name, degrees in (("front", 0), ("out", 120), ("in", -120)):
            leg(sheet, f"stand-{side}", f"leg-{side}-{name}", outline, half, degrees)
    for sheet, (height, outer, inner, w0, w1) in zip(s.sheets, WOOFER):
        sheet.ring(f"spk-{side}", f"woofer-{side}", "cyan", (height, 0), outer, inner, w0, w1, role="body", mat="grille-steel")
    for sheet, (low, radius) in zip(s.sheets, TAIL):
        sheet.tube(f"spk-{side}", f"cable-end-{side}", "hull-deep", [(low, radius), (.2, radius)], role="body", mat="cable-rubber", at=(0, .2125))
    turn = 1 if side == "l" else -1
    s.sheets[0].slab(f"stand-{side}", f"clamp-knob-{side}", "cyan", [(1.034, 0), (1.02, .014), (1.006, 0), (1.02, -.014)], *sorted((turn * .024, turn * .068)), role="body", mat="collar-nylon")

s.finish(
    ["A used small PA in the depot: two trapezoidal speaker wedges on splayed tripods, each with a cyan woofer ring behind a dark visor grille, an eight-channel powered mixer on the floor between them and the speaker cables coiled at the stand feet.",
     "Eine gebrauchte kleine Beschallungsanlage im Depot: zwei trapezförmige Boxenkeile auf gespreizten Dreibeinen, jede mit einem zyanblauen Tieftönerring hinter dunklem Visiergitter, ein achtkanaliger Powermixer am Boden dazwischen und die Boxenkabel an den Stativfüssen aufgerollt.",
     "Cabinets 615 mm high with their bottoms 1.06 m above the floor on 35 mm poles, tripods with one leg to the front and feet 0.57 m from the mast, the mixer 480 mm wide and 300 mm high; the poles slide up by 0.45 m and take speaker and cable with them.",
     "Gehäuse von 615 mm Höhe mit der Unterseite 1,06 m über dem Boden auf 35-mm-Rohren, Dreibeine mit einem Bein nach vorn und Füssen 0,57 m vom Mast, der Mixer 480 mm breit und 300 mm hoch; die Rohre fahren um 0,45 m aus und nehmen Box und Kabel mit."],
    [["Cabinet as a chamfered navy wedge between two paler end plates that stand for the scuffed ball corners; bulged grille as one visor plate with the woofer as a cyan light ring, the horn mouth as a holo plate and the dent as a dark diamond, at a different place left and right; handle dishes and jack plate as dark plates, plugs as cyan diamonds, tape strips holo, the inventory label cyan on the side; stand as two mast segments, a tapered hinge collar, cyan clamp with knob, slider collar, a three-armed brace star and three tapered legs with toe pads; cable as an open octagonal coil, drop, floor run and plug; mixer as a chamfered case on two skids with a paler panel, eight dark channel strips over the pale scribble strip, the worn master block in magenta, a cyan power bar, handle, fan octagon and the mains cord on the floor.",
      "Gehäuse als gefaster marineblauer Keil zwischen zwei helleren Endplatten, die für die abgewetzten Kugelecken stehen; gewölbtes Gitter als eine Visierplatte mit dem Tieftöner als zyanblauem Lichtring, der Hornmund als Holo-Platte und die Delle als dunkle Raute, links und rechts an anderer Stelle; Griffschalen und Anschlussfeld als dunkle Platten, Stecker als zyanblaue Rauten, Klebebandstreifen in Holo, das Inventaretikett zyanblau an der Seite; Stativ als zwei Mastsegmente, verjüngte Gelenkmuffe, zyanblaue Klemme mit Knauf, Schiebemuffe, dreiarmiger Strebenstern und drei verjüngte Beine mit Fusskappen; Kabel als offener achteckiger Ring, Fallstück, Bodenlauf und Stecker; Mixer als gefastes Gehäuse auf zwei Kufen mit hellerer Frontplatte, acht dunkle Kanalstreifen über dem hellen Beschriftungsstreifen, der abgegriffene Masterblock in Magenta, ein zyanblauer Netzbalken, Griff, Lüfterachteck und das Netzkabel am Boden.",
      "Single knobs, grille perforation and scratches, cabinet feet and pole flange, separate brace rods, chipped paint on the tubes, mains inlet, sticker on the mixer.",
      "Einzelne Knöpfe, Gitterlochung und Kratzer, Gehäusefüsse und Hochständerflansch, einzelne Strebenstäbe, abgeplatzter Lack an den Rohren, Netzbuchse, Aufkleber auf dem Mixer."],
     ["Cabinet one chamfered wedge with grille, woofer ring 30 mm wide, horn plate and a dent of 80 mm; mast in two segments with hinge collar and cyan clamp, brace star and legs 25 mm thick; cable 25 mm with coil and plug; mixer with four channel strips for the eight, master block, power bar, handle and fan.",
      "Gehäuse ein gefaster Keil mit Gitter, Tieftönerring von 30 mm, Hornplatte und einer Delle von 80 mm; Mast in zwei Segmenten mit Gelenkmuffe und zyanblauer Klemme, Strebenstern und Beine 25 mm stark; Kabel 25 mm mit Ring und Stecker; Mixer mit vier Kanalstreifen für die acht, Masterblock, Netzbalken, Griff und Lüfter.",
      "End plates, handle dishes, jack plate and plugs on the cabinets, tape strips, label, slider collar, clamp knob, skids, scribble strip.",
      "Endplatten, Griffschalen, Anschlussfeld und Stecker an den Boxen, Klebebandstreifen, Etikett, Schiebemuffe, Klemmknauf, Kufen, Beschriftungsstreifen."],
     ["Cabinet as a wedge with the whole front as the visor grille and a woofer ring 50 mm wide and 40 mm proud; stand as one mast of 50 mm with three legs of 50 mm; cable as one angle of drop and floor run, 50 mm; mixer as case with one dark knob block, the cyan power bar and the mains cord.",
      "Gehäuse als Keil mit der ganzen Front als Visiergitter und einem Tieftönerring von 50 mm Breite, 40 mm vorstehend; Stativ als ein Mast von 50 mm mit drei Beinen von 50 mm; Kabel als ein Winkel aus Fallstück und Bodenlauf, 50 mm; Mixer als Gehäuse mit einem dunklen Knopfblock, dem zyanblauen Netzbalken und dem Netzkabel.",
      "Horn plate, dents, hinge collar, clamp, brace star, cable coil and plug, master block, handle, fan.",
      "Hornplatte, Dellen, Gelenkmuffe, Klemme, Strebenstern, Kabelring und Stecker, Masterblock, Griff, Lüfter."],
     ["Cabinet as a plain wedge with visor front and the woofer as a cyan octagonal node of 220 mm, the only light; mast and legs 70 mm, pole 70 mm; cable as one angle of 70 mm; mixer as a case with a paler panel plate and the mains cord of 75 mm.",
      "Gehäuse als schlichter Keil mit Visierfront und dem Tieftöner als zyanblauem Achteckknoten von 220 mm, dem einzigen Licht; Mast und Beine 70 mm, Rohr 70 mm; Kabel als ein Winkel von 70 mm; Mixer als Gehäuse mit hellerer Frontplatte und dem Netzkabel von 75 mm.",
      "Knob block, power bar, everything on the stands but mast and legs.",
      "Knopfblock, Netzbalken, alles an den Stativen ausser Mast und Beinen."]])
fine_lines(s, {50: 0.1, 100: 0.08, 200: 0.05, 500: 0.03}, {200: 0.09, 500: 0.08})
paint_order(s)
