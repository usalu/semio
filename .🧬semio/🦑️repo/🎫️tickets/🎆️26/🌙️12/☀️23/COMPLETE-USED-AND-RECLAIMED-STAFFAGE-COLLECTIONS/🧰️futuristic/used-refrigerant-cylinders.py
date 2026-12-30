"""🧯 Six used recovery cylinders chained in a navy steel frame: octagonal hulls under holo caps, the one bottle that is taken out and filled carries a cyan guard, the chain is the magenta line across the front.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from bench_c import T, octa, r4
from fine_lines import fine_lines
from paint_order import paint_order

TONES = dict(D="hull-deep", H="hull", L="hull-lift", V="visor", O="holo", C="cyan", M="magenta")


def vessel(sheet, bone, part, finish, axis, *tiers, wall=0):
    """🏺 An upright octagonal body `axis` ahead of its bone: `tiers` are (height, half width) from foot to crown; with a `wall` it is an open collar, cut once at the front in plan."""
    tone, _, material = finish.partition("@")
    sid, swatch = f"{bone}-{part}", TONES[tone]
    ring = lambda r: [[r4(w), r4(u)] for u, w in octa(axis, 0, r)]
    for i, ((y0, r0), (y1, r1)) in enumerate(zip(tiers, tiers[1:])):
        big = max(r0, r1)
        taper = {} if r0 == r1 else {"taperTo": [r4(r0 / big), r4(r1 / big)]}
        holes = {"holes": [ring(big - wall)[::-1]]} if wall else {}
        sheet._solid(bone, f"{sid}-{i}" if i else sid, swatch, material, "body", {"kind": "extrude", "plane": "zx", "profile": ring(big), **holes, "from": y0, "to": y1, **taper})
    big = max(r for _, r in tiers)
    order = sheet._order(bone, [[axis + a * r, y, b * r] for y, r in tiers for a in (-1, 1) for b in (-1, 1)], 0)
    side = [[axis - r, y] for y, r in tiers] + [[axis + r, y] for y, r in reversed(tiers)]
    face = [[y, -r] for y, r in tiers] + [[y, r] for y, r in reversed(tiers)]
    plan = octa(axis, 0, big)
    if wall:
        inner = octa(axis, 0, big - wall)
        plan = [[axis + big, 0], *plan[1:], plan[0], [axis + big, 0], [axis + big - wall, 0], inner[0], *inner[:0:-1], [axis + big - wall, 0]]
    lateral = sheet.fig.frames[bone]["o"][2]
    for view, points, sweep, span in (("e", side, "w", (lateral - big, lateral + big)), ("f", face, "u", (axis - big, axis + big)), ("p", plan, "v", (tiers[0][0], tiers[-1][0]))):
        sheet._shape(bone, sid, swatch, "body", order, {"kind": "poly", "points": [[r4(a), r4(b)] for a, b in points], "closed": True, "solid": {"kind": "extruded", "sweep": sweep, "z0": r4(span[0]), "z1": r4(span[1])}}, view)


def cheeks(sheet, bone, finish, axis, y0, y1, outer, wall, gap):
    """🛡️ The two rolled guard plates beside the valves, open to the front and the rear by `gap` to either side."""
    tone, _, material = finish.partition("@")
    inner = outer - wall
    bend = lambda r: [(r + r * T - gap, gap), (r * T, r), (-r * T, r), (gap - r - r * T, gap)]
    half = bend(outer) + bend(inner)[::-1]
    for side, sign in (("right", -1), ("left", 1)):
        sheet.slab(bone, f"{bone}-guard-{side}", TONES[tone], [(axis + u, sign * w) for u, w in half], y0, y1, role="body", mat=material)


s = Plant("used-refrigerant-cylinders", "galvanised-steel", "yellow-enamel", "🧱️components")
fine, half, coarse, speck = s.sheets
s.cut("""
cross pallet runner-right D|0 .68 0 -.43 .01 -.44 .09 -.44 .1 -.43 .1 -.36 .086 -.36 .086 -.426 .014 -.426 .014 -.36 0 -.36|0 .68 0 -.44 .1 -.44 .1 -.36 .075 -.36 .075 -.415 .025 -.415 .025 -.36 0 -.36|0 .68 0 -.44 .1 -.44 .1 -.36 0 -.36|-
cross pallet runner-left D|0 .68 0 .43 .01 .44 .09 .44 .1 .43 .1 .36 .086 .36 .086 .426 .014 .426 .014 .36 0 .36|0 .68 0 .44 .1 .44 .1 .36 .075 .36 .075 .415 .025 .415 .025 .36 0 .36|0 .68 0 .44 .1 .44 .1 .36 0 .36|-
slab pallet deck H|.1 .128 0 -.49 .01 -.5 .67 -.5 .68 -.49 .68 .49 .67 .5 .01 .5 0 .49|.1 .14 0 -.48 .02 -.5 .66 -.5 .68 -.48 .68 .48 .66 .5 .02 .5 0 .48|.1 .14 0 -.5 .68 -.5 .68 .5 0 .5|-
slab pallet tread L|.128 .14 .04 -.46 .665 -.46 .68 -.445 .68 .445 .665 .46 .04 .46|-|-|-
sail pallet base D|-|-|-|-.5 .5 0 0 .68 0 .68 .14 0 .14
sail pallet post-rear-right D|-.5 -.46 0 .128 .04 .128 .04 .78 .06 .8 0 .8|-.5 -.46 0 .14 .04 .14 .04 .77 .07 .8 0 .8|-.5 -.45 0 .14 .05 .14 .05 .75 .09 .79 0 .79|-
sail pallet arch-right D|-.5 -.46 0 .8 .62 .8 .64 .78 .64 .128 .68 .128 .68 .82 .66 .84 .02 .84 0 .82|-.5 -.46 0 .8 .61 .8 .64 .77 .64 .14 .68 .14 .68 .815 .655 .84 .025 .84 0 .815|-.5 -.45 0 .79 .59 .79 .63 .75 .63 .14 .68 .14 .68 .8 .64 .84 .04 .84 0 .8|-.5 -.425 0 .14 .075 .14 .075 .765 .605 .765 .605 .14 .68 .14 .68 .84 0 .84
sail pallet post-rear-left D|.46 .5 0 .128 .04 .128 .04 .78 .06 .8 0 .8|.46 .5 0 .14 .04 .14 .04 .77 .07 .8 0 .8|.45 .5 0 .14 .05 .14 .05 .75 .09 .79 0 .79|-
sail pallet arch-left D|.46 .5 0 .8 .62 .8 .64 .78 .64 .128 .68 .128 .68 .82 .66 .84 .02 .84 0 .82|.46 .5 0 .8 .61 .8 .64 .77 .64 .14 .68 .14 .68 .815 .655 .84 .025 .84 0 .815|.45 .5 0 .79 .59 .79 .63 .75 .63 .14 .68 .14 .68 .8 .64 .84 .04 .84 0 .8|.425 .5 0 .14 .075 .14 .075 .765 .605 .765 .605 .14 .68 .14 .68 .84 0 .84
sail pallet rail-right H|-.496 -.464 .04 .44 .64 .44 .64 .48 .04 .48|-.496 -.464 .04 .44 .64 .44 .64 .48 .04 .48|-.496 -.454 .05 .435 .63 .435 .63 .485 .05 .485|-
sail pallet rail-left H|.464 .496 .04 .44 .64 .44 .64 .48 .04 .48|.464 .496 .04 .44 .64 .44 .64 .48 .04 .48|.454 .496 .05 .435 .63 .435 .63 .485 .05 .485|-
cross pallet rail-rear-low H|.004 .036 .44 -.46 .44 .46 .48 .46 .48 -.46|.004 .036 .44 -.46 .44 .46 .48 .46 .48 -.46|.004 .046 .435 -.45 .435 .45 .485 .45 .485 -.45|-
cross pallet rail-rear-top D|0 .04 .8 -.44 .8 .44 .78 .46 .84 .46 .84 -.46 .78 -.46|0 .04 .8 -.43 .8 .43 .77 .46 .84 .46 .84 -.46 .77 -.46|0 .05 .79 -.45 .79 .45 .84 .45 .84 -.45|0 .075 .765 -.425 .765 .425 .84 .425 .84 -.425
sail pallet chain M|-.46 .46 .652 .4125 .668 .4125 .668 .4275 .652 .4275|-.46 .46 .65 .4075 .67 .4075 .67 .4325 .65 .4325|-.45 .45 .64 .4 .675 .4 .675 .44 .64 .44|-.425 .425 .63 .3825 .68 .3825 .68 .4575 .63 .4575
sail pallet rust-post V|-.502 -.5 .64 .128 .68 .128 .68 .25 .67 .235 .658 .262 .64 .21|-.504 -.5 .64 .14 .68 .14 .68 .26 .66 .275 .64 .22|-|-
sail pallet rust-runner V|-.442 -.44 0 0 .17 0 .14 .022 .09 .016 .05 .04 0 .032|-|-|-
sail forks blade-right V@fork-steel|-.23 -.13 -.095 0 .72 0 .72 .014 .5 .04 -.12 .04 -.12 .025|-.23 -.13 -.12 0 .72 0 .72 .02 .5 .04 -.12 .04|-.23 -.13 -.12 0 .72 0 .72 .04 -.12 .04|-.23 -.13 -.14 0 .6 0 .6 .075 -.14 .075
sail forks blade-left V@fork-steel|.13 .23 -.095 0 .72 0 .72 .014 .5 .04 -.12 .04 -.12 .025|.13 .23 -.12 0 .72 0 .72 .02 .5 .04 -.12 .04|.13 .23 -.12 0 .72 0 .72 .04 -.12 .04|.13 .23 -.14 0 .6 0 .6 .075 -.14 .075
sail forks shank-right V@fork-steel|-.23 -.13 -.12 .04 -.065 .04 -.08 .055 -.08 .462 -.14 .462 -.14 .427 -.12 .427|-.23 -.13 -.12 .04 -.08 .04 -.08 .462 -.14 .462 -.14 .427 -.12 .427|-.23 -.13 -.12 .04 -.08 .04 -.08 .462 -.12 .462|-.23 -.13 -.14 .075 -.065 .075 -.065 .462 -.14 .462
sail forks shank-left V@fork-steel|.13 .23 -.12 .04 -.065 .04 -.08 .055 -.08 .462 -.14 .462 -.14 .427 -.12 .427|.13 .23 -.12 .04 -.08 .04 -.08 .462 -.14 .462 -.14 .427 -.12 .427|.13 .23 -.12 .04 -.08 .04 -.08 .462 -.12 .462|.13 .23 -.14 .075 -.065 .075 -.065 .462 -.14 .462
slab scale platform-feet D@hose-rubber|0 .012 .02 -.1 .22 -.1 .22 .1 .02 .1|-|-|-
slab scale platform L@platform-aluminium|.012 .045 0 -.105 .015 -.12 .225 -.12 .24 -.105 .24 .105 .225 .12 .015 .12 0 .105|0 .045 0 -.1 .02 -.12 .22 -.12 .24 -.1 .24 .1 .22 .12 .02 .12 0 .1|0 .045 0 -.12 .24 -.12 .24 .12 0 .12|0 .075 0 -.12 .24 -.12 .24 .12 0 .12
slab scale display-cable D@hose-rubber|.01 .022 .114 .12 .126 .12 .126 .18 .114 .18|-|-|-
slab scale display D@display-abs|0 .028 .04 .19 .05 .18 .19 .18 .2 .19 .2 .27 .04 .27|0 .03 .04 .12 .2 .12 .2 .27 .04 .27|0 .03 .04 .12 .2 .12 .2 .27 .04 .27|-
slab scale display-digits C@display-abs|.028 .031 .06 .205 .18 .205 .18 .245 .06 .245|.03 .034 .06 .19 .18 .19 .18 .25 .06 .25|-|-
sail machine machine-feet D@hose-rubber|-.415 -.205 1.795 0 1.855 0 1.855 .012 2.115 .012 2.115 0 2.175 0 2.175 .02 1.795 .02|-|-|-
sail machine machine-housing H@machine-housing|-.43 -.19 1.775 .035 1.79 .02 2.18 .02 2.195 .035 2.195 .27 1.775 .27|-.43 -.19 1.775 0 2.195 0 2.195 .26 1.775 .26|-.43 -.19 1.775 0 2.195 0 2.195 .29 2.155 .33 1.815 .33 1.775 .29|-.43 -.19 1.775 0 2.195 0 2.195 .33 2.13 .396 1.84 .396 1.775 .33
sail machine machine-lid L@machine-housing|-.43 -.19 1.775 .27 2.195 .27 2.195 .305 2.17 .33 1.8 .33 1.775 .305|-.43 -.19 1.775 .26 2.195 .26 2.195 .3 2.165 .33 1.805 .33 1.775 .3|-|-
sail machine machine-handle D@machine-housing|-.322 -.298 1.865 .33 1.885 .33 1.885 .368 1.891 .374 2.079 .374 2.085 .368 2.085 .33 2.105 .33 2.105 .381 2.09 .396 1.88 .396 1.865 .381|-.325 -.295 1.865 .33 1.89 .33 1.89 .371 2.08 .371 2.08 .33 2.105 .33 2.105 .396 1.865 .396|-.33 -.29 1.865 .33 1.905 .33 1.905 .36 2.065 .36 2.065 .33 2.105 .33 2.105 .4 1.865 .4|-
cross machine machine-ports L@brass|-.02 0 .26 -.045 .28 -.045 .28 .045 .26 .045|-.02 0 .25 -.045 .29 -.045 .29 .045 .25 .045|-.03 0 .25 -.045 .29 -.045 .29 .045 .25 .045|-
cross machine machine-gauge-liquid O@display-abs|-.012 0 .2574 -.115 .2826 -.115 .3 -.0976 .3 -.0724 .2826 -.055 .2574 -.055 .24 -.0724 .24 -.0976|-|-|-
cross machine machine-gauge-vapour C@display-abs|-.012 0 .2574 .055 .2826 .055 .3 .0724 .3 .0976 .2826 .115 .2574 .115 .24 .0976 .24 .0724|-|-|-
cross machine machine-fan V@machine-housing|.42 .423 .1086 -.075 .1714 -.075 .215 -.0314 .215 .0314 .1714 .075 .1086 .075 .065 .0314 .065 -.0314|.42 .425 .097 -.08 .163 -.08 .21 -.033 .21 .033 .163 .08 .097 .08 .05 .033 .05 -.033|-|-
""")

for name, w, tone in (("liquid", -.03, "D"), ("vapour", .03, "V")):
    fittings = "".join(f"cross {bone} hose-{name}-fitting-{end} L@brass|{u0} {u1} -.01 {w - .01} .01 {w - .01} .01 {w + .01} -.01 {w + .01}|-|-|-\n" for bone, end, u0, u1 in (("hose-1", "valve", -.004, .03), ("hose-3", "machine", .37, .404)))
    square = lambda r, lift=0: f"{lift - r:g} {w - r:g} {lift + r:g} {w - r:g} {lift + r:g} {w + r:g} {lift - r:g} {w + r:g}"
    s.cut(fittings + f"""
cross hose-1 hose-{name}-1 {tone}@hose-rubber|.03 .4065 {square(.0065)}|0 .409 {square(.009)}|0 .4125 {square(.0125)}|-
cross hose-2 hose-{name}-2 {tone}@hose-rubber|-.0065 .0765 {square(.0065)}|-.009 .079 {square(.009, .003)}|-|-
cross hose-3 hose-{name}-3 {tone}@hose-rubber|-.0065 .37 {square(.0065)}|-.009 .4 {square(.009)}|-.0125 .4 {square(.0125)}|-
""".strip())
s.cut("""
cross hose-2 hose-saddle D@hose-rubber|-|-|-.015 .085 -.013 -.045 .017 -.045 .017 .045 -.013 .045|-
cross hose-1 hose-strand-1 D@hose-rubber|-|-|-|0 .411 -.025 -.03 .025 -.03 .025 .03 -.025 .03
cross hose-3 hose-strand-3 D@hose-rubber|-|-|-|-.01 .4 -.025 -.03 .025 -.03 .025 .03 -.025 .03
""")

GREY, YELLOW = "@grey-enamel", "@yellow-enamel"
for bone in ("cylinder-27-right", "cylinder-27-mid", "cylinder-27-left"):
    vessel(fine, bone, "foot-ring", "D" + GREY, .149, (0, .125), (.045, .125))
    vessel(fine, bone, "shell", "H" + GREY, .149, (.045, .128), (.075, .149), (.425, .149))
    vessel(fine, bone, "shoulder", "O" + YELLOW, .149, (.425, .149), (.465, .128), (.488, .095), (.515, .095))
    cheeks(fine, bone, "V" + YELLOW, .149, .515, .598, .092, .014, .055)
    vessel(fine, bone, "guard-hoop", "O" + YELLOW, .149, (.598, .095), (.613, .095), wall=.018)
    vessel(half, bone, "foot-ring", "D" + GREY, .149, (0, .122), (.06, .14))
    vessel(half, bone, "shell", "H" + GREY, .149, (.06, .149), (.425, .149))
    vessel(half, bone, "shoulder", "O" + YELLOW, .149, (.425, .149), (.482, .1), (.52, .095))
    cheeks(half, bone, "V" + YELLOW, .149, .52, .613, .095, .025, .055)
    vessel(coarse, bone, "shell", "H" + GREY, .149, (0, .145), (.425, .149))
    vessel(coarse, bone, "shoulder", "O" + YELLOW, .149, (.425, .149), (.49, .095))
    vessel(coarse, bone, "guard", "V" + YELLOW, .149, (.49, .095), (.613, .095), wall=.03)
    vessel(speck, bone, "shell", "H" + GREY, .149, (0, .149), (.425, .149))
    vessel(speck, bone, "cap", "O" + YELLOW, .149, (.425, .125), (.613, .095))
for bone, guard, hoop, cap in (("cylinder-12-service", "C", "C", "C"), ("cylinder-12-mid", "V", "O", "O"), ("cylinder-12-left", "V", "O", "O")):
    vessel(fine, bone, "foot-ring", "D" + GREY, .114, (0, .1), (.04, .1))
    vessel(fine, bone, "shell", "L" + GREY, .114, (.04, .102), (.06, .114), (.345, .114))
    vessel(fine, bone, "shoulder", "O" + YELLOW, .114, (.345, .114), (.377, .1), (.392, .085), (.41, .085))
    cheeks(fine, bone, guard + YELLOW, .114, .41, .501, .082, .014, .05)
    vessel(fine, bone, "guard-hoop", hoop + YELLOW, .114, (.501, .085), (.516, .085), wall=.016)
    vessel(half, bone, "foot-ring", "D" + GREY, .114, (0, .098), (.05, .108))
    vessel(half, bone, "shell", "L" + GREY, .114, (.05, .114), (.345, .114))
    vessel(half, bone, "shoulder", "O" + YELLOW, .114, (.345, .114), (.386, .09), (.415, .085))
    cheeks(half, bone, guard + YELLOW, .114, .415, .516, .085, .025, .05)
    vessel(coarse, bone, "shell", "L" + GREY, .114, (0, .111), (.345, .114))
    vessel(coarse, bone, "shoulder", "O" + YELLOW, .114, (.345, .114), (.395, .085))
    vessel(coarse, bone, "guard", guard + YELLOW, .114, (.395, .085), (.516, .085), wall=.028)
    vessel(speck, bone, "shell", "L" + GREY, .114, (0, .114), (.345, .114))
    vessel(speck, bone, "cap", cap + YELLOW, .114, (.345, .1), (.516, .085))

for bone in ("cylinder-27-right", "cylinder-27-mid", "cylinder-27-left"):
    s.cut(f"""
facet {bone} {bone}-valve-liquid L@brass|-.043 -.017 .136 .515 .162 .515 .162 .537 .204 .537 .204 .553 .162 .553 .162 .57 .136 .57|-|-|-
facet {bone} {bone}-valve-vapour L@brass|.017 .043 .136 .515 .162 .515 .162 .537 .204 .537 .204 .553 .162 .553 .162 .57 .136 .57|-|-|-
slab {bone} {bone}-wheel-liquid C@handwheel-plastic|.57 .585 .127 -.0391 .1399 -.052 .1581 -.052 .171 -.0391 .171 -.0209 .1581 -.008 .1399 -.008 .127 -.0209|-|-|-
slab {bone} {bone}-wheel-vapour O@handwheel-plastic|.57 .585 .127 .0209 .1399 .008 .1581 .008 .171 .0209 .171 .0391 .1581 .052 .1399 .052 .127 .0391|-|-|-
slab {bone} {bone}-valves L@brass|-|.52 .565 .134 -.052 .184 -.052 .184 .052 .134 .052|-|-
slab {bone} {bone}-valve-block D@brass|-|-|.49 .585 .114 -.045 .184 -.045 .184 .045 .114 .045|-
slab {bone} {bone}-wheels C@handwheel-plastic|-|.565 .59 .124 -.05 .174 -.05 .174 .05 .124 .05|-|-
""")
for bone, light in (("cylinder-12-service", "O"), ("cylinder-12-mid", "C"), ("cylinder-12-left", "C")):
    s.cut(f"""
facet {bone} {bone}-valve-liquid L@brass|-.043 -.017 .101 .41 .127 .41 .127 .437 .169 .437 .169 .453 .127 .453 .127 .47 .101 .47|-|-|-
facet {bone} {bone}-valve-vapour L@brass|.017 .043 .101 .41 .127 .41 .127 .437 .169 .437 .169 .453 .127 .453 .127 .47 .101 .47|-|-|-
slab {bone} {bone}-wheel-liquid C@handwheel-plastic|.47 .485 .092 -.0391 .1049 -.052 .1231 -.052 .136 -.0391 .136 -.0209 .1231 -.008 .1049 -.008 .092 -.0209|-|-|-
slab {bone} {bone}-wheel-vapour O@handwheel-plastic|.47 .485 .092 .0209 .1049 .008 .1231 .008 .136 .0209 .136 .0391 .1231 .052 .1049 .052 .092 .0391|-|-|-
slab {bone} {bone}-valves L@brass|-|.415 .465 .099 -.048 .149 -.048 .149 .048 .099 .048|-|-
slab {bone} {bone}-valve-block D@brass|-|-|.395 .485 .084 -.04 .144 -.04 .144 .04 .084 .04|-
slab {bone} {bone}-wheels {light}@handwheel-plastic|-|.465 .49 .089 -.046 .139 -.046 .139 .046 .089 .046|-|-
""")

s.cut("""
cross cylinder-12-service cylinder-12-service-label O@grey-enamel|.228 .23 .17 -.04 .17 .034 .222 .034 .25 .012 .25 -.04|.228 .232 .15 -.045 .15 .045 .22 .045 .25 .01 .25 -.045|-|-
cross cylinder-12-mid cylinder-12-mid-label O@grey-enamel|.228 .23 .19 -.036 .175 -.01 .188 .038 .25 .038 .25 -.036|.228 .232 .18 -.045 .16 0 .18 .045 .25 .045 .25 -.045|-|-
cross cylinder-12-left cylinder-12-left-label O@grey-enamel|.228 .23 .165 -.038 .165 .038 .205 .038 .222 .016 .25 .01 .25 -.038|.228 .232 .15 -.045 .15 .045 .2 .045 .25 .005 .25 -.045|-|-
cross cylinder-12-service cylinder-12-service-scuff D@grey-enamel|.228 .23 .075 -.03 .115 .03 .128 .03 .088 -.03|-|-|-
cross cylinder-12-mid cylinder-12-mid-scuff D@grey-enamel|.228 .23 .11 -.036 .08 .02 .093 .02 .123 -.036|-|-|-
cross cylinder-12-left cylinder-12-left-scuff D@grey-enamel|.228 .23 .07 -.01 .125 .036 .138 .036 .083 -.01|-|-|-
cross cylinder-12-mid cylinder-12-mid-paint-run O@yellow-enamel|.228 .23 .345 -.044 .345 .044 .33 .044 .322 .028 .333 .012 .318 -.008 .33 -.026 .326 -.044|-|-|-
facet cylinder-12-service cylinder-12-service-label-side O@grey-enamel|-.116 -.114 .074 .19 .15 .19 .15 .262 .1 .262 .074 .24|-.118 -.114 .07 .18 .158 .18 .158 .262 .1 .262 .07 .23|-|-
facet cylinder-27-right cylinder-27-right-paint-run O@yellow-enamel|-.151 -.149 .09 .425 .09 .4 .108 .392 .128 .408 .15 .386 .172 .404 .19 .396 .208 .425|-.153 -.149 .09 .425 .09 .39 .13 .405 .16 .38 .208 .425|-|-
facet cylinder-27-right cylinder-27-right-scuff D@grey-enamel|-.151 -.149 .1 .1 .185 .16 .185 .176 .1 .116|-.153 -.149 .1 .1 .19 .16 .19 .185 .1 .125|-|-
facet cylinder-12-service cylinder-12-service-guard-chip D@yellow-enamel|-.084 -.082 .114 .501 .147 .501 .147 .462 .13 .474 .124 .49|-|-|-
""")

s.finish(
    ["Six used refrigerant recovery cylinders in a steel cylinder frame: octagonal navy hulls under holo caps, each open guard with its twin valves inside; the bottle that is taken out, weighed and filled carries a cyan guard, the chain is one magenta line across the open front.",
     "Sechs gebrauchte Kältemittel-Recyclingflaschen in einer Flaschenpalette: achteckige marineblaue Körper unter Holo-Kappen, in jedem offenen Schutzkragen die zwei Ventile; die Flasche, die herausgenommen, gewogen und gefüllt wird, trägt einen zyanblauen Kragen, die Kette ist eine magentafarbene Linie vor der offenen Front.",
     "Three tall bottles, twice as high as wide, stand behind three that reach to their shoulders; the cap takes the upper third of each, and the frame clears the tallest guard by a tenth of its height.",
     "Drei hohe Flaschen, doppelt so hoch wie breit, stehen hinter dreien, die ihnen bis zur Schulter reichen; die Kappe nimmt das obere Drittel jeder Flasche ein, und der Rahmen lässt über dem höchsten Kragen ein Zehntel seiner Höhe frei."],
    [["Front post and top rail of a side as one bent plate with 45° corners on the rear post, runners as open channels; every bottle a foot, a hull and a stepped shoulder on the octagon, two folded guard plates under one hoop, two valve bodies with their ports and a cyan and a holo handwheel. Traces: torn labels, dark scuffs, ragged holo paint edges, a chipped guard corner, rust fields on post and runner.",
      "Vorderer Pfosten und Obergurt einer Seite als eine geknickte Platte mit 45°-Ecken auf dem hinteren Pfosten, Kufen als offene Profile; jede Flasche aus Fuss, Körper und gestufter Schulter auf dem Achteck, zwei gefaltete Kragenbleche unter einem Bügel, zwei Ventilkörper mit Anschluss und ein zyanblaues und ein Holo-Handrad. Spuren: abgerissene Etiketten, dunkle Schrammen, ausgefranste Holo-Lackkanten, eine abgeplatzte Kragenecke, Rostfelder an Pfosten und Kufe.",
      "Tread pattern, chain links, test stamps, dip tubes and the roundness of the bottles.",
      "Tränenmuster, Kettenglieder, Prüfstempel, Steigrohre und die Rundung der Flaschen."],
     ["Each guard as two plates of 25 mm without a hoop, the valves as one block under one light bar, foot and lower bend as one tapered tier, machine without gauges and feet; labels, paint edge and one scuff grow.",
      "Jeder Kragen als zwei Bleche von 25 mm ohne Bügel, die Ventile als ein Block unter einem Lichtbalken, Fuss und untere Rundung als eine verjüngte Stufe, das Gerät ohne Manometer und Füsse; Etiketten, Lackkante und eine Schramme wachsen.",
      "Hoops, single handwheels, hose fittings, display cable, scuffs of the front row, chip and runner rust.",
      "Bügel, einzelne Handräder, Schlauchverschraubungen, Anzeigekabel, Schrammen der vorderen Reihe, Abplatzung und Rost der Kufe."],
     ["Each bottle one hull, one sloping shoulder and one open octagonal collar around a valve block; frame members 50 mm, chain 40 mm, both hoses 25 mm with one saddle over the rail, forks as plain angles.",
      "Jede Flasche ein Körper, eine schräge Schulter und ein offener achteckiger Kragen um einen Ventilblock; Rahmenstäbe 50 mm, Kette 40 mm, beide Schläuche 25 mm mit einem Sattel über dem Riegel, die Gabel als glatte Winkel.",
      "Foot rings, hand openings of the guards, all marks of wear, display digits and fan.",
      "Fussringe, Grifföffnungen der Kragen, alle Gebrauchsspuren, Anzeigeziffern und Lüfter."],
     ["Base slab, two arches and one rear rail of 75 mm, the chain as a 75 mm magenta bar; each bottle an octagonal hull with one tapering cap set back on it, five in holo and one in cyan; both hoses one strand of 50 mm, forks 75 mm.",
      "Bodenplatte, zwei Bögen und ein hinterer Riegel von 75 mm, die Kette als 75 mm hoher magentafarbener Balken; jede Flasche ein achteckiger Körper mit einer zurückgesetzten, verjüngten Kappe, fünf in Holo und eine in Zyan; beide Schläuche ein Strang von 50 mm, die Gabel 75 mm.",
      "Open guards, valves, middle rails, display, machine handle, short middle piece of the hoses.",
      "Offene Kragen, Ventile, mittlere Riegel, Anzeige, Gerätegriff, kurzes Mittelstück der Schläuche."]])
fine_lines(s, {50: .12, 100: .09, 200: .07, 500: .04}, {50: .1, 100: .08, 200: .06, 500: .04})
paint_order(s)
