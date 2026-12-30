"""🛁 A roll-top cast-iron bath lies upside down on two bearers, its claw feet in a crate: faceted hull under a cyan rim ring, brass waste tail as a light, the enamel chip in magenta.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import re
import sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from bench_c import r4
import engine
from fine_lines import fine_lines
from paint_order import paint_order

LENGTH = 1.7


def hull(sheet, sid, swatch, v0, v1, half, wide, corner, s0, s1, centre=0.849):
    """🚢 One tier of the bowl on the bone `tub`: a long octagon (`half` by `wide` with the plan chamfer `corner`) pushed along the normal from `v0` to `v1` and scaled by `s0` and `s1` at its ends, so every wall slopes; a trapezoid in the side elevation, the octagon in plan, and in the front a broad and a narrow trapezoid that step the plan chamfer, so the figure also holds while the bath is turned over: the narrow one runs the whole length of the tier and bears its name, so that its solid hint ends where the body ends and whatever lies against an end is ranked behind the hull, the broad one (`-flat`) ends where the chamfer begins."""
    ring = [[centre - half, -wide + corner], [centre - half + corner, -wide], [centre + half - corner, -wide], [centre + half, -wide + corner], [centre + half, wide - corner], [centre + half - corner, wide], [centre - half + corner, wide], [centre - half, wide - corner]]
    sheet._solid("tub", sid, swatch, None, "body", {"kind": "extrude", "plane": "zx", "profile": [[r4(w), r4(u)] for u, w in ring], "from": r4(v0), "to": r4(v1), "taperTo": [s0, s1]})
    order = sheet._order("tub", [[centre + e * half * s, v, f * wide * s] for v, s in ((v0, s0), (v1, s1)) for e in (-1, 1) for f in (-1, 1)], 0)
    big = max(s0, s1)
    side = [[centre - half * s0, v0], [centre + half * s0, v0], [centre + half * s1, v1], [centre - half * s1, v1]]
    end = lambda reach: [[v0, -reach * s0], [v0, reach * s0], [v1, reach * s1], [v1, -reach * s1]]
    flat, nose = half - corner / 2, wide - corner / 2
    grow = lambda v: s0 + (s1 - s0) * (v - v0) / (v1 - v0)
    reach = lambda length: {"z0": r4(centre - length * grow(0)), "z1": r4(centre + length * grow(0)), "zTip": [r4(centre - length * grow(LENGTH)), r4(centre + length * grow(LENGTH))]}
    for view, name, points, sweep, span in (("e", sid, side, "w", {"z0": r4(-wide * big), "z1": r4(wide * big)}), ("f", sid + "-flat", end(wide), "u", reach(flat)), ("f", sid, end(nose), "u", reach(half)), ("p", sid, [[centre + (u - centre) * big, w * big] for u, w in ring], "v", {"z0": r4(v0), "z1": r4(v1)})):
        sheet._shape("tub", name, swatch, "body", order, {"kind": "poly", "points": [[r4(a), r4(b)] for a, b in points], "closed": True, "solid": {"kind": "extruded", "sweep": sweep, **span}}, view)


def follow(plant):
    """🪢 The broad front trapezoid of a tier has no solid of its name, so `paint_order` leaves it at the rank of the library, above the crate that stands in front of the bath: it is painted directly before the narrow trapezoid of its tier, which the body has ranked."""
    file = engine.rendition(plant.fig.folder, "futuristic")[1]
    lines = file.read_text().split("\n")
    rank = lambda line: float(re.search(r'"z": ([-0-9.]+)', line).group(1))
    for i, line in enumerate(lines):
        broad = re.search(r'\{"id": "([a-z-]+)-flat"', line)
        if broad is None:
            continue
        assert f'{{"id": "{broad.group(1)}",' in lines[i + 1]
        lines[i] = re.sub(r'"z": [-0-9.]+', f'"z": {round(rank(lines[i + 1]) - 0.01, 2)}', line, count=1)
    file.write_text("\n".join(lines))


s = Plant("reclaimed-cast-iron-bathtub", "cast-iron-enamelled", "cast-iron-enamelled", "🧱️components")
fine, panel, module, glyph = s.sheets
hull(fine, "hull-wall", "hull-lift", .03, .42, .823, .349, .2, .786, 1)
hull(fine, "hull-chine", "hull", 0, .03, .647, .274, .157, .8, 1)
hull(panel, "hull", "hull-lift", 0, .42, .823, .349, .2, .63, 1)
hull(module, "hull", "hull-lift", 0, .36, .8, .34, .2, .64, 1)
hull(glyph, "hull", "hull", 0, .37, .8, .34, .2, .65, 1)
s.cut("""
cross bearer-l bearer-l D@softwood|0 2.35 -.05 -.04 -.04 -.05 .04 -.05 .05 -.04 .05 .04 .04 .05 -.04 .05 -.05 .04|0 2.35 -.05 -.03 -.03 -.05 .03 -.05 .05 -.03 .05 .03 .03 .05 -.03 .05 -.05 .03|0 2.35 -.05 -.05 .05 -.05 .05 .05 -.05 .05|0 2.35 -.05 -.05 .05 -.05 .05 .05 -.05 .05
cross bearer-r bearer-r D@softwood|0 2.35 -.05 -.04 -.04 -.05 .04 -.05 .05 -.04 .05 .04 .04 .05 -.04 .05 -.05 .04|0 2.35 -.05 -.03 -.03 -.05 .03 -.05 .05 -.03 .05 .03 .03 .05 -.03 .05 -.05 .03|0 2.35 -.05 -.05 .05 -.05 .05 .05 -.05 .05|0 2.35 -.05 -.05 .05 -.05 .05 .05 -.05 .05
facet tub tap-plate H|-.09 .09 1.33 0 1.45 0 1.672 .42 1.6 .42|-.09 .09 1.33 0 1.45 0 1.672 .42 1.6 .42|-.1 .1 1.31 0 1.45 0 1.64 .36 1.55 .36|-
slab tub rim-near C|.42 .47 0 0 0 -.16 .215 -.375 .585 -.375 .61 -.35 .63 -.35 .655 -.375 1.485 -.375 1.7 -.16 1.7 0 1.65 0 1.65 -.1393 1.4643 -.325 .2357 -.325 .05 -.1393 .05 0|.42 .47 0 0 0 -.16 .215 -.375 .58 -.375 .61 -.345 .63 -.345 .66 -.375 1.485 -.375 1.7 -.16 1.7 0 1.64 0 1.64 -.1351 1.4601 -.315 .2399 -.315 .06 -.1351 .06 0|.36 .47 0 0 0 -.16 .215 -.375 .59 -.375 .59 -.335 .65 -.335 .65 -.375 1.485 -.375 1.7 -.16 1.7 0 1.63 0 1.63 -.131 1.456 -.305 .244 -.305 .07 -.131 .07 0|-
slab tub rim-far C|.42 .47 0 0 0 .16 .215 .375 1.485 .375 1.7 .16 1.7 0 1.65 0 1.65 .1393 1.4643 .325 .2357 .325 .05 .1393 .05 0|.42 .47 0 0 0 .16 .215 .375 1.485 .375 1.7 .16 1.7 0 1.64 0 1.64 .1351 1.4601 .315 .2399 .315 .06 .1351 .06 0|.36 .47 0 0 0 .16 .215 .375 1.485 .375 1.7 .16 1.7 0 1.63 0 1.63 .131 1.456 .305 .244 .305 .07 .131 .07 0|-
slab tub rim-band C|-|-|-|.37 .47 0 -.16 .215 -.375 1.485 -.375 1.7 -.16 1.7 .16 1.485 .375 .215 .375 0 .16
slab tub rim-chip M@cast-iron-rusted|.428 .462 .585 -.377 .61 -.35 .63 -.35 .655 -.377|.425 .465 .58 -.377 .61 -.345 .63 -.345 .66 -.377|.36 .47 .59 -.377 .59 -.335 .65 -.335 .65 -.377|-
slab tub well D|.39 .43 .05 -.1393 .2357 -.325 1.4643 -.325 1.65 -.1393 1.65 .1393 1.4643 .325 .2357 .325 .05 .1393|.38 .43 .06 -.1351 .2399 -.315 1.4601 -.315 1.64 -.1351 1.64 .1351 1.4601 .315 .2399 .315 .06 .1351|.33 .43 .07 -.131 .244 -.305 1.456 -.305 1.63 -.131 1.63 .131 1.456 .305 .244 .305 .07 .131|-
slab tub limescale O|.4 .432 1.36 -.3 1.42 -.3 1.42 .3 1.36 .3|-|-|-
slab tub lug-head-l D|-.012 .02 .39 .17 .41 .15 .47 .15 .49 .17 .49 .23 .47 .25 .41 .25 .39 .23|-.012 .03 .39 .17 .41 .15 .47 .15 .49 .17 .49 .23 .47 .25 .41 .25 .39 .23|-|-
slab tub lug-head-r D|-.012 .02 .39 -.17 .41 -.15 .47 -.15 .49 -.17 .49 -.23 .47 -.25 .41 -.25 .39 -.23|-.012 .03 .39 -.17 .41 -.15 .47 -.15 .49 -.17 .49 -.23 .47 -.25 .41 -.25 .39 -.23|-|-
slab tub lug-tap-l D|-.012 .02 1.28 .17 1.3 .15 1.36 .15 1.38 .17 1.38 .23 1.36 .25 1.3 .25 1.28 .23|-.012 .03 1.28 .17 1.3 .15 1.36 .15 1.38 .17 1.38 .23 1.36 .25 1.3 .25 1.28 .23|-|-
slab tub lug-tap-r D|-.012 .02 1.28 -.17 1.3 -.15 1.36 -.15 1.38 -.17 1.38 -.23 1.36 -.25 1.3 -.25 1.28 -.23|-.012 .03 1.28 -.17 1.3 -.15 1.36 -.15 1.38 -.17 1.38 -.23 1.36 -.25 1.3 -.25 1.28 -.23|-|-
slab tub waste-nut O@brass-tarnished|-.014 0 1.235 -.0145 1.235 .0145 1.2145 .035 1.1855 .035 1.165 .0145 1.165 -.0145 1.1855 -.035 1.2145 -.035|-|-|-
slab tub waste-tail C@brass-tarnished|-.045 -.014 1.224 -.0099 1.224 .0099 1.2099 .024 1.1901 .024 1.176 .0099 1.176 -.0099 1.1901 -.024 1.2099 -.024|-.045 0 1.23 -.0124 1.23 .0124 1.2124 .03 1.1876 .03 1.17 .0124 1.17 -.0124 1.1876 -.03 1.2124 -.03|-.045 0 1.23 -.0124 1.23 .0124 1.2124 .03 1.1876 .03 1.17 .0124 1.17 -.0124 1.1876 -.03 1.2124 -.03|-
slab tub waste-stub O@brass-tarnished|-|-|-|-.045 0 1.238 -.0157 1.238 .0157 1.2157 .038 1.1843 .038 1.162 .0157 1.162 -.0157 1.1843 -.038 1.2157 -.038
cross tub overflow C@brass-tarnished|1.63 1.7 .39 -.0124 .39 .0124 .3724 .03 .3476 .03 .33 .0124 .33 -.0124 .3476 -.03 .3724 -.03|1.63 1.7 .39 -.0124 .39 .0124 .3724 .03 .3476 .03 .33 .0124 .33 -.0124 .3476 -.03 .3724 -.03|-|-
turn foot-tap-l foot-tap-l D@cast-iron-painted|1 0 .046 .04 .04 .097 .02 .135 .036|1 0 .046 .095 .025 .135 .038|1 -.032 .05 .135 .03|1 -.032 .0625 .135 .055
turn foot-tap-r foot-tap-r D@cast-iron-painted|1 0 .046 .04 .04 .097 .02 .135 .036|1 0 .046 .095 .025 .135 .038|1 -.032 .05 .135 .03|1 -.032 .0625 .135 .055
turn foot-head-l foot-head-l D@cast-iron-painted|1 0 .046 .04 .04 .097 .02 .135 .036|1 0 .046 .095 .025 .135 .038|1 -.032 .05 .135 .03|1 -.032 .0625 .135 .055
turn foot-head-r foot-head-r D@cast-iron-painted|1 0 .046 .04 .04 .097 .02 .135 .036|1 0 .046 .095 .025 .135 .038|1 -.032 .05 .135 .03|1 -.032 .0625 .135 .055
slab crate board-1 L@softwood|0 .018 .018 -.322 .362 -.322 .362 -.206 .018 -.206|-|-|-
slab crate board-2 H@softwood|0 .018 .018 -.19 .362 -.19 .362 -.074 .018 -.074|-|-|-
slab crate board-3 L@softwood|0 .018 .018 -.058 .362 -.058 .362 .058 .018 .058|-|-|-
slab crate board-4 H@softwood|0 .018 .018 .074 .362 .074 .362 .19 .018 .19|-|-|-
slab crate board-5 L@softwood|0 .018 .018 .206 .362 .206 .362 .322 .018 .322|-|-|-
slab crate crate-bottom H@softwood|-|0 .018 .025 -.315 .355 -.315 .355 .315 .025 .315|-|-
slab crate post-1 D@softwood|.018 .25 .018 -.322 .053 -.322 .053 -.287 .018 -.287|-|-|-
slab crate post-2 D@softwood|.018 .25 .018 .287 .053 .287 .053 .322 .018 .322|-|-|-
slab crate post-3 D@softwood|.018 .25 .327 -.322 .362 -.322 .362 -.287 .327 -.287|-|-|-
slab crate post-4 D@softwood|.018 .25 .327 .287 .362 .287 .362 .322 .327 .322|-|-|-
facet crate slat-back-1 H@softwood|-.34 .34 0 0 .018 0 .018 .07 0 .07|-|-|-
facet crate slat-back-2 L@softwood|-.34 .34 0 .09 .018 .09 .018 .16 0 .16|-|-|-
facet crate slat-back-3 H@softwood|-.34 .34 0 .18 .018 .18 .018 .25 0 .25|-|-|-
facet crate slat-front-1 H@softwood|-.34 .34 .362 0 .38 0 .38 .07 .362 .07|-|-|-
facet crate slat-front-2 L@softwood|-.34 .34 .362 .09 .38 .09 .38 .16 .362 .16|-|-|-
facet crate slat-front-3 H@softwood|-.34 .34 .362 .18 .38 .18 .38 .25 .362 .25|-|-|-
facet crate slat-right-1 H@softwood|-.34 -.322 .018 0 .362 0 .362 .07 .018 .07|-|-|-
facet crate slat-right-2 L@softwood|-.34 -.322 .018 .09 .362 .09 .362 .16 .018 .16|-|-|-
facet crate slat-right-3 H@softwood|-.34 -.322 .018 .18 .362 .18 .362 .25 .018 .25|-|-|-
facet crate slat-left-1 H@softwood|.322 .34 .018 0 .362 0 .362 .07 .018 .07|-|-|-
facet crate slat-left-2 L@softwood|.322 .34 .018 .09 .362 .09 .362 .16 .018 .16|-|-|-
facet crate slat-left-3 H@softwood|.322 .34 .018 .18 .362 .18 .362 .25 .018 .25|-|-|-
cross crate wall-back L@softwood|-|0 .025 0 -.34 0 .315 .07 .315 .07 -.3 .09 -.3 .09 .315 .16 .315 .16 -.3 .18 -.3 .18 .315 .25 .315 .25 -.34|-|-
cross crate wall-front L@softwood|-|.355 .38 0 .34 0 -.315 .07 -.315 .07 .3 .09 .3 .09 -.315 .16 -.315 .16 .3 .18 .3 .18 -.315 .25 -.315 .25 .34|-|-
facet crate wall-left H@softwood|-|.315 .34 0 0 .355 0 .355 .07 .04 .07 .04 .09 .355 .09 .355 .16 .04 .16 .04 .18 .355 .18 .355 .25 0 .25|-|-
facet crate wall-right H@softwood|-|-.34 -.315 .38 0 .025 0 .025 .07 .34 .07 .34 .09 .025 .09 .025 .16 .34 .16 .34 .18 .025 .18 .025 .25 .38 .25|-|-
facet crate trough H@softwood|-|-|-.34 .34 0 0 .38 0 .38 .25 .33 .25 .33 .018 .05 .018 .05 .25 0 .25|-
facet crate crate-block H@softwood|-|-|-|-.34 .34 0 0 .38 0 .38 .19 .32 .25 .06 .25 0 .19
""")
s.finish(
    ["A reclaimed roll-top cast-iron bath lies upside down on two bearers with its four claw feet in a crate: a faceted navy hull over a cyan rim ring.",
     "Eine gebrauchte gusseiserne Wanne mit Rollrand liegt kopfüber auf zwei Kanthölzern, ihre vier Klauenfüsse in einer Kiste: ein facettierter marineblauer Rumpf über einem zyanblauen Randring.",
     "The fat roll as a ring of light round a long octagon, the hull sloping on every side with the long slipper slope at the head and a steep plate at the tap end, the brass waste tail standing up from the bottom, the chip in the roll in magenta.",
     "Der dicke Rollrand als Lichtring um ein langes Achteck, der Rumpf allseitig geneigt mit der langen Schräge am Kopfende und einer steilen Platte am Armaturenende, der Messingablauf steht aus dem Boden, die Abplatzung im Rand in Magenta."],
    [["Bowl as two tapered octagonal tiers (wall and chine) with a steep plate at the tap end, roll as two horseshoes of 50 mm with the chip cut out at 45°, dark well plate with the limescale mark as a holo band, lug bosses as chamfered blocks, waste as nut and tail, feet as knee, shin and ball in octagons, crate board by board.",
      "Mulde als zwei verjüngte Achteckstufen (Wand und Kimm) mit steiler Platte am Armaturenende, Rollrand als zwei Hufeisen von 50 mm mit der unter 45° ausgeschnittenen Abplatzung, dunkle Muldenplatte mit dem Kalkrand als Holo-Band, Fussnocken als gefaste Klötze, Ablauf als Mutter und Stutzen, Füsse als Knie, Schaft und Kugel in Achtecken, Kiste Brett für Brett.",
      "Bulge of the wall, claws, bolt holes, flaking paint and rust runs, nails.",
      "Bauchung der Wand, Krallen, Schraublöcher, abblätternde Farbe und Rostläufer, Nägel."],
     ["Bowl as one tapered octagon, roll 60 mm, chip 80 mm, waste one octagon of 60 mm, feet as shin and ball; each crate wall one comb of a corner post and three slats, the bottom one sheet.",
      "Mulde als ein verjüngtes Achteck, Rollrand 60 mm, Abplatzung 80 mm, Ablauf ein Achteck von 60 mm, Füsse als Schaft und Kugel; jede Kistenwand ein Kamm aus Eckpfosten und drei Latten, der Boden eine Platte.",
      "Chine tier, limescale mark, waste nut, knee of the feet, single boards.",
      "Kimmstufe, Kalkrand, Ablaufmutter, Knie der Füsse, einzelne Bretter."],
     ["Roll 70 mm wide and drawn 110 mm high so that the light survives the outline, chip as a magenta node of 60 mm, each foot one tapered octagon that takes its lug in, crate as one trough of two walls of 50 mm on a thin bottom, open at the ends so that the feet show.",
      "Rollrand 70 mm breit und 110 mm hoch gezeichnet, damit das Licht die Kontur übersteht, Abplatzung als Magentaknoten von 60 mm, jeder Fuss ein verjüngtes Achteck samt Nocken, Kiste als ein Trog aus zwei Wänden von 50 mm auf dünnem Boden, an den Enden offen, damit die Füsse zu sehen sind.",
      "Lug bosses, overflow, end walls and slats of the crate, bearer chamfers.",
      "Fussnocken, Überlauf, Stirnwände und Latten der Kiste, Fasen der Kanthölzer."],
     ["The roll as a full cyan band of 100 mm between hull and bearers, hull as one tapered octagon, waste widened to 76 mm in holo, feet as tapered octagons of 110 to 125 mm, crate as one chamfered block around them.",
      "Der Rollrand als volles Zyanband von 100 mm zwischen Rumpf und Kanthölzern, Rumpf als ein verjüngtes Achteck, Ablauf auf 76 mm verbreitert in Holo, Füsse als verjüngte Achtecke von 110 bis 125 mm, Kiste als ein gefaster Block um sie.",
      "Tap-end plate, well, chip, lugs, overflow, opening of the crate.",
      "Platte am Armaturenende, Mulde, Abplatzung, Nocken, Überlauf, Öffnung der Kiste."]])
fine_lines(s, {200: 0.08, 500: 0.04}, {500: 0.08})
paint_order(s)
follow(s)
