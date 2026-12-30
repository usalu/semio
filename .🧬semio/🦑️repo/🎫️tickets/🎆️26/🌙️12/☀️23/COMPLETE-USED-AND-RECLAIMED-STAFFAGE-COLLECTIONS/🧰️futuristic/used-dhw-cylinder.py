"""🛢️ A used hot water cylinder strapped on its pallet: an octagonal navy hull, dark below and pale above like the water it stratified, under a dark crown that floats on a cyan ring; low at the front the open flange glows round its black bore with the holo lid swung aside, one magenta strap girds the hull.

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

CASING, STEEL = "casing-sheet", "flange-steel"
eight = lambda a, b, r: " ".join(f"{r4(p):g} {r4(q):g}" for p, q in octa(a, b, r))


def collar(sheet, bone, sid, swatch, material, u0, u1, outer, inner, open_view, at=(0, 0), pierced=()):
    """⭕ An octagonal plate about `at` on the axis of its bone from `u0` to `u1`, open where `inner` and each `pierced` (centre, centre, half width) cut through it; the view that looks along the axis shows the openings, the other two its outline."""
    ring = octa(*at, outer)
    gaps = ([octa(*at, inner)] if inner else []) + [octa(*hole) for hole in pierced]
    order = sheet._order(bone, [[u, a, b] for u in (u0, u1) for a, b in ring], 0)
    sheet._solid(bone, sid, swatch, material, "body", {"kind": "extrude", "plane": "yz", "profile": [[r4(a), r4(b)] for a, b in ring], "holes": [[[r4(a), r4(b)] for a, b in gap[::-1]] for gap in gaps], "from": u0, "to": u1})
    placed = {"solid": {"kind": "extruded", "sweep": "u", "z0": u0, "z1": u1}}
    path = lambda points: "M " + " L ".join(f"{r4(a)} {r4(b)}" for a, b in points) + " Z"
    sheet._shape(bone, sid, swatch, "body", order, {"kind": "path", "d": " ".join(map(path, [ring, *gaps])), **placed}, open_view)
    sheet._shape(bone, sid, swatch, "body", order, {"kind": "poly", "points": [[r4(a), r4(b)] for a, b in ring], "closed": True, **placed}, "efp".replace(open_view, ""))


def vessel(sheet, sid, swatch, material, *tiers):
    """🛢️ An upright octagonal body about the axis of the bone `tank`: `tiers` are (height above the deck, half width) from foot to crown; the plan shows the octagon, elevation and front its outline."""
    for i, ((u0, r0), (u1, r1)) in enumerate(zip(tiers, tiers[1:])):
        big = max(r0, r1)
        taper = {} if r0 == r1 else {"taperTo": [r4(r0 / big), r4(r1 / big)]}
        sheet._solid("tank", f"{sid}-{i}" if i else sid, swatch, material, "body", {"kind": "extrude", "plane": "yz", "profile": [[r4(a), r4(b)] for a, b in octa(0, 0, big)], "from": u0, "to": u1, **taper})
    big = max(r for _, r in tiers)
    order = sheet._order("tank", [[u, a * r, b * r] for u, r in tiers for a in (-1, 1) for b in (-1, 1)], 0)
    outline = [[u, -r] for u, r in tiers] + [[u, r] for u, r in reversed(tiers)]
    for view, points, sweep, z0, z1 in (("e", outline, "w", -big, big), ("f", outline, "v", -big, big), ("p", octa(0, 0, big), "u", tiers[0][0], tiers[-1][0])):
        sheet._shape("tank", sid, swatch, "body", order, {"kind": "poly", "points": [[r4(a), r4(b)] for a, b in points], "closed": True, "solid": {"kind": "extruded", "sweep": sweep, "z0": z0, "z1": z1}}, view)


s = Plant("used-dhw-cylinder", CASING, STEEL, "🧱️components")
fine, half, coarse, speck = s.sheets

s.cut("""
sail pallet skid-right D@pallet-pine|-.4 -.3 -.6 .01 -.59 0 .59 0 .6 .01 .6 .1 .455 .1 .455 .022 .0725 .022 .0725 .1 -.0725 .1 -.0725 .022 -.455 .022 -.455 .1 -.6 .1|-.4 -.3 -.6 0 .6 0 .6 .1 .44 .1 .44 .025 .08 .025 .08 .1 -.08 .1 -.08 .025 -.44 .025 -.44 .1 -.6 .1|-.4 -.3 -.6 .03 -.57 0 .57 0 .6 .03 .6 .1 -.6 .1|-
sail pallet skid-middle D@pallet-pine|-.0725 .0725 -.6 .01 -.59 0 .59 0 .6 .01 .6 .1 .455 .1 .455 .022 .0725 .022 .0725 .1 -.0725 .1 -.0725 .022 -.455 .022 -.455 .1 -.6 .1|-.0725 .0725 -.6 0 .6 0 .6 .1 .44 .1 .44 .025 .08 .025 .08 .1 -.08 .1 -.08 .025 -.44 .025 -.44 .1 -.6 .1|-.0725 .0725 -.6 .03 -.57 0 .57 0 .6 .03 .6 .1 -.6 .1|-
sail pallet skid-left D@pallet-pine|.3 .4 -.6 .01 -.59 0 .59 0 .6 .01 .6 .1 .455 .1 .455 .022 .0725 .022 .0725 .1 -.0725 .1 -.0725 .022 -.455 .022 -.455 .1 -.6 .1|.3 .4 -.6 0 .6 0 .6 .1 .44 .1 .44 .025 .08 .025 .08 .1 -.08 .1 -.08 .025 -.44 .025 -.44 .1 -.6 .1|.3 .4 -.6 .03 -.57 0 .57 0 .6 .03 .6 .1 -.6 .1|-
slab pallet stringer-rear D@pallet-pine|.1 .122 0 -.39 .01 -.4 .135 -.4 .145 -.39 .145 .39 .135 .4 .01 .4 0 .39|-|-|-
slab pallet stringer-middle D@pallet-pine|.1 .122 .5275 -.4 .6725 -.4 .6725 -.39 .6725 .4 .5275 .4 .5275 -.39|-|-|-
slab pallet stringer-front D@pallet-pine|.1 .122 1.055 -.39 1.065 -.4 1.19 -.4 1.2 -.39 1.2 .39 1.19 .4 1.065 .4 1.055 .39|-|-|-
slab pallet board-1 H@pallet-pine|.122 .144 0 -.385 .015 -.4 1.185 -.4 1.2 -.385 1.2 -.255 0 -.255|.1 .144 0 -.38 .02 -.4 1.18 -.4 1.2 -.38 1.2 -.255 0 -.255|-|-
slab pallet board-2 L@pallet-pine|.122 .144 0 -.21375 1.2 -.21375 1.2 -.11375 0 -.11375 0 -.14 .075 -.158 0 -.17|-|-|-
slab pallet board-3 H@pallet-pine|.122 .144 0 -.0725 1.2 -.0725 1.2 .0625 1.19 .0725 .01 .0725 0 .0625|.1 .144 0 -.21 1.2 -.21 1.2 .02 1.12 .045 1.2 .07 1.2 .21 0 .21|-|-
slab pallet board-4 L@pallet-pine|.122 .144 0 .11375 1.2 .11375 1.2 .14 1.11 .165 1.2 .18 1.2 .21375 0 .21375|-|-|-
slab pallet board-5 H@pallet-pine|.122 .144 0 .255 1.2 .255 1.2 .385 1.185 .4 .015 .4 0 .385|.1 .144 0 .255 1.2 .255 1.2 .38 1.18 .4 .02 .4 0 .38|-|-
slab pallet deck L@pallet-pine|-|-|.1 .144 0 -.36 .04 -.4 1.16 -.4 1.2 -.36 1.2 .36 1.16 .4 .04 .4 0 .36|0 .144 0 -.34 .06 -.4 1.14 -.4 1.2 -.34 1.2 .34 1.14 .4 .06 .4 0 .34
slab anode anode-rod O@magnesium|.008 .032 -.0125 -.165 .0125 -.165 .0125 -.06 .007 -.045 .0125 -.03 .0125 .04 .008 .06 .01 .17 .004 .19 .004 .3 -.004 .3 -.004 .19 -.008 .18 -.01 .1 -.005 .085 -.0125 .06|0 .03 -.02 -.2 .02 -.2 .02 -.16 .013 -.16 .013 .06 .0075 .08 .0075 .3 -.0075 .3 -.0075 .13 -.013 .11 -.013 -.16 -.02 -.16|-|-
""")
s.cut(f"""
sail anode anode-head L@magnesium|-.2 -.165 {eight(.47, .164, .02)}|-|-|-
facet strap-leg-l strap-leg-l-band M@webbing|-.025 .025 0 0 1.0817 0 1.0817 -.0125 .0085 -.0125|-.025 .025 0 0 1.0817 0 1.0817 -.025 .017 -.025|-|-
facet strap-leg-r strap-leg-r-band M@webbing|-.025 .025 0 0 .0085 .0125 1.0817 .0125 1.0817 0|-.025 .025 0 0 .017 .025 1.0817 .025 1.0817 0|-|-
facet strap-leg-r ratchet L@zinc-steel|-.03 .03 .3 .0125 .42 .0125 .42 .024 .39 .036 .33 .036 .3 .024|-.032 .032 .29 .025 .43 .025 .43 .032 .4 .045 .32 .045 .29 .032|-|-
""")
collar(fine, "strap-hoop", "strap-hoop-band", "magenta", "webbing", .9, .95, .313, .3005, "p")
collar(half, "strap-hoop", "strap-hoop-band", "magenta", "webbing", .9, .95, .325, .3005, "p")
collar(coarse, "strap-hoop", "strap-hoop-band", "magenta", "webbing", .89, .95, .35, .3005, "p")
collar(speck, "strap-hoop", "strap-hoop-band", "magenta", "webbing", .87, .97, .36, .3005, "p")

PLASTIC, ZINC = "cover-plastic", "zinc-steel"
vessel(fine, "standing-ring", "hull-deep", PLASTIC, (0, .21), (.015, .22), (.05, .22))
vessel(fine, "casing-lower", "hull", CASING, (.05, .3), (.9, .3))
vessel(fine, "strap-rub", "holo", CASING, (.9, .298), (.95, .298))
vessel(fine, "casing-upper", "hull-lift", CASING, (.95, .3), (1.625, .3))
vessel(fine, "crown-light", "cyan", CASING, (1.625, .3), (1.66, .3))
vessel(fine, "crown", "hull-deep", PLASTIC, (1.66, .28), (1.695, .274), (1.72, .235))
vessel(fine, "crown-plate", "hull", PLASTIC, (1.72, .17), (1.726, .17))
vessel(fine, "outlet", "cyan", ZINC, (1.726, .024), (1.75, .024))
vessel(half, "standing-ring", "hull-deep", PLASTIC, (0, .22), (.05, .22))
vessel(half, "casing-lower", "hull", CASING, (.05, .3), (.925, .3))
vessel(half, "casing-upper", "hull-lift", CASING, (.925, .3), (1.62, .3))
vessel(half, "crown-light", "cyan", CASING, (1.62, .3), (1.665, .3))
vessel(half, "crown", "hull-deep", PLASTIC, (1.665, .272), (1.695, .266), (1.72, .22))
vessel(half, "outlet", "cyan", ZINC, (1.72, .03), (1.75, .03))
vessel(coarse, "standing-ring", "hull-deep", PLASTIC, (0, .22), (.05, .22))
vessel(coarse, "casing-lower", "hull", CASING, (.05, .3), (.925, .3))
vessel(coarse, "casing-upper", "hull-lift", CASING, (.925, .3), (1.605, .3))
vessel(coarse, "crown-light", "cyan", CASING, (1.605, .3), (1.665, .3))
vessel(coarse, "crown", "hull-deep", PLASTIC, (1.665, .255), (1.72, .21))
vessel(coarse, "outlet", "cyan", ZINC, (1.72, .045), (1.75, .045))
vessel(speck, "casing-lower", "hull", CASING, (0, .3), (1.6, .3))
vessel(speck, "crown-light", "cyan", CASING, (1.6, .3), (1.69, .3))
vessel(speck, "crown", "hull-deep", PLASTIC, (1.69, .235), (1.75, .2))

s.cut("""
slab tank dent H|-.302 -.3 1.46 -.09 1.5 -.055 1.485 -.01 1.43 -.03 1.42 -.07|-.304 -.3 1.45 -.1 1.51 -.05 1.49 .01 1.41 -.03|-|-
slab tank flange-lime O|-.302 -.3 .25 -.05 .25 .05 .15 .042 .172 .02 .075 .006 .128 -.012 .105 -.03 .16 -.044|-.304 -.3 .25 -.055 .25 .055 .14 .045 .17 .015 .07 -.01 .15 -.045|-|-
sail tank label O|-.302 -.3 -.095 1.5 -.095 1.64 .055 1.64 .055 1.545 .02 1.53 .035 1.5|-.304 -.3 -.1 1.49 -.1 1.645 .065 1.645 .065 1.555 .01 1.49|-|-
sail tank lime-circulation O|-.302 -.3 -.024 1.244 .024 1.244 .02 1.16 .008 1.175 .002 1.11 -.01 1.17 -.022 1.15|-|-|-
sail tank lime-flow O|-.302 -.3 -.024 .944 .024 .944 .022 .85 .006 .875 -.006 .76 -.014 .86 -.024 .84|-.304 -.3 -.03 .944 .03 .944 .03 .85 0 .75 -.03 .83|-|-
sail tank lime-return O|-.302 -.3 -.024 .444 .024 .444 .018 .36 .004 .385 -.008 .325 -.022 .37|-|-|-
slab tank scratch-front-low O|-.302 -.3 .6 .05 .69 .085 .76 .1 .68 .068|-|-|-
slab tank scratch-front-high O|-.302 -.3 1.05 -.1 1.105 -.06 1.15 -.04 1.095 -.08|-|-|-
sail tank scratch-side-low O|-.302 -.3 -.1 .7 -.063 .628 -.04 .56 -.079 .636|-|-|-
sail tank scratch-side-high O|-.302 -.3 .05 1.33 .0846 1.361 .11 1.4 .0754 1.369|-|-|-
""")
for name, y in (("cold-inlet", .264), ("coil-return", .444), ("coil-flow", .944), ("circulation", 1.244)):
    s.cut(f"""
sail tank stub-{name} D@zinc-steel|-.335 -.3 {eight(0, y, .017)}|-|-|-
sail tank cap-{name} C@zinc-steel|-.36 -.335 {eight(0, y, .024)}|-.36 -.3 {eight(0, y, .027)}|-|-
sail tank cap-{name} O@zinc-steel|-|-|-.36 -.3 {eight(0, y, .033)}|-
""")

collar(fine, "flange", "flange-neck", "hull-lift", STEEL, .03, .073, .07, .055, "f")
collar(fine, "flange", "flange-rim", "cyan", STEEL, .073, .09, .09, .055, "f", pierced=[(.0725, 0, .008), (.0513, -.0513, .008), (0, -.0725, .008), (-.0513, -.0513, .008), (-.0725, 0, .008), (-.0513, .0513, .008), (.0513, .0513, .008)])
collar(fine, "cover", "lid", "holo", STEEL, 0, .012, .09, 0, "f", (0, .075), [(.0725, .075, .008), (.0513, .1263, .008), (0, .1475, .008), (-.0513, .1263, .008), (-.0725, .075, .008), (-.0513, .0237, .008), (.0513, .0237, .008)])
collar(half, "flange", "flange-rim", "cyan", STEEL, .03, .09, .09, .055, "f")
collar(coarse, "flange", "flange-rim", "cyan", STEEL, .03, .09, .095, .05, "f")
collar(speck, "flange", "flange-rim", "cyan", STEEL, .03, .09, .115, .06, "f")
s.cut(f"""
cross flange bore D@tank-inside|.03 .036 {eight(0, 0, .055)}|.03 .036 {eight(0, 0, .055)}|.03 .036 {eight(0, 0, .05)}|.03 .04 {eight(0, 0, .06)}
cross flange bore-crust O|.036 .066 -.054 -.022 -.054 .022 -.034 .034 -.026 .016 -.038 .004 -.03 -.012 -.036 -.032|-|-|-
cross cover lid O|-|0 .015 {eight(0, .075, .09)}|0 .03 {eight(0, .08, .09)}|0 .04 {eight(0, .075, .09)}
cross cover lid-rust V|.012 .014 -.06 .09 -.03 .135 .02 .13 .045 .1 .01 .085 -.02 .055 -.05 .06|.015 .019 -.055 .07 -.03 .13 .035 .125 .02 .07 -.02 .05|-|-
cross cover lid-bolt D@zinc-steel|.012 .02 {eight(0, 0, .011)}|-|-|-
cross dial dial-case D@zinc-steel|0 .015 {eight(0, 0, .04)}|-|-|-
cross dial dial-face C@zinc-steel|.015 .02 {eight(0, 0, .027)}|0 .02 {eight(0, 0, .04)}|-|-
""")

s.cut(f"""
sail truck rail-right V@truck-steel|-.185 -.155 -1.025 .01 -1.015 0 -.995 0 -.995 1.158 -1.025 1.158|-.185 -.155 -1.025 0 -.995 0 -.995 1.188 -1.15 1.188 -1.15 1.158 -1.025 1.158|-|-
sail truck rail-left V@truck-steel|.155 .185 -1.025 .01 -1.015 0 -.995 0 -.995 1.158 -1.025 1.158|.155 .185 -1.025 0 -.995 0 -.995 1.188 -1.15 1.188 -1.15 1.158 -1.025 1.158|-|-
sail truck grip-right D@tyre-rubber|-.187 -.153 -1.15 1.163 -1.145 1.158 -.995 1.158 -.995 1.178 -1.005 1.188 -1.145 1.188 -1.15 1.183|-|-.215 -.16 -1.15 1.138 -1.025 1.138 -1.025 1.188 -1.15 1.188|-
sail truck grip-left D@tyre-rubber|.153 .187 -1.15 1.163 -1.145 1.158 -.995 1.158 -.995 1.178 -1.005 1.188 -1.145 1.188 -1.15 1.183|-|.16 .215 -1.15 1.138 -1.025 1.138 -1.025 1.188 -1.15 1.188|-
sail truck bar-low H@truck-steel|-.185 .185 -.995 .258 -.98 .268 -.98 .288 -.995 .298|-.185 .185 -.995 .258 -.98 .258 -.98 .308 -.995 .308|-|-
sail truck bar-middle H@truck-steel|-.185 .185 -.995 .628 -.98 .638 -.98 .658 -.995 .668|-|-|-
sail truck bar-high H@truck-steel|-.185 .185 -.995 1.008 -.98 1.018 -.98 1.038 -.995 1.048|-.185 .185 -.995 .988 -.98 .988 -.98 1.038 -.995 1.038|-|-
slab truck frame V@truck-steel|-|-|-.04 .005 -.108 -.21 1.08 -.21 1.08 .21 -.108 .21 -.108 .16 .94 .16 .94 -.16 -.108 -.16|-.04 .035 -.05 -.205 1.02 -.205 1.08 -.145 1.08 .145 1.02 .205 -.05 .205
sail truck toe L@truck-steel|-.185 .185 -.995 0 -.69 0 -.68 .006 -.68 .0125 -.995 .0125|-.185 .185 -.995 0 -.68 0 -.68 .02 -.995 .02|-.21 .21 -.98 0 -.68 0 -.68 .03 -.98 .03|-
sail truck axle L@zinc-steel|-.215 .215 {eight(-1.02, .108, .0125)}|-|-|-
sail truck hub-right O@zinc-steel|-.268 -.215 {eight(-1.02, .108, .04)}|-|-|-
sail truck hub-left O@zinc-steel|.215 .268 {eight(-1.02, .108, .04)}|-|-|-
sail truck hubs O@zinc-steel|-|-.269 .269 {eight(-1.02, .108, .035)}|-.273 .273 {eight(-1.02, .108, .045)}|-
sail truck wheel-right D@tyre-rubber|-|-|-|-.28 -.205 {eight(-1.02, .108, .0997)}
sail truck wheel-left D@tyre-rubber|-|-|-|.205 .28 {eight(-1.02, .108, .0997)}
""")
for sheet, inner in ((fine, .04), (half, .035), (coarse, .045)):
    sheet.ring("truck", "tyre-right", "hull-deep", (0, 0), .108, inner, -.265, -.215, mat="tyre-rubber", role="body")
    sheet.ring("truck", "tyre-left", "hull-deep", (0, 0), .108, inner, .215, .265, mat="tyre-rubber", role="body")

s.finish(
    ["A used 300 l hot water cylinder upright on its pallet: an octagonal navy hull, dark below and pale above like the water it stratified, its dark crown floating on a cyan ring; low at the front the opened flange glows round a black bore with the lid swung aside, and one magenta strap girds the hull.",
     "Ein gebrauchter 300-l-Warmwasserspeicher aufrecht auf seiner Palette: ein achteckiger marineblauer Körper, unten dunkel und oben hell wie das geschichtete Wasser, die dunkle Haube schwebt auf einem zyanblauen Ring; unten vorne leuchtet der geöffnete Flansch um eine schwarze Öffnung mit weggedrehtem Deckel, ein magentafarbener Gurt umspannt den Körper.",
     "Three times as tall as wide and half the length of its pallet; the strap divides the hull at half its height, the flange is as wide as a third of the hull and sits at a sixth of its height, the hand truck behind reaches to two thirds.",
     "Dreimal so hoch wie breit und halb so lang wie die Palette; der Gurt teilt den Körper auf halber Höhe, der Flansch ist knapp ein Drittel so breit wie der Körper und sitzt auf einem Sechstel der Höhe, die Sackkarre dahinter reicht bis auf zwei Drittel."],
    [["Hull of two octagonal shells with the paler rub band of the strap between them, a stepped crown with a cyan outlet cap; flange neck and rim as open rings before a recessed black bore, seven empty bolt holes cut through the rim and seven through the lid; pallet runners cut from one plate each, two boards with split ends; strap 12.5 mm thick. Traces: lime crust in the bore, lime runs under flange and three caps, rust on the lid, four scratches as holo slivers on the front and the right side of the casing, torn label, dent, spent anode eaten to its core.",
      "Körper aus zwei achteckigen Schalen mit der helleren Scheuerspur des Gurtes dazwischen, gestufte Haube mit zyanblauer Auslaufkappe; Flanschhals und Flanschrand als offene Ringe vor einer zurückliegenden schwarzen Öffnung, sieben leere Schraubenlöcher durch den Rand und sieben durch den Deckel geschnitten; Palettenkufen je aus einer Platte geschnitten, zwei Bretter mit gespaltenen Enden; Gurt 12,5 mm dick. Spuren: Kalkkruste in der Öffnung, Kalkläufe unter Flansch und drei Kappen, Rost am Deckel, vier Kratzer als Holo-Splitter vorne und rechts auf dem Mantel, abgerissenes Etikett, Beule, bis auf den Kern verbrauchte Anode.",
      "The dial's needle, seam of the sheet, webbing texture and the roundness of the cylinder.",
      "Zeiger des Thermometers, Blechnaht, Gurtgewebe und die Rundung des Speichers."],
     ["The two shells meet under the strap, stubs and caps as one cyan block each, flange as one open ring, dial as one light; three deck plates, anode one stepped plate, truck rails bent into their grips, two cross bars; strap 25 mm thick.",
      "Die zwei Schalen stossen unter dem Gurt zusammen, Stutzen und Kappen als je ein zyanblauer Block, Flansch als ein offener Ring, Thermometer als ein Licht; drei Deckplatten, Anode eine gestufte Platte, Karrenholme in die Griffe gebogen, zwei Querstege; Gurt 25 mm dick.",
      "Rub band, bolt holes, scratches, lime crust, two of the lime runs, pivot bolt, middle cross bar, stringers of the pallet.",
      "Scheuerspur, Schraubenlöcher, Kratzer, Kalkkruste, zwei der Kalkläufe, Drehbolzen, mittlerer Quersteg, Querbretter der Palette."],
     ["Two hull shells, a 60 mm light ring and a pitched crown; the open flange ring 45 mm wide with its black bore, the lid 30 mm; the strap one magenta hoop 50 mm proud of the hull; caps 66 mm; pallet a deck on three runners; truck one arched frame with grips, toe plate and two tyres.",
      "Zwei Körperschalen, ein Lichtring von 60 mm und eine geneigte Haube; der offene Flanschring 45 mm breit mit schwarzer Öffnung, der Deckel 30 mm; der Gurt ein magentafarbener Reif, 50 mm vor dem Körper; Kappen 66 mm; Palette ein Deck auf drei Kufen; Karre ein Bügelrahmen mit Griffen, Schaufel und zwei Reifen.",
      "The two legs of the strap and its ratchet, anode, dial and every mark of wear.",
      "Die zwei Schenkel des Gurtes und die Ratsche, Anode, Thermometer und alle Gebrauchsspuren."],
     ["One octagonal hull, a 90 mm cyan ring and a set-back crown; the open flange a cyan ring 230 mm across round its black bore with the holo lid beside it, the strap a magenta hoop 100 mm high; the pallet one chamfered slab, the truck one plate between two wheel blocks.",
      "Ein achteckiger Körper, ein zyanblauer Ring von 90 mm und eine zurückgesetzte Haube; der offene Flansch ein zyanblauer Ring von 230 mm um die schwarze Öffnung mit dem Holo-Deckel daneben, der Gurt ein magentafarbener Reif von 100 mm Höhe; die Palette eine gefaste Platte, die Karre eine Platte zwischen zwei Radblöcken.",
      "Caps, outlet, the legs of the strap, anode, dial, grips, toe plate and every mark of wear.",
      "Kappen, Auslauf, Schenkel des Gurtes, Anode, Thermometer, Griffe, Schaufel und alle Gebrauchsspuren."]])
fine_lines(s, {50: .12, 100: .09, 200: .07, 500: .04}, {50: .1, 100: .08, 200: .06, 500: .04})
paint_order(s)
