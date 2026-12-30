"""🧯 Three hollow navy casings stepped on a pallet, each with a cyan fire blade glowing at the bottom of its holo flange frame; pale mortar shards still show how deep they sat in the wall, whose section waits beside them with a ring of the same mortar. The release of the damper that goes back in is magenta.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from bench_c import box, octa, r4
from fine_lines import fine_lines
from paint_order import paint_order

TONES = dict(D="hull-deep", H="hull", L="hull-lift", V="visor", O="holo", C="cyan", M="magenta")
DRIVE, SILICATE, MORTAR = "@actuator-housing", "@calcium-silicate", "@mortar"


def dress(finish):
    """🎨 Swatch and material of a finish letter."""
    tone, _, material = finish.partition("@")
    return TONES[tone], material or None


def ring(sheet, bone, sid, finish, u0, u1, outer, inner):
    """🕳️ An open frame (points up, left) pushed along its bone; the drawings slit it once in the middle of its foot."""
    swatch, material = dress(finish)
    sheet._solid(bone, sid, swatch, material, "body", {"kind": "extrude", "plane": "yz", "profile": [[r4(a), r4(b)] for a, b in outer], "holes": [[[r4(a), r4(b)] for a, b in reversed(inner)]], "from": r4(u0), "to": r4(u1)})
    foot, sill = min(a for a, _ in outer), min(a for a, _ in inner)
    start = lambda loop, low: next(i for i in range(len(loop)) if loop[i - 1][0] == loop[i][0] == low)
    i, j = start(outer, foot), start(inner, sill)
    points = [[foot, 0], *outer[i:], *outer[:i], [foot, 0], [sill, 0], *(inner[j:] + inner[:j])[::-1], [sill, 0]]
    order = sheet._order(bone, [[u, *p] for p in outer for u in (u0, u1)], 0)
    sheet._shape(bone, sid, swatch, "body", order, {"kind": "poly", "points": [[r4(a), r4(b)] for a, b in points], "closed": True, "solid": {"kind": "extruded", "sweep": "u", "z0": r4(u0), "z1": r4(u1)}})


def bar(sheet, bone, sid, finish, u0, u1, points):
    """📏 A section (up, left) pushed along its bone."""
    swatch, material = dress(finish)
    sheet.bar(bone, sid, swatch, points, u0, u1, role="body", mat=material)


def side(sheet, bone, sid, finish, w0, w1, points):
    """🛡️ A side profile pushed across its bone."""
    swatch, material = dress(finish)
    sheet.plate(bone, sid, swatch, points, w0, w1, role="body", mat=material)


def leaf(sheet, bone, sid, finish, v0, v1, points):
    """🍃 A plate (along, left) pushed along the normal of its bone."""
    swatch, material = dress(finish)
    sheet.slab(bone, sid, swatch, points, v0, v1, role="body", mat=material)


s = Plant("used-fire-dampers", "galvanised-steel", "galvanised-steel", "🧱️components")
fine, medium, coarse, speck = s.sheets
s.cut("""
facet pallet runner-right D@softwood|-.4 -.3 0 .012 .012 0 1.188 0 1.2 .012 1.2 .1 1.055 .1 1.055 .024 .635 .024 .6725 .0615 .6725 .1 .5275 .1 .5275 .024 .145 .024 .145 .1 0 .1|-.4 -.3 0 .02 .02 0 1.18 0 1.2 .02 1.2 .105 1.05 .105 1.05 .026 .635 .026 .68 .071 .68 .105 .52 .105 .52 .026 .15 .026 .15 .105 0 .105|-.4 -.28 0 0 .15 0 .15 .085 .525 .085 .525 0 .675 0 .675 .085 1.05 .085 1.05 0 1.2 0 1.2 .1 0 .1|-
facet pallet runner-centre D@softwood|-.0725 .0725 0 .012 .012 0 1.188 0 1.2 .012 1.2 .1 1.055 .1 1.055 .024 .6725 .024 .6725 .1 .5275 .1 .5275 .024 .145 .024 .145 .1 0 .1|-.0725 .0725 0 .02 .02 0 1.18 0 1.2 .02 1.2 .105 1.05 .105 1.05 .026 .68 .026 .68 .105 .52 .105 .52 .026 .15 .026 .15 .105 0 .105|-.0725 .0725 0 0 .15 0 .15 .085 .525 .085 .525 0 .675 0 .675 .085 1.05 .085 1.05 0 1.2 0 1.2 .1 0 .1|-
facet pallet runner-left D@softwood|.3 .4 0 .012 .012 0 1.188 0 1.2 .012 1.2 .1 1.055 .1 1.055 .024 .6725 .024 .6725 .1 .5275 .1 .5275 .024 .145 .024 .145 .1 0 .1|.3 .4 0 .02 .02 0 1.18 0 1.2 .02 1.2 .105 1.05 .105 1.05 .026 .68 .026 .68 .105 .52 .105 .52 .026 .15 .026 .15 .105 0 .105|.28 .4 0 0 .15 0 .15 .085 .525 .085 .525 0 .675 0 .675 .085 1.05 .085 1.05 0 1.2 0 1.2 .1 0 .1|-
facet pallet bearer-rear H@softwood|-.4 .4 0 .1 .145 .1 .133 .122 .012 .122|-|-|-
facet pallet bearer-middle H@softwood|-.4 .4 .5275 .1 .6725 .1 .6605 .122 .5395 .122|-|-|-
facet pallet bearer-front H@softwood|-.4 .4 1.055 .1 1.2 .1 1.188 .122 1.067 .122|-|-|-
slab pallet board-1 L@softwood|.122 .144 .012 -.4 1.188 -.4 1.2 -.388 1.2 -.267 1.188 -.255 .05 -.255 0 -.305 0 -.388|-|-|-
slab pallet board-2 H@softwood|.122 .144 .01 -.2275 1.19 -.2275 1.2 -.2175 1.2 -.1375 1.19 -.1275 .01 -.1275 0 -.1375 0 -.2175|-|-|-
slab pallet board-3 L@softwood|.122 .144 .012 -.0725 1.188 -.0725 1.2 -.0605 1.2 .0605 1.188 .0725 .012 .0725 0 .0605 0 -.0605|-|-|-
slab pallet board-4 H@softwood|.122 .144 .01 .1275 1.19 .1275 1.2 .1375 1.2 .2175 1.19 .2275 .01 .2275 0 .2175 0 .1375|-|-|-
slab pallet board-5 L@softwood|.122 .144 .012 .255 1.188 .255 1.2 .267 1.2 .35 1.15 .4 .012 .4 0 .388 0 .267|-|-|-
slab pallet deck L@softwood|-|.105 .144 .02 -.4 1.18 -.4 1.2 -.38 1.2 .34 1.14 .4 .02 .4 0 .38 0 -.38|.1 .144 .04 -.4 1.16 -.4 1.2 -.36 1.2 .36 1.16 .4 .04 .4 0 .36 0 -.36|-
facet pallet plinth D@softwood|-|-|-|-.4 .4 0 0 1.2 0 1.2 .1 1.156 .144 .044 .144 0 .1
facet spacers spacer-right D@softwood|-.17 -.11 .085 0 1.115 0 1.13 .015 1.13 .04 .07 .04 .07 .015|-.17 -.11 .09 0 1.11 0 1.13 .02 1.13 .04 .07 .04 .07 .02|-.18 -.1 .07 0 1.13 0 1.13 .04 .07 .04|-
facet spacers spacer-left D@softwood|.11 .17 .07 0 1.115 0 1.13 .015 1.13 .04 .085 .04 .07 .025|.11 .17 .07 0 1.11 0 1.13 .02 1.13 .04 .09 .04 .07 .02|.1 .18 .07 0 1.13 0 1.13 .04 .07 .04|-
facet spacers spacer-band L@softwood|-|-|-|-.23 .23 .08 -.035 1.12 -.035 1.12 .04 .08 .04
cross wall block-1 H@aerated-concrete|0 .2 0 -.5 0 .1 .235 .1 .25 .085 .25 -.5|-|-|-
cross wall block-2 D@aerated-concrete|0 .2 0 .1 0 .5 .25 .5 .25 .115 .235 .1|-|-|-
cross wall block-3 D@aerated-concrete|0 .2 .25 -.5 .25 -.15 .5 -.15 .5 -.5|-|-|-
cross wall block-4 H@aerated-concrete|0 .2 .25 -.15 .25 .5 .5 .5 .5 -.15|-|-|-
cross wall pier-right H@aerated-concrete|0 .2 .5 -.5 .5 -.18 .57 -.25 .83 -.25 .9 -.18 .9 -.5|-|-|-
cross wall pier-left D@aerated-concrete|0 .2 .5 .5 .5 .18 .57 .25 .83 .25 .9 .18 .9 .5|-|-|-
cross wall lintel L@aerated-concrete|0 .2 .9 -.5 .9 .5 1.09 .5 1.15 .44 1.15 -.5|-|-|-
cross wall wall-lower D@aerated-concrete|-|0 .2 0 -.5 0 .5 .75 .5 .75 .25 .57 .25 .5 .18 .5 -.5|0 .2 0 -.5 0 .5 .7 .5 .7 .295 .545 .295 .455 .205 .455 -.5|0 .2 0 -.5 0 .5 .7 .5 .7 .32 .53 .32 .43 .22 .43 -.5
cross wall wall-upper H@aerated-concrete|-|0 .2 .5 -.5 .5 -.18 .57 -.25 .83 -.25 .9 -.18 .9 .18 .83 .25 .75 .25 .75 .5 1.08 .5 1.15 .43 1.15 -.5|0 .2 .455 -.5 .455 -.205 .545 -.295 .855 -.295 .945 -.205 .945 .205 .855 .295 .7 .295 .7 .5 1.05 .5 1.15 .4 1.15 -.5|0 .2 .43 -.5 .43 -.22 .53 -.32 .87 -.32 .97 -.22 .97 .22 .87 .32 .7 .32 .7 .5 1 .5 1.15 .35 1.15 -.5
""")
ring(fine, "wall", "infill", "L" + MORTAR, -.004, .204, box(.5, -.25, .9, .25, .07), box(.55, -.2, .85, .2, .015))
ring(medium, "wall", "infill", "L" + MORTAR, -.008, .208, box(.5, -.25, .9, .25, .07), box(.55, -.2, .85, .2, .02))
ring(coarse, "wall", "infill", "L" + MORTAR, -.016, .216, box(.455, -.295, .945, .295, .09), box(.55, -.2, .85, .2, .03))
ring(speck, "wall", "infill", "L" + MORTAR, -.04, .24, box(.43, -.32, .97, .32, .1), box(.52, -.23, .88, .23, .05))

SHARDS = {
    1: {"right": [[(.07, .02), (.13, .02), (.16, .05), (.22, .05), (.26, .09), (.235, .115), (.11, .115), (.07, .075)]],
        "top": [[(.07, -.17), (.09, -.19), (.2, -.19), (.25, -.14), (.25, -.05), (.19, .01), (.12, .01), (.07, -.04)], [(.11, .08), (.2, .08), (.25, .13), (.2, .18), (.13, .18), (.1, .15)]],
        "left": [[(.08, .05), (.1, .03), (.21, .03), (.27, .09), (.245, .115), (.115, .115), (.08, .08)]]},
    2: {"right": [[(.08, .21), (.105, .185), (.21, .185), (.24, .215), (.27, .215), (.27, .26), (.245, .285), (.12, .285), (.08, .245)]],
        "top": [[(.08, -.07), (.13, -.12), (.22, -.12), (.27, -.07), (.27, .07), (.19, .15), (.11, .15), (.08, .12)]],
        "left": [[(.07, .21), (.1, .18), (.19, .18), (.23, .22), (.23, .26), (.205, .285), (.095, .285), (.07, .26)]]},
    3: {"right": [[(.07, .03), (.12, .03), (.15, .06), (.15, .1), (.13, .12), (.09, .12), (.07, .1)], [(.19, .215), (.225, .18), (.28, .235), (.28, .265), (.26, .285), (.21, .285), (.19, .265)]],
        "top": [[(.07, -.18), (.14, -.18), (.16, -.16), (.16, -.11), (.13, -.08), (.07, -.08)], [(.13, 0), (.17, -.04), (.25, -.04), (.28, -.01), (.28, .11), (.21, .18), (.15, .18), (.13, .16)]],
        "left": [[(.09, .05), (.12, .02), (.24, .02), (.27, .05), (.27, .09), (.24, .12), (.13, .12), (.09, .08)]]},
}
STUBS = {
    1: [(.413, .265), (.427, .265), (.401, .32), (.386, .311)],
    2: [(.413, .265), (.427, .265), (.448, .312), (.433, .322)],
    3: [(.413, .265), (.427, .265), (.414, .29), (.392, .312), (.383, .301), (.402, .284)],
}
SOOT = {2: [(-.06, -.13), (-.03, -.15), (.09, -.03), (.09, .03)], 3: [(-.1, .02), (-.06, .02), (.03, .11), (.1, .11), (.1, .14), (.02, .14)]}
TAPES = {2: [(.303, -.19), (.318, -.19), (.318, -.03), (.303, -.03)], 3: [(-.018, -.06), (-.003, -.06), (-.003, .17), (-.018, .17)]}
for n in (1, 2, 3):
    body, vane, spark = f"damper-{n}", f"blade-{n}", "M" if n == 3 else "O"
    bar(fine, body, f"canopy-{n}", "H", 0, .5, [(.15, -.2), (.285, -.2), (.3, -.185), (.3, .185), (.285, .2), (.15, .2), (.15, .188), (.28, .188), (.288, .18), (.288, -.18), (.28, -.188), (.15, -.188)])
    bar(fine, body, f"keel-{n}", "D", 0, .5, [(.15, -.2), (.015, -.2), (0, -.185), (0, .185), (.015, .2), (.15, .2), (.15, .188), (.02, .188), (.012, .18), (.012, -.18), (.02, -.188), (.15, -.188)])
    ring(fine, body, f"flange-rear-{n}", "O", 0, .014, box(-.03, -.23, .33, .23, .03), box(.01, -.19, .29, .19, .02))
    ring(fine, body, f"flange-front-{n}", "O", .486, .5, box(-.03, -.23, .33, .23, .03), box(.01, -.19, .29, .19, .02))
    leaf(fine, vane, f"blade-{n}", "C" + SILICATE, -.02, .02, box(-.138, -.186, .138, .186, .02))
    side(fine, vane, f"axle-{n}", "O", -.208, .208, octa(0, 0, .025))
    side(fine, body, f"bracket-{n}", "L", -.208, -.2, box(.355, .01, .482, .29, .02))
    side(fine, body, f"drive-{n}", "D" + DRIVE, -.288, -.208, [(.375, .045), (.395, .025), (.445, .025), (.465, .045), (.465, .235), (.425, .275), (.39, .275), (.375, .26)])
    side(fine, body, f"hub-{n}", "C" + DRIVE, -.298, -.288, octa(.42, .078, .026))
    side(fine, body, f"release-{n}", spark + DRIVE, -.24, -.2, box(.293, .19, .35, .27, .015))
    bar(fine, body, f"probe-{n}", spark + "@brass", .315, .335, [(.222, -.2), (.222, -.118), (.21, -.106), (.21, -.09), (.25, -.09), (.25, -.106), (.238, -.118), (.238, -.2)])
    side(fine, body, f"cable-{n}", "D@cable-sheath", -.256, -.24, STUBS[n])
    side(fine, body, f"type-plate-{n}", "C@aluminium", -.202, -.2, [(.293, .06), (.34, .06), (.348, .068), (.348, .1), (.293, .1)])
    for face, shards in SHARDS[n].items():
        for i, points in enumerate(shards):
            if face == "top":
                leaf(fine, body, f"mortar-top-{n}-{i}", "L" + MORTAR, .3, .313, points)
            else:
                side(fine, body, f"mortar-{face}-{n}-{i}", "L" + MORTAR, *((-.213, -.2) if face == "right" else (.2, .213)), points)
for n, points in SOOT.items():
    leaf(fine, f"blade-{n}", f"soot-{n}", "V" + SILICATE, -.022, -.02, points)
for n, points in TAPES.items():
    bar(fine, f"damper-{n}", f"tape-{n}", "D@sealing-tape", .5, .502, points)

CRUSTS = {
    1: ([(.07, .02), (.23, .02), (.26, .05), (.26, .08), (.22, .12), (.07, .12)], [(.07, -.18), (.21, -.18), (.25, -.14), (.25, -.03), (.19, .03), (.07, .03)]),
    2: ([(.08, .21), (.11, .18), (.27, .18), (.27, .24), (.23, .28), (.08, .28)], [(.08, -.06), (.14, -.12), (.27, -.12), (.27, .07), (.19, .15), (.08, .15)]),
    3: ([(.07, .02), (.12, .02), (.16, .06), (.16, .12), (.07, .12)], [(.13, 0), (.17, -.04), (.28, -.04), (.28, .1), (.2, .18), (.13, .18)]),
}
for n in (1, 2, 3):
    body, vane, spark = f"damper-{n}", f"blade-{n}", "M" if n == 3 else "O"
    bar(medium, body, f"canopy-{n}", "H", 0, .5, [(.15, -.2), (.28, -.2), (.3, -.18), (.3, .18), (.28, .2), (.15, .2), (.15, .18), (.28, .18), (.28, -.18), (.15, -.18)])
    bar(medium, body, f"keel-{n}", "D", 0, .5, [(.15, -.2), (.02, -.2), (0, -.18), (0, .18), (.02, .2), (.15, .2), (.15, .18), (.02, .18), (.02, -.18), (.15, -.18)])
    ring(medium, body, f"flange-rear-{n}", "O", 0, .025, box(-.03, -.23, .33, .23, .04), box(.02, -.18, .28, .18, .025))
    ring(medium, body, f"flange-front-{n}", "O", .475, .5, box(-.03, -.23, .33, .23, .04), box(.02, -.18, .28, .18, .025))
    leaf(medium, vane, f"blade-{n}", "C" + SILICATE, -.025, .025, box(-.13, -.18, .13, .18, .025))
    side(medium, vane, f"axle-{n}", "O", -.215, .215, octa(0, 0, .025))
    side(medium, body, f"drive-{n}", "D" + DRIVE, -.288, -.2, [(.365, .05), (.39, .025), (.45, .025), (.475, .05), (.475, .235), (.435, .275), (.365, .275)])
    side(medium, body, f"hub-{n}", "C" + DRIVE, -.308, -.288, octa(.42, .085, .036))
    bar(medium, body, f"release-{n}", spark + DRIVE, .29, .35, [(.18, -.24), (.18, -.2), (.215, -.2), (.215, -.09), (.245, -.09), (.245, -.2), (.28, -.2), (.28, -.24)])
    side(medium, body, f"mortar-right-{n}", "L" + MORTAR, -.22, -.2, CRUSTS[n][0])
    leaf(medium, body, f"mortar-top-{n}", "L" + MORTAR, .3, .32, CRUSTS[n][1])

COLLARS = {
    1: [(.06, -.225), (.33, -.225), (.33, .225), (.2, .225), (.175, .2), (.3, .2), (.3, -.2), (.085, -.2)],
    2: [(.17, -.225), (.33, -.225), (.33, .225), (.07, .225), (.095, .2), (.3, .2), (.3, -.2), (.195, -.2)],
    3: [(.09, -.225), (.33, -.225), (.33, .225), (.12, .225), (.145, .2), (.3, .2), (.3, -.2), (.115, -.2)],
}
for n in (1, 2, 3):
    body = f"damper-{n}"
    ring(coarse, body, f"casing-{n}", "H", .05, .45, box(0, -.2, .3, .2), box(.03, -.17, .27, .17))
    ring(coarse, body, f"flange-rear-{n}", "O", 0, .05, box(-.03, -.23, .33, .23, .05), box(.03, -.17, .27, .17, .03))
    ring(coarse, body, f"flange-front-{n}", "O", .45, .5, box(-.03, -.23, .33, .23, .05), box(.03, -.17, .27, .17, .03))
    leaf(coarse, f"blade-{n}", f"blade-{n}", "C" + SILICATE, -.03, .03, box(-.12, -.17, .12, .17))
    side(coarse, body, f"drive-{n}", "D" + DRIVE, -.29, -.2, [(.32, .025), (.44, .025), (.44, .235), (.4, .275), (.32, .275)])
    side(coarse, body, f"node-{n}", ("M" if n == 3 else "C") + DRIVE, -.33, -.29, octa(.38, .15, .045))
    bar(coarse, body, f"mortar-{n}", "L" + MORTAR, .08, .26, COLLARS[n])

ring(speck, "damper-1", "casing-1", "H", 0, .52, box(-.03, -.23, .295, .23, (.05, .05, 0, 0)), box(.03, -.17, .235, .17, .03))
ring(speck, "damper-2", "casing-2", "H", -.02, .5, box(-.03, -.23, .295, .23, (.05, .05, 0, 0)), box(.03, -.17, .235, .17, .03))
ring(speck, "damper-3", "casing-3-rear", "H", 0, .075, box(-.03, -.23, .33, .23, .05), box(.03, -.17, .27, .17, .03))
ring(speck, "damper-3", "mortar-3", "L" + MORTAR, .075, .25, box(-.03, -.23, .33, .23, .05), box(.03, -.17, .27, .17, .03))
ring(speck, "damper-3", "casing-3", "H", .25, .5, box(-.03, -.23, .33, .23, .05), box(.03, -.17, .27, .17, .03))
leaf(speck, "blade-1", "blade-1", "C" + SILICATE, -.05, .05, box(-.12, -.17, .085, .17))
leaf(speck, "blade-2", "blade-2", "C" + SILICATE, -.05, .05, box(-.12, -.17, .085, .17))
leaf(speck, "blade-3", "blade-3", "C" + SILICATE, -.05, .05, box(-.12, -.17, .12, .17))
for n in (1, 2, 3):
    side(speck, f"damper-{n}", f"drive-{n}", ("M" if n == 3 else "D") + DRIVE, -.305, -.23, box(.27, 0, .47, .295, .05))

s.finish(
    ["Three used fire dampers as hollow navy casings between holo flange frames, stepped on a pallet; at the bottom of each frame the closed fire blade glows cyan, pale mortar shards mark how deep it sat in the wall, and the thermal release of the damper that goes back in is magenta.",
     "Drei gebrauchte Brandschutzklappen als hohle marineblaue Gehäuse zwischen Holo-Flanschrahmen, abgestuft auf einer Palette; am Grund jedes Rahmens leuchtet das geschlossene Klappenblatt zyanblau, helle Mörtelscherben zeigen, wie tief es in der Wand sass, und die thermische Auslösung der Klappe, die wieder eingebaut wird, ist magenta.",
     "Casings 0.40 by 0.30 by 0.50 m with 30 mm flanges, two below and one across the joint on two battens, 0.90 m high on a pallet of 1.20 by 0.80 m; blade 40 mm thick, 0.17 m from the rear end; wall section 1.00 by 1.15 by 0.20 m with an opening of 0.40 by 0.30 m.",
     "Gehäuse 0,40 mal 0,30 mal 0,50 m mit 30-mm-Flanschen, zwei unten und eines quer über der Fuge auf zwei Kanthölzern, 0,90 m hoch auf einer Palette von 1,20 mal 0,80 m; Klappenblatt 40 mm dick, 0,17 m vom hinteren Ende; Wandstück 1,00 mal 1,15 mal 0,20 m mit einer Öffnung von 0,40 mal 0,30 m."],
    [["Each casing is a lit canopy and a dark keel of folded sheet, open at both ends; blade and axle turn together, the octagonal axle ends show on both sides; the drive is a bevelled slab on a pale bracket with a cyan hub, the release a small box whose probe reaches into the duct; mortar is a set of angular shards, soot a slanting band on the blade; the wall is built of bevelled blocks round an octagonal ring of mortar.",
      "Jedes Gehäuse besteht aus einer hellen Haube und einem dunklen Kiel aus gefaltetem Blech und ist an beiden Enden offen; Blatt und Achse drehen gemeinsam, die achteckigen Achsenden sind auf beiden Seiten sichtbar; der Antrieb ist eine gefaste Platte auf heller Konsole mit zyanblauer Nabe, die Auslösung ein kleiner Kasten, dessen Fühler in den Kanal ragt; der Mörtel besteht aus kantigen Scherben, der Russ aus einem schrägen Band auf dem Blatt; die Wand ist aus gefasten Steinen um einen achteckigen Mörtelring gebaut.",
      "Blade stops, seals, flange bolts, the thermal-break slots, lettering, dust and wood grain.",
      "Blattanschläge, Dichtungen, Flanschschrauben, die Schlitze der thermischen Trennung, Beschriftung, Staub und Holzmaserung."],
     ["Sheet 20 mm, flanges 25 mm deep, axle 50 mm; release and probe are one bent plate; one mortar plate on the right side and one on the top; the pallet is three combs under one deck, the wall a lower and an upper half with a stepped joint.",
      "Blech 20 mm, Flansche 25 mm tief, Achse 50 mm; Auslösung und Fühler sind eine abgewinkelte Platte; je eine Mörtelplatte auf der rechten Seite und oben; die Palette besteht aus drei Kämmen unter einem Deck, die Wand aus einer unteren und einer oberen Hälfte mit gestufter Fuge.",
      "Brackets, cable stubs, type plates, sealing tape, soot, the mortar on the left side, single deck boards.",
      "Konsolen, Kabelstummel, Typenschilder, Dichtbandreste, Russ, der Mörtel auf der linken Seite, einzelne Deckbretter."],
     ["Each casing one tube with walls of 30 mm between two frames 50 mm deep; the mortar is one collar over the top and down both sides, torn off at a different height on every damper; drive and release are one slab with one light node, magenta on the upper damper; wall in two halves round its mortar ring.",
      "Jedes Gehäuse ein Rohr mit 30 mm Wand zwischen zwei 50 mm tiefen Rahmen; der Mörtel ist ein Kragen über die Oberseite und beide Flanken, an jeder Klappe auf anderer Höhe abgerissen; Antrieb und Auslösung sind eine Platte mit einem Lichtknoten, an der oberen Klappe magenta; die Wand besteht aus zwei Hälften um ihren Mörtelring.",
      "Axles, probes, skid boards of the pallet, block joints.",
      "Achsen, Fühler, Kufenbretter der Palette, Steinfugen."],
     ["Three open tubes with walls of 60 mm at their flange outline, the cyan blade filling the mouth; the battens become one pale band of 75 mm between the rows; the mortar is one pale ring round the upper casing and one round the opening; the drive of the upper damper is the magenta mark; the pallet is one bevelled plinth.",
      "Drei offene Rohre mit 60 mm Wand auf dem Flanschumriss, das zyanblaue Blatt füllt die Mündung; die Kanthölzer werden ein helles Band von 75 mm zwischen den Lagen; der Mörtel ist je ein heller Ring um das obere Gehäuse und um die Öffnung; der Antrieb der oberen Klappe ist das magentafarbene Zeichen; die Palette ist ein gefaster Sockel.",
      "Flange frames, light nodes, the mortar on the two lower dampers, the fork openings of the pallet.",
      "Flanschrahmen, Lichtknoten, der Mörtel auf den beiden unteren Klappen, die Gabelöffnungen der Palette."]])
fine_lines(s, {50: .12, 100: .1, 200: .07, 500: .04}, {50: .13, 100: .11, 200: .09, 500: .05})
paint_order(s)
