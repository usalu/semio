"""♨️ A hall unit heater in its C-shaped yoke on a Euro pallet: an open navy case with six holo louvres of which the fifth hangs down as the cyan light, a holo guard collar with four spokes over the five-blade impeller, two magenta caps on the cut stubs and a cyan rust sleeve on the upper yoke arm.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from bench_c import octa, r4
from fine_lines import fine_lines
from paint_order import paint_order

AXLE = 0.31


def cone(sheet, sid, swatch, material, u0, u1, r0, r1, wall=0):
    """🔔 One octagonal tier about the fan axle of the bone `unit` (level, `AXLE` above its joint): pushed from `u0` to `u1` while its half width goes from `r0` to `r1`, hollow with the skin `wall` at its wide end; a trapezoid in the side elevation and in plan, the octagon in the front."""
    big = max(r0, r1)
    ring = [[r4(a), r4(b)] for a, b in octa(AXLE, 0, big)]
    taper = {} if r0 == r1 else {"taperTo": [r4(r0 / big), r4(r1 / big)]}
    holes = {"holes": [[[r4(a), r4(b)] for a, b in octa(AXLE, 0, big - wall)]]} if wall else {}
    sheet._solid("unit", sid, swatch, material, "body", {"kind": "extrude", "plane": "yz", "profile": ring, **holes, "from": r4(u0), "to": r4(u1), **taper})
    order = sheet._order("unit", [[u, AXLE + a * r, b * r] for u, r in ((u0, r0), (u1, r1)) for a in (-1, 1) for b in (-1, 1)], 0)
    side = [[u0, AXLE - r0], [u0, AXLE + r0], [u1, AXLE + r1], [u1, AXLE - r1]]
    above = [[u0, -r0], [u0, r0], [u1, r1], [u1, -r1]]
    for view, points, sweep, span in (("e", side, "w", (-big, big)), ("p", above, "v", (AXLE - big, AXLE + big)), ("f", ring, "u", (u0, u1))):
        sheet._shape("unit", sid, swatch, "body", order, {"kind": "poly", "points": [[r4(a), r4(b)] for a, b in points], "closed": True, "solid": {"kind": "extruded", "sweep": sweep, "z0": r4(span[0]), "z1": r4(span[1])}}, view)


s = Plant("used-hall-unit-heater", "hammer-finish", "louvre-aluminium", "🧱️components")
fine, half, coarse, speck = s.sheets
s.cut("""
sail pallet bottom-board-a D@pallet-softwood|-.6 .6 -.4 0 -.3 0 -.3 .017 -.308 .025 -.392 .025 -.4 .017|-|-|-
sail pallet bottom-board-b D@pallet-softwood|-.6 .6 -.0725 0 .0725 0 .0725 .017 .0645 .025 -.0645 .025 -.0725 .017|-|-|-
sail pallet bottom-board-c D@pallet-softwood|-.6 .6 .3 0 .4 0 .4 .017 .392 .025 .308 .025 .3 .017|-|-|-
sail pallet block-a-1 H@pallet-softwood|-.6 -.455 -.4 .025 -.3 .025 -.3 .1 -.4 .1|-|-|-
sail pallet block-a-2 H@pallet-softwood|-.0725 .0725 -.4 .025 -.3 .025 -.3 .1 -.4 .1|-|-|-
sail pallet block-a-3 H@pallet-softwood|.455 .6 -.4 .025 -.3 .025 -.3 .1 -.4 .1|-|-|-
sail pallet block-b-1 H@pallet-softwood|-.6 -.455 -.0725 .025 .0725 .025 .0725 .1 -.0725 .1|-|-|-
sail pallet block-b-2 H@pallet-softwood|-.0725 .0725 -.0725 .025 .0725 .025 .0725 .1 -.0725 .1|-|-|-
sail pallet block-b-3 H@pallet-softwood|.455 .6 -.0725 .025 .0725 .025 .0725 .1 -.0725 .1|-|-|-
sail pallet block-c-1 H@pallet-softwood|-.6 -.455 .3 .025 .4 .025 .4 .1 .3 .1|-|-|-
sail pallet block-c-2 H@pallet-softwood|-.0725 .0725 .3 .025 .4 .025 .4 .1 .3 .1|-|-|-
sail pallet block-c-3 H@pallet-softwood|.455 .6 .3 .025 .4 .025 .4 .1 .3 .1|-|-|-
sail pallet stringer-1 D@pallet-softwood|-.6 -.455 -.4 .1 .4 .1 .4 .122 -.4 .122|-|-|-
sail pallet stringer-2 D@pallet-softwood|-.0725 .0725 -.4 .1 .4 .1 .4 .122 -.4 .122|-|-|-
sail pallet stringer-3 D@pallet-softwood|.455 .6 -.4 .1 .4 .1 .4 .122 -.4 .122|-|-|-
sail pallet top-board-1 L@pallet-softwood|-.6 .6 -.4 .122 -.255 .122 -.255 .136 -.263 .144 -.392 .144 -.4 .136|-|-|-
sail pallet top-board-2 H@pallet-softwood|-.6 .6 -.214 .122 -.114 .122 -.114 .136 -.122 .144 -.206 .144 -.214 .136|-|-|-
sail pallet top-board-3 L@pallet-softwood|-.6 .6 -.0725 .122 .0725 .122 .0725 .136 .0645 .144 -.0645 .144 -.0725 .136|-|-|-
sail pallet top-board-4 H@pallet-softwood|-.6 .6 .114 .122 .214 .122 .214 .136 .206 .144 .122 .144 .114 .136|-|-|-
sail pallet top-board-5 L@pallet-softwood|-.6 .6 .255 .122 .4 .122 .4 .136 .392 .144 .263 .144 .255 .136|-|-|-
sail pallet skid-a H@pallet-softwood|-|-.6 .6 -.4 0 -.3 0 -.3 .025 -.4 .025|-|-
sail pallet skid-b H@pallet-softwood|-|-.6 .6 -.075 0 .075 0 .075 .025 -.075 .025|-|-
sail pallet skid-c H@pallet-softwood|-|-.6 .6 .3 0 .4 0 .4 .025 .3 .025|-|-
sail pallet runner-1 D@pallet-softwood|-|-.6 -.45 -.4 .025 -.3 .025 -.3 .09 -.075 .09 -.075 .025 .075 .025 .075 .09 .3 .09 .3 .025 .4 .025 .4 .12 -.4 .12|-.6 -.44 -.4 0 -.28 0 -.28 .05 -.08 .05 -.08 0 .08 0 .08 .05 .28 .05 .28 0 .4 0 .4 .094 -.4 .094|-
sail pallet runner-2 D@pallet-softwood|-|-.075 .075 -.4 .025 -.3 .025 -.3 .09 -.075 .09 -.075 .025 .075 .025 .075 .09 .3 .09 .3 .025 .4 .025 .4 .12 -.4 .12|-.08 .08 -.4 0 -.28 0 -.28 .05 -.08 .05 -.08 0 .08 0 .08 .05 .28 .05 .28 0 .4 0 .4 .094 -.4 .094|-
sail pallet runner-3 D@pallet-softwood|-|.45 .6 -.4 .025 -.3 .025 -.3 .09 -.075 .09 -.075 .025 .075 .025 .075 .09 .3 .09 .3 .025 .4 .025 .4 .12 -.4 .12|.44 .6 -.4 0 -.28 0 -.28 .05 -.08 .05 -.08 0 .08 0 .08 .05 .28 .05 .28 0 .4 0 .4 .094 -.4 .094|-
sail pallet deck-a L@pallet-softwood|-|-.6 .6 -.4 .12 -.16 .12 -.16 .132 -.172 .144 -.388 .144 -.4 .132|-|-
sail pallet deck-b H@pallet-softwood|-|-.6 .6 -.12 .12 .12 .12 .12 .132 .108 .144 -.108 .144 -.12 .132|-|-
sail pallet deck-c L@pallet-softwood|-|-.6 .6 .16 .12 .4 .12 .4 .132 .388 .144 .172 .144 .16 .132|-|-
sail pallet deck L@pallet-softwood|-|-|-.6 .6 -.4 .094 .4 .094 .4 .124 .38 .144 -.38 .144 -.4 .124|-
sail pallet pallet-slab D@pallet-softwood|-|-|-|-.6 .6 -.4 0 .4 0 .4 .1 .36 .144 -.36 .144 -.4 .1
sail pallet batten-right D@pallet-softwood|-.27 -.19 -.1 .144 .38 .144 .38 .184 .37 .194 -.09 .194 -.1 .184|-.27 -.19 -.1 .144 .38 .144 .38 .174 .36 .194 -.08 .194 -.1 .174|-.29 -.17 -.1 .144 .38 .144 .38 .194 -.1 .194|-
sail pallet batten-left D@pallet-softwood|.19 .27 -.1 .144 .38 .144 .38 .184 .37 .194 -.09 .194 -.1 .184|.19 .27 -.1 .144 .38 .144 .38 .174 .36 .194 -.08 .194 -.1 .174|.17 .29 -.1 .144 .38 .144 .38 .194 -.1 .194|-
facet bracket column-plate D@bracket-steel|-.06 .06 0 0 .0125 0 .0125 .72 0 .72|-.06 .06 0 0 .025 0 .025 .72 0 .72|-|-
facet bracket upright H@bracket-steel|-.02 .02 .0125 0 .048 0 .048 .72 .0125 .72|-.03 .03 .025 0 .06 0 .06 .72 .025 .72|-.06 .06 0 0 .06 0 .06 .72 0 .72|-.0625 .0625 0 0 .1 0 .1 .72 0 .72
facet bracket arm-lower D@bracket-steel|-.02 .02 .048 0 .563 0 .573 .01 .573 .04 .048 .04|-.03 .03 .06 0 .553 0 .573 .02 .573 .05 .06 .05|-.04 .04 .06 0 .573 0 .573 .05 .06 .05|-.0625 .0625 .1 0 .358 0 .358 .1 .1 .1
facet bracket arm-upper L@bracket-steel|-.02 .02 .048 .68 .573 .68 .573 .71 .563 .72 .048 .72|-.03 .03 .06 .67 .573 .67 .573 .7 .553 .72 .06 .72|-.04 .04 .06 .66 .573 .66 .573 .72 .06 .72|-.0625 .0625 .1 .62 .573 .62 .573 .72 .1 .72
facet bracket rust-sleeve C@rust|-.03 .03 .413 .69 .43 .672 .573 .672 .573 .72 .42 .72|-.05 .05 .39 .67 .573 .67 .573 .72 .41 .72|-.08 .08 .373 .66 .573 .66 .573 .72 .373 .72|-
facet bracket rust-foot O@rust|-.022 -.02 .0125 0 .048 0 .048 .16 .03 .13 .0125 .15|-|-|-
facet bracket rust-head O@rust|-.022 -.02 .0125 .6 .03 .62 .048 .6 .048 .72 .0125 .72|-|-|-
slab bracket bearing-lower O@bracket-steel|.04 .05 .563 -.0124 .563 .0124 .5454 .03 .5206 .03 .503 .0124 .503 -.0124 .5206 -.03 .5454 -.03|-|-|-
slab bracket bearing-upper O@bracket-steel|.67 .68 .563 -.0124 .563 .0124 .5454 .03 .5206 .03 .503 .0124 .503 -.0124 .5206 -.03 .5454 -.03|-|-|-
facet unit side-right H|-.31 -.27 0 .01 .01 0 .34 0 .35 .01 .35 .61 .34 .62 .01 .62 0 .61|-.31 -.26 0 .02 .02 0 .33 0 .35 .02 .35 .6 .33 .62 .02 .62 0 .6|-.31 -.25 0 .04 .04 0 .31 0 .35 .04 .35 .58 .31 .62 .04 .62 0 .58|-
facet unit side-left H|.27 .31 0 .01 .01 0 .34 0 .35 .01 .35 .61 .34 .62 .01 .62 0 .61|.26 .31 0 .02 .02 0 .33 0 .35 .02 .35 .6 .33 .62 .02 .62 0 .6|.25 .31 0 .04 .04 0 .31 0 .35 .04 .35 .58 .31 .62 .04 .62 0 .58|-
slab unit top-panel L|.58 .62 0 -.27 .35 -.27 .35 .27 0 .27|.57 .62 0 -.26 .35 -.26 .35 .26 0 .26|.56 .62 0 -.25 .35 -.25 .35 .25 0 .25|-
slab unit bottom-panel H|0 .04 0 -.27 .35 -.27 .35 .27 0 .27|0 .05 0 -.26 .35 -.26 .35 .26 0 .26|0 .06 0 -.25 .35 -.25 .35 .25 0 .25|-
cross unit back-upper D|0 .0125 .31 -.27 .58 -.27 .58 .27 .31 .27 .31 .235 .4073 .235 .545 .0973 .545 -.0973 .4073 -.235 .31 -.235|0 .025 .31 -.26 .57 -.26 .57 .26 .31 .26 .31 .22 .4011 .22 .53 .0911 .53 -.0911 .4011 -.22 .31 -.22|0 .05 .31 -.25 .56 -.25 .56 .25 .31 .25 .31 .2 .3928 .2 .51 .0828 .51 -.0828 .3928 -.2 .31 -.2|-
cross unit back-lower D|0 .0125 .31 -.27 .31 -.235 .2127 -.235 .075 -.0973 .075 .0973 .2127 .235 .31 .235 .31 .27 .04 .27 .04 -.27|0 .025 .31 -.26 .31 -.22 .2189 -.22 .09 -.0911 .09 .0911 .2189 .22 .31 .22 .31 .26 .05 .26 .05 -.26|0 .05 .31 -.25 .31 -.2 .2272 -.2 .11 -.0828 .11 .0828 .2272 .2 .31 .2 .31 .25 .06 .25 .06 -.25|-
cross unit coil V@aluminium-fins|.17 .24 .04 -.27 .58 -.27 .58 .27 .04 .27|.16 .24 .05 -.26 .57 -.26 .57 .26 .05 .26|.14 .24 .06 -.25 .56 -.25 .56 .25 .06 .25|-
facet unit unit-block H|-|-|-|-.31 .31 0 -.05 .35 -.05 .35 .58 .31 .62 .04 .62 0 .58
cross unit outlet C|-|-|-|.35 .425 .04 -.27 .58 -.27 .58 .27 .04 .27
facet louvre-1 blade-1 O|-.2695 .2695 -.0425 0 -.03 .007 .03 .007 .0425 0 .03 -.007 -.03 -.007|-.26 .26 -.0425 0 -.025 .0125 .025 .0125 .0425 0 .025 -.0125 -.025 -.0125|-.25 .25 -.06 0 -.035 .025 .02 .025 .0425 0 .02 -.025 -.035 -.025|-
facet louvre-2 blade-2 O|-.2695 .2695 -.0425 0 -.03 .007 .03 .007 .0425 0 .03 -.007 -.03 -.007|-.26 .26 -.0425 0 -.025 .0125 .025 .0125 .0425 0 .025 -.0125 -.025 -.0125|-|-
facet louvre-3 blade-3 O|-.2695 .2695 -.0425 0 -.03 .007 .03 .007 .0425 0 .03 -.007 -.03 -.007|-.26 .26 -.0425 0 -.025 .0125 .025 .0125 .0425 0 .025 -.0125 -.025 -.0125|-.25 .25 -.06 0 -.035 .025 .02 .025 .0425 0 .02 -.025 -.035 -.025|-
facet louvre-4 blade-4 O|-.2695 .2695 -.0425 0 -.03 .007 .03 .007 .0425 0 .03 -.007 -.03 -.007|-.26 .26 -.0425 0 -.025 .0125 .025 .0125 .0425 0 .025 -.0125 -.025 -.0125|-|-
facet louvre-5 blade-5 C|-.2695 .2695 -.0425 0 -.03 .007 .03 .007 .0425 0 .03 -.007 -.03 -.007|-.26 .26 -.0425 0 -.025 .0125 .025 .0125 .0425 0 .025 -.0125 -.025 -.0125|-.25 .25 -.06 0 -.035 .025 .02 .025 .0425 0 .02 -.025 -.035 -.025|-
facet louvre-6 blade-6 O|-.2695 .2695 -.0425 0 -.03 .007 .03 .007 .0425 0 .03 -.007 -.03 -.007|-.26 .26 -.0425 0 -.025 .0125 .025 .0125 .0425 0 .025 -.0125 -.025 -.0125|-|-
facet unit spoke-top O@guard-wire|-.008 .008 -.045 .494 -.113 .394 -.113 .376 -.045 .476|-.0125 .0125 -.045 .494 -.113 .4 -.113 .37 -.045 .464|-|-
facet unit spoke-bottom O@guard-wire|-.008 .008 -.045 .126 -.113 .226 -.113 .244 -.045 .144|-.0125 .0125 -.045 .126 -.113 .22 -.113 .25 -.045 .156|-|-
slab unit spoke-left O@guard-wire|.302 .318 -.045 .184 -.113 .084 -.113 .066 -.045 .166|.2975 .3225 -.045 .184 -.113 .09 -.113 .06 -.045 .154|-|-
slab unit spoke-right O@guard-wire|.302 .318 -.045 -.184 -.045 -.166 -.113 -.066 -.113 -.084|.2975 .3225 -.045 -.184 -.045 -.154 -.113 -.06 -.113 -.09|-|-
turn fan hub H@motor-paint|1 0 .07 .035 .07 .045 .045|1 0 .075 .045 .075|-|-
cross fan blade-a L@motor-paint|.012 .028 .061 -.022 .196 -.087 .213 .03 .061 .022|.01 .035 .061 -.022 .196 -.087 .213 .03 .061 .022|-|-
cross fan blade-b L@motor-paint|.012 .028 .04 .051 .144 .16 .037 .212 -.002 .065|.01 .035 .04 .051 .144 .16 .037 .212 -.002 .065|-|-
cross fan blade-c L@motor-paint|.012 .028 -.036 .054 -.107 .186 -.19 .101 -.062 .018|.01 .035 -.036 .054 -.107 .186 -.19 .101 -.062 .018|-|-
cross fan blade-d L@motor-paint|.012 .028 -.062 -.018 -.21 -.045 -.155 -.149 -.036 -.054|.01 .035 -.062 -.018 -.21 -.045 -.155 -.149 -.036 -.054|-|-
cross fan blade-e L@motor-paint|.012 .028 -.002 -.065 -.022 -.214 .094 -.193 .04 -.051|.01 .035 -.002 -.065 -.022 -.214 .094 -.193 .04 -.051|-|-
turn fan impeller L@motor-paint|-|-|1 0 .19 .05 .19|-
facet unit stub-return O@steel-pipe|-.37 -.31 .225 .1117 .225 .1283 .2133 .14 .1967 .14 .185 .1283 .185 .1117 .1967 .1 .2133 .1|-.35 -.31 .2275 .1107 .2275 .1293 .2143 .1425 .1957 .1425 .1825 .1293 .1825 .1107 .1957 .0975 .2143 .0975|-|-
facet unit stub-flow O@steel-pipe|-.37 -.31 .225 .4917 .225 .5083 .2133 .52 .1967 .52 .185 .5083 .185 .4917 .1967 .48 .2133 .48|-.35 -.31 .2275 .4907 .2275 .5093 .2143 .5225 .1957 .5225 .1825 .5093 .1825 .4907 .1957 .4775 .2143 .4775|-|-
facet unit cap-return M@pe-cap|-.395 -.37 .231 .1092 .231 .1308 .2158 .146 .1942 .146 .179 .1308 .179 .1092 .1942 .094 .2158 .094|-.395 -.35 .235 .1076 .235 .1324 .2174 .15 .1926 .15 .175 .1324 .175 .1076 .1926 .09 .2174 .09|-.39 -.31 .245 .1034 .245 .1366 .2216 .16 .1884 .16 .165 .1366 .165 .1034 .1884 .08 .2216 .08|-
facet unit cap-flow M@pe-cap|-.395 -.37 .231 .4892 .231 .5108 .2158 .526 .1942 .526 .179 .5108 .179 .4892 .1942 .474 .2158 .474|-.395 -.35 .235 .4876 .235 .5124 .2174 .53 .1926 .53 .175 .5124 .175 .4876 .1926 .47 .2174 .47|-.39 -.31 .245 .4834 .245 .5166 .2216 .54 .1884 .54 .165 .5166 .165 .4834 .1884 .46 .2216 .46|-
facet unit terminal-box D@motor-paint|-.36 -.31 .02 .278 .032 .266 .108 .266 .12 .278 .12 .334 .108 .346 .032 .346 .02 .334|-.37 -.31 .01 .276 .03 .256 .11 .256 .13 .276 .13 .336 .11 .356 .03 .356 .01 .336|-|-
facet unit cut-cable D@pe-cap|-.342 -.328 .063 .046 .077 .056 .077 .266 .063 .266|-.3525 -.3275 .0575 .046 .0825 .066 .0825 .256 .0575 .256|-|-
facet unit cable-end C@pe-cap|-.344 -.326 .061 .034 .079 .034 .079 .054 .061 .054|-|-|-
facet unit type-plate O@plate-aluminium|-.312 -.31 .02 .436 .12 .436 .12 .496 .02 .496|-.315 -.31 .01 .43 .13 .43 .13 .5 .01 .5|-|-
facet unit soot-side D@soot|-.312 -.31 .25 .62 .35 .62 .35 .406 .32 .44 .3 .5 .27 .56|-.315 -.31 .23 .62 .35 .62 .35 .38 .31 .44 .28 .52 .25 .58|-|-
slab unit soot-top D@soot|.62 .622 .27 -.31 .35 -.31 .35 .31 .26 .31 .25 .1 .28 -.05 .24 -.2|.62 .625 .25 -.31 .35 -.31 .35 .31 .24 .31 .22 .05 .26 -.1|.62 .63 .2 -.31 .35 -.31 .35 .31 .2 .31|-
""")
cone(fine, "guard-collar", "holo", "guard-wire", -0.045, 0, 0.184, 0.25, 0.0125)
cone(fine, "fan-motor", "hull-deep", "motor-paint", -0.113, -0.008, 0.07, 0.07)
cone(half, "guard-collar", "holo", "guard-wire", -0.045, 0, 0.184, 0.25, 0.025)
cone(half, "fan-motor", "hull-deep", "motor-paint", -0.113, -0.008, 0.075, 0.075)
cone(coarse, "guard-dish", "holo", "guard-wire", -0.105, 0, 0.12, 0.25, 0.05)
cone(coarse, "fan-motor", "hull-deep", "motor-paint", -0.113, -0.008, 0.085, 0.085)
cone(speck, "guard-drum", "holo", "guard-wire", -0.113, 0, 0.13, 0.25)
s.finish(
    ["A used hall unit heater stands in its C-shaped yoke on two battens on a Euro pallet: an open navy case with six holo louvres, the loose fifth one hanging down as the cyan light, a holo guard over the impeller at the back and two magenta caps on the cut stubs.",
     "Ein gebrauchter Hallen-Lufterhitzer steht in seiner C-förmigen Konsole auf zwei Kanthölzern auf einer Europalette: ein offenes marineblaues Gehäuse mit sechs Holo-Lamellen, die lose fünfte hängt als zyanblaues Licht herab, hinten ein Holo-Schutzkorb über dem Laufrad und zwei magentafarbene Kappen auf den gekappten Stutzen.",
     "A case 0.62 m wide, 0.62 m high and 0.35 m deep with louvre tips 30 mm proud of the outlet, a guard tapering from 0.5 m to the motor 113 mm behind the back panel, a yoke 0.72 m high with arms 0.57 m long, on a pallet of 1.2 by 0.8 by 0.144 m; 0.864 m high in all.",
     "Ein Gehäuse von 0,62 m Breite, 0,62 m Höhe und 0,35 m Tiefe mit Lamellenspitzen 30 mm vor dem Ausblas, ein Schutzkorb, der sich von 0,5 m zum Motor 113 mm hinter der Rückwand verjüngt, eine Konsole von 0,72 m Höhe mit 0,57 m langen Armen, auf einer Palette von 1,2 mal 0,8 mal 0,144 m; insgesamt 0,864 m hoch."],
    [["The case is four panels of 40 mm and a back wall in two halves around the octagonal fan opening, so it stays open from front to coil; the coil is one visor plate; each louvre is a faceted lens of 14 mm on its own pivot, the loose fifth in cyan; the wire guard is a hollow holo collar with four spokes down to the deep motor drum, so the five lifted blades stay visible; stubs holo with wider magenta caps, terminal box and cut cable deep with a cyan cut end, the soot as two deep plates at the upper front corner, the rust of the upper yoke arm as a cyan sleeve, on upright head and foot as holo plates; the pallet is drawn board by board in three navy steps.",
      "Das Gehäuse besteht aus vier Blechen von 40 mm und einer Rückwand in zwei Hälften um die achteckige Ventilatoröffnung, so bleibt es von vorn bis zum Register offen; das Register ist eine Visierplatte; jede Lamelle ist eine facettierte Linse von 14 mm auf ihrem eigenen Zapfen, die lose fünfte zyanblau; der Drahtkorb ist ein hohler Holo-Kragen mit vier Speichen hinunter zur tiefen Motortrommel, so bleiben die fünf hellen Flügel sichtbar; Stutzen Holo mit breiteren magentafarbenen Kappen, Klemmenkasten und abgeschnittenes Kabel tief mit zyanblauem Schnittende, der Ruß als zwei tiefe Platten an der oberen Vorderecke, der Rost des oberen Konsolarms als zyanblaue Manschette, an Pfostenkopf und Pfostenfuß als Holo-Platten; die Palette ist Brett für Brett in drei Marinestufen gezeichnet.",
      "Guard hoops and four of the eight spokes, anchor holes of the column plate, rust on the lower arm, hammer-finish texture, coil fins, pivot pins.",
      "Korbringe und vier der acht Speichen, Ankerlöcher der Stützenplatte, Rost am unteren Arm, Hammerschlagstruktur, Registerlamellen, Lamellenzapfen."],
     ["Panels 50 mm, louvres 25 mm thick, yoke sections 60 mm and closed onto the case, the rust sleeve 20 mm proud; the pallet is three skids, three comb-shaped runners and three deck boards; caps 60 mm across, cable 25 mm.",
      "Bleche 50 mm, Lamellen 25 mm dick, Konsolprofile 60 mm und bis ans Gehäuse geschlossen, die Rostmanschette 20 mm vorstehend; die Palette besteht aus drei Kufen, drei kammförmigen Läufern und drei Deckbrettern; Kappen 60 mm breit, Kabel 25 mm.",
      "Pivot bearings, rust on the upright, cut end of the cable, single pallet blocks and stringers.",
      "Drehlager, Rost am Pfosten, Schnittende des Kabels, einzelne Palettenklötze und Längsbretter."],
     ["Three louvres of 50 mm on the pivots 1, 3 and 5, the fifth in cyan; the guard is one hollow dish with a 50 mm skin, the impeller one faceted disc; plate and upright are one post of 120 mm, the rust a cyan band of 200 mm around the arm end; each stub with its cap is one magenta plug of 80 mm; the pallet a deck on three runners; the soot one plate along the front of the top.",
      "Drei Lamellen von 50 mm auf den Zapfen 1, 3 und 5, die fünfte zyanblau; der Schutzkorb ist eine hohle Schale mit 50 mm Haut, das Laufrad eine facettierte Scheibe; Platte und Pfosten sind ein Pfosten von 120 mm, der Rost ein zyanblaues Band von 200 mm um das Armende; jeder Stutzen mit Kappe ist ein magentafarbener Stopfen von 80 mm; die Palette ein Deck auf drei Läufern; der Ruß eine Platte entlang der Vorderkante des Deckels.",
      "Spokes, terminal box, cable, type plate, soot on the side, louvres 2, 4 and 6, skids of the pallet.",
      "Speichen, Klemmenkasten, Kabel, Typenschild, Ruß an der Seite, Lamellen 2, 4 und 6, Kufen der Palette."],
     ["Seven plates: the pallet slab, the case with the battens as one block, the louvre face as a cyan outlet band of 75 mm, the guard as a solid holo cone, a post of 100 by 125 mm and the two arms 100 mm high, the lower one ending at the block.",
      "Sieben Platten: die Palettenplatte, das Gehäuse mit den Kanthölzern als ein Block, die Lamellenfläche als zyanblaues Ausblasband von 75 mm, der Schutzkorb als massiver Holo-Kegel, ein Pfosten von 100 mal 125 mm und die zwei Arme von 100 mm Höhe, der untere endet am Block.",
      "Louvres, impeller, motor, stubs and caps, rust, soot, every fitting.",
      "Lamellen, Laufrad, Motor, Stutzen und Kappen, Rost, Ruß, alle Beschläge."]])
fine_lines(s, {100: 0.12, 200: 0.08, 500: 0.04}, {500: 0.08})
paint_order(s)
