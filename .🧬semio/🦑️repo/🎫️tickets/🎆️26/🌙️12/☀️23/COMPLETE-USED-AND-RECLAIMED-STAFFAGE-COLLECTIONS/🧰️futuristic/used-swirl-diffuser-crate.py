"""🌀 Ten used swirl diffusers in a navy mesh box: cyan pinwheels glow through the wires, one blade is missing, and a torn magenta duct end hangs over the edge.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import re
import sys
from math import cos, pi, sin
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from bench_c import box, engine
from plant_studio import Plant
from fine_lines import fine_lines
from paint_order import paint_order

G = .0006


def cell(low, high, points):
    """✂️ One design cell: the two depths and the outline."""
    return " ".join(f"{n:.4f}" for n in (low, high, *(n for p in points for n in p)))


def turned(points):
    """🔁️ The outline with its two axes exchanged."""
    return [(b, a) for a, b in points]


def comb(start, end, low, high, up, down, teeth, width):
    """🪮️ A spine from `start` to `end` between `low` and `high` with wires up to `up` and down to `down` at `teeth`."""
    under = [p for t in teeth for p in ((t - width / 2, low), (t - width / 2, down), (t + width / 2, down), (t + width / 2, low))] if down < low else []
    over = [p for t in reversed(teeth) for p in ((t + width / 2, high), (t + width / 2, up), (t - width / 2, up), (t - width / 2, high))] if up > high else []
    return [(start, low), *under, (end, low), (end, high), *over, (start, high)]


def frame(outer, inner):
    """🖼️ A mitred frame from two chamfered rectangles `x0 y0 x1 y1 corner`, open by a hair at the middle of its left side."""
    middle = (outer[1] + outer[3]) / 2
    return [(outer[0], middle - G), *box(*outer), (outer[0], middle + G), (inner[0], middle + G), *reversed(box(*inner)), (inner[0], middle - G)]


def disc(cx, cy, radius, sides=16):
    """🔘️ A faceted disc."""
    return [(cx + radius * cos((k + .5) * 2 * pi / sides), cy + radius * sin((k + .5) * 2 * pi / sides)) for k in range(sides)]


def wheel(cx, cy, blades, hub, reach, root, tip, lean, missing=None):
    """🌀️ A pinwheel of `blades`, `root` and `tip` wide, each leaning by `lean` radians; the `missing` one leaves bare hub."""
    points = []
    for k in range(blades):
        a = 2 * pi * k / blades
        for radius, width, side, turn in ((hub, root, -1, 0), (reach, tip, -1, lean), (reach, tip, 1, lean), (hub, root, 1, 0)):
            if k == missing and radius == reach:
                continue
            t = a + turn + side * width / 2 / radius
            points.append((cx + radius * cos(t), cy + radius * sin(t)))
    return points


def halo(cx, cy, inner, band, reach, phase, flames=6):
    """🌫️ A ring round a disc of `inner`, `band` wide at rest, thrown out to `reach` in `flames` leaning fins; open by a hair on its right, where `phase` must leave it at rest."""
    step = 2 * pi / flames
    rim = sorted(((phase + k * step + turn) % (2 * pi), radius) for k in range(flames) for turn, radius in ((0, band), (.28, band), (.56, band), (.8, reach), (.87, band)))
    chord = inner * cos(pi / 16)
    return [(cx + band, cy + G), *((cx + r * cos(a), cy + r * sin(a)) for a, r in rim), (cx + band, cy - G), (cx + chord, cy - G), *reversed(disc(cx, cy, inner)), (cx + chord, cy + G)]


s = Plant("used-swirl-diffuser-crate", "galvanised-steel", "powder-coated-steel", "🧱️components")


def part(label, *cells):
    """🧩️ One part, drawn for 1:50, 1:100, 1:200 and 1:500."""
    s.cut("|".join([label, *(c or "-" for c in cells)]))


def hollow(bone, name, swatch, material, *cells):
    """🕳️ A block or collar `low high outer cx radius` along the vertical with a true round opening at every scale."""
    for sheet, cell in zip(s.sheets, cells, strict=True):
        if not cell:
            continue
        low, high, outer, cx, radius = cell
        corners = [[round(a, 4), round(b, 4)] for a, b in outer]
        hole = [[round(a, 4), round(b, 4)] for a, b in reversed(disc(cx, 0, radius))]
        order = sheet._order(bone, [[a, v, b] for a, b in corners for v in (low, high)], 0)
        sheet._solid(bone, name, swatch, material, "body", {"kind": "extrude", "plane": "zx", "profile": [[b, a] for a, b in corners], "holes": [[[b, a] for a, b in hole]], "from": low, "to": high})
        sheet._shape(bone, name, swatch, "body", order, {"kind": "poly", "points": corners, "closed": True, "solid": {"kind": "extruded", "sweep": "v", "z0": low, "z1": high}})


def shaft(bone, name, top, *cells):
    """🌑️ What the plan shows inside a collar: a disc `swatch radius` just above the height `top`; the body has the real opening there."""
    for sheet, cell in zip(s.sheets, cells, strict=True):
        if cell:
            sheet._shape(bone, name, cell[0], "body", {"plan": 99}, {"kind": "poly", "points": [[round(a, 4), round(b, 4)] for a, b in disc(.3, 0, cell[1])], "closed": True, "solid": {"kind": "extruded", "sweep": "v", "z0": round(top - .001, 4), "z1": top}}, "p")


def seat_shafts():
    """🪜️ Puts the shafts of the loose collar right above it, so that they hide with it in the box and rise with it."""
    file = engine.rendition(s.fig.folder, "futuristic")[1]
    lines, level = file.read_text(encoding="utf-8").split("\n"), 0
    for i, line in enumerate(lines):
        if '"id": "collar", "bone": "duct-collar", "role": "body", "z"' in line:
            level = float(re.search(r'"z": ([\d.]+)', line)[1])
        for step, name in enumerate(("collar-neck", "collar-shaft"), 1):
            if f'"id": "{name}"' in line:
                lines[i] = re.sub(r'"z": [\d.]+', f'"z": {level + step / 100:.2f}', line)
    file.write_text("\n".join(lines), encoding="utf-8")


for name, low, high in (("right", -.4175, -.3175), ("left", .3175, .4175)):
    part(f"sail crate foot-rear-{name} D",
         cell(low, high, [(-.605, 0), (-.49, 0), (-.46, .055), (-.46, .1), (-.62, .1), (-.62, .045)]),
         cell(low, high, [(-.6, 0), (-.49, 0), (-.46, .06), (-.46, .1), (-.62, .1), (-.62, .05)]),
         cell(low, high, [(-.62, 0), (-.5, 0), (-.46, .05), (-.46, .1), (-.62, .1)]), None)
    part(f"sail crate foot-front-{name} D",
         cell(low, high, [(.605, 0), (.62, .045), (.62, .1), (.46, .1), (.46, .055), (.49, 0)]),
         cell(low, high, [(.6, 0), (.62, .05), (.62, .1), (.46, .1), (.46, .06), (.49, 0)]),
         cell(low, high, [(.62, 0), (.62, .1), (.46, .1), (.46, .05), (.5, 0)]), None)
part("sail crate skid-rear D", None, None, None, cell(-.4175, .4175, [(-.62, 0), (-.5, 0), (-.46, .06), (-.46, .22), (-.62, .22)]))
part("sail crate skid-front D", None, None, None, cell(-.4175, .4175, [(.62, 0), (.62, .22), (.46, .22), (.46, .06), (.5, 0)]))
part("slab crate base H", cell(-.06, -.01, box(-.02, -.4175, 1.22, .4175, .012)), cell(-.06, -.01, box(-.02, -.4175, 1.22, .4175, .02)), cell(-.06, 0, box(-.02, -.3775, 1.22, .3775)), None)
part("slab crate floor D@softwood", cell(-.01, .01, box(.02, -.3775, 1.18, .3775)), None, None, None)
for name, u, w in (("rear-right", 0, -.3975), ("rear-left", 0, .3975), ("front-right", 1.2, -.3975), ("front-left", 1.2, .3975)):
    part(f"slab crate post-{name} H", cell(-.01, .77, box(u - .02, w - .02, u + .02, w + .02, .012)), cell(-.01, .77, box(u - .02, w - .02, u + .02, w + .02, .012)), None, None)
part("slab crate rim L", cell(.77, .81, frame((-.02, -.4175, 1.22, .4175, .012), (.012, -.3855, 1.188, .3855, .012))), cell(.77, .81, frame((-.02, -.4175, 1.22, .4175, .012), (.02, -.3775, 1.18, .3775, .02))), None, None)
for name, near, far in (("near", (-.4175, -.3775), (-.4175, -.35)), ("far", (.3775, .4175), (.35, .4175))):
    part(f"sail crate frame-{name} H", None, None, cell(*near, frame((-.62, .1, .62, .97, .02), (-.57, .16, .57, .92, .03))), cell(*far, frame((-.62, .1, .62, .97, 0), (-.5, .22, .5, .86, .05))))
part("cross crate rim-rear L", None, None, cell(-.02, .03, box(.76, -.3775, .81, .3775)), cell(-.02, .1, box(.7, -.35, .81, .35)))
part("cross crate rim-front L", None, None, cell(1.17, 1.22, box(.76, -.3775, .81, .3775)), cell(1.1, 1.22, box(.7, -.35, .81, .35)))
part("sail crate flap L", cell(-.4175, -.405, frame((-.575, .55, .575, .926, .012), (-.557, .58, .557, .908, .012))), cell(-.4175, -.4, frame((-.575, .545, .575, .926, .02), (-.55, .585, .55, .901, .02))), cell(-.4175, -.3825, box(-.57, .54, .57, .59)), None)
part("sail crate sign L", cell(-.4175, -.405, [(-.13, .19), (.13, .19), (.13, .32), (.11, .34), (-.13, .34)]), cell(-.4175, -.4, [(-.13, .185), (.13, .185), (.13, .315), (.105, .34), (-.13, .34)]), None, None)
part("sail crate label-ghost O@galvanised-steel", cell(-.4195, -.4175, [(-.1, .22), (.04, .22), (.055, .235), (.055, .31), (-.1, .31)]), None, None, None)

FINE, WIDE = (-.525, -.375, -.225, -.075, .075, .225, .375, .525), (-.4, -.2, 0, .2, .4)
for name, stands, lies, typical, coarse in (("near", (-.405, -.395), (-.395, -.385), (-.4, -.384), (-.4125, -.3825)), ("far", (.395, .405), (.385, .395), (.384, .4), None)):
    part(f"sail mesh wires-{name} L", cell(*stands, comb(-.58, .58, .235, .245, .93, .15, FINE, .01)), cell(*typical, comb(-.58, .58, .36, .376, .93, .15, WIDE, .016)), coarse and cell(*coarse, [(-.015, .16), (.015, .16), (.015, .92), (-.015, .92)]), None)
    part(f"sail mesh weft-{name} L", cell(*lies, turned(comb(.15, .93, -.58, -.57, .58, -.58, (.3925, .6925, .8425), .01))), None, None, None)
for name, stands, lies, typical, coarse in (("rear", (-.0175, -.0075), (-.0075, .0025), (-.016, 0), (-.015, .015)), ("front", (1.2075, 1.2175), (1.1975, 1.2075), (1.2, 1.216), (1.185, 1.215))):
    part(f"cross mesh wires-{name} L", cell(*stands, turned(comb(-.3775, .3775, .035, .045, .73, -.05, (-.3, -.1835, 0, .1835, .3), .01))), cell(*typical, turned(comb(-.3775, .3775, .16, .176, .73, -.05, (-.1835, 0, .1835), .016))), cell(*coarse, turned(comb(-.3775, .3775, .35, .38, .72, -.04, (-.13, .13), .03))), None)
    part(f"cross mesh weft-{name} L", cell(*lies, comb(-.05, .73, -.3775, -.3675, .3775, -.3775, (.1925, .3425, .4925, .6425), .01)), None, None, None)

for side, x, gone in (("rear", -.3, True), ("front", .3, False)):
    for row, low, high, tone in ((1, -.3545, -.2285, "H"), (2, -.1385, -.008, "L"), (3, .008, .1385, "H"), (4, .2285, .3545, "L")):
        part(f"sail stack box-{side}-{row} {tone}", cell(low, high, box(x - .27, .185, x + .27, .75, .02)), None, None, None)
    for name, sign in (("near", -1), ("far", 1)):
        deep = lambda a, b: sorted((sign * a, sign * b))
        part(f"sail stack face-{name}-{side} O", cell(*deep(.3545, .3665), box(x - .285, .17, x + .285, .765, .012)), cell(*deep(.3465, .3665), box(x - .28, .17, x + .28, .765, .02)), None, None)
        part(f"sail stack spigots-{name}-{side} C@galvanised-steel", cell(*deep(.1385, .2285), disc(x, .4675, .099)), None, None, None)
        part(f"sail stack well-{name}-{side} D@powder-coated-steel", cell(*deep(.3665, .3685), disc(x, .4675, .23)), cell(*deep(.3665, .3705), disc(x, .4675, .24)), None, None)
        if name == "near":
            part(f"sail stack dust-halo-{side} V@powder-coated-steel", cell(*deep(.3665, .3685), halo(x, .4675, .23, .246, .279, .12 if gone else .8)), None, None, None)
        lost = {"near": (7, 6, 5, 4)}.get(name, (None,) * 4) if gone else (None,) * 4
        part(f"sail stack swirl-{name}-{side} C@black-polystyrene",
             cell(*deep(.3685, .3735), wheel(x, .4675, 12, .07, .214, .022, .046, .32, lost[0])),
             cell(*deep(.3705, .3775), wheel(x, .4675, 10, .075, .218, .026, .062, .4, lost[1])),
             cell(*deep(.3665, .3765), wheel(x * .97, .455, 8, .1, .24, .05, .1, .4, lost[2])),
             cell(*deep(.32, .34), wheel(x * .82, .5, 6, .12, .235, .09, .15, .45, lost[3])))
        part(f"sail stack cap-{name}-{side} D@powder-coated-steel", cell(*deep(.3735, .3755), disc(x, .4675, .034, 8)), None, None, None)
        part(f"sail stack plate-{name}-{side} D@powder-coated-steel", None, None, cell(*deep(.33, .3665), box(x - .285, .17, x + .285, .765, .04)), None)
    part(f"sail stack faces-middle-{side} O", cell(-.008, .008, box(x - .285, .17, x + .285, .765, .012)), None, None, None)
for row, low, high, tone in ((1, -.3465, -.2285, "H"), (2, -.1385, 0, "L"), (3, 0, .1385, "H"), (4, .2285, .3465, "L")):
    part(f"sail stack row-{row} {tone}", None, cell(low, high, box(-.565, .18, .565, .755, .025)), None, None)
for name, low, high in (("near", -.2285, -.1385), ("far", .1385, .2285)):
    part(f"sail stack necks-{name} C@galvanised-steel", None, cell(low, high, box(-.4, .3685, .4, .5665, .04)), None, None)
    part(f"sail stack panel-{name} D@powder-coated-steel", None, None, None, cell(*sorted((-.32 if name == "near" else .32, -.28 if name == "near" else .28)), box(-.5, .2, .5, .8)))
part("sail stack half-right H", None, None, cell(-.33, 0, box(-.575, .16, .575, .755, .04)), cell(-.28, 0, box(-.5, .2, .5, .8)))
part("sail stack half-left L", None, None, cell(0, .33, box(-.575, .16, .575, .755, .04)), cell(0, .28, box(-.5, .2, .5, .8)))

part("slab stack lying-face O", cell(.596, .606, box(.015, -.285, .585, .285, .01)), cell(.596, .612, box(.0235, -.274, .5765, .274, .016)), None, None)
hollow("stack", "lying-box", "hull", "galvanised-steel", (.606, .734, box(.03, -.27, .57, .27, .02), .3, .088), (.612, .734, box(.045, -.255, .555, .255, .03), .3, .08), (.596, .734, box(.046, -.264, .554, .264, .05), .3, .07), (.596, .734, box(.0375, -.2625, .5625, .2625), .3, .075))
hollow("stack", "lying-spigot", "cyan", "galvanised-steel", (.734, .779, disc(.3, 0, .099), .3, .08), (.734, .779, disc(.3, 0, .0975), .3, .072), None, None)
hollow("stack", "duct-sleeve", "magenta", "aluminium-flex", (.749, .797, disc(.3, 0, .122), .3, .1), (.749, .797, disc(.3, 0, .135), .3, .0985), (.734, .797, disc(.3, 0, .13), .3, .07), (.734, .797, disc(.3, 0, .16), .3, .075))
for name, low, high, end in (("a", .2, .262, .672), ("b", .264, .336, .63), ("c", .338, .4, .69)):
    part(f"cross stack duct-tail-{name} M@aluminium-flex", cell(low, high, [(.734, -.118), (.756, -.118), (.756, -.27), (.744, -.31), (.712, -.342), (end, -.342), (end + .012, -.326), (.705, -.326), (.728, -.302), (.734, -.284)]), None, None, None)
part("cross stack duct-tail M@aluminium-flex", None,
     cell(.2, .4, [(.734, -.128), (.76, -.128), (.76, -.27), (.744, -.315), (.71, -.345), (.63, -.345), (.64, -.32), (.7, -.32), (.722, -.3), (.734, -.284)]),
     cell(.18, .42, [(.734, -.135), (.775, -.135), (.775, -.29), (.72, -.372), (.6, -.372), (.6, -.325), (.7, -.325), (.734, -.284)]),
     cell(.18, .42, [(.734, -.165), (.79, -.165), (.79, -.3), (.74, -.348), (.5, -.348), (.5, -.27), (.734, -.27)]))
for name, u in (("rear", .06), ("front", .5)):
    strap = [(.734, -.272), (.768, -.272), (.768, -.262), (.741, -.255), (.741, .255), (.768, .262), (.768, .272), (.734, .272)]
    part(f"cross stack lying-strap-{name} D", cell(u, u + .04, strap), None, None, None)
part("slab stack dust-wipe O@galvanised-steel", cell(.734, .737, [(.4, .11), (.46, .11), (.36, .24), (.3, .24)]), None, None, None)

part("slab ceiling-grid grid L@powder-coated-steel", cell(0, .032, frame((-.5995, -.312, .5995, .312, .01), (-.5865, -.2865, .5865, .2865, 0))), cell(0, .036, frame((-.5995, -.315, .5995, .315, .02), (-.5775, -.275, .5775, .275, 0))), cell(0, .045, frame((-.5995, -.32, .5995, .32, 0), (-.555, -.265, .555, .265, 0))), cell(0, .075, frame((-.6, -.33, .6, .33, 0), (-.5625, -.2625, .5625, .2625, 0))))
part("slab ceiling-grid grid-cross L@powder-coated-steel", cell(0, .032, box(-.0135, -.2865, .0135, .2865)), cell(0, .036, box(-.0225, -.275, .0225, .275)), cell(0, .045, box(-.045, -.265, .045, .265)), cell(0, .075, box(-.0375, -.2625, .0375, .2625)))
part("slab diffuser-1 d1-face O", cell(0, .01, box(.015, -.285, .585, .285, .01)), cell(0, .016, box(.0235, -.274, .5765, .274, .016)), None, None)
hollow("diffuser-1", "d1-box", "hull-lift", "galvanised-steel", (.01, .138, box(.03, -.27, .57, .27, .02), .3, .088), (.016, .138, box(.045, -.255, .555, .255, .03), .3, .08), (0, .138, box(.046, -.264, .554, .264, .05), .3, .07), (0, .138, box(.0375, -.2625, .5625, .2625), .3, .075))
hollow("diffuser-1", "d1-spigot", "cyan", "galvanised-steel", (.138, .183, disc(.3, 0, .0995), .3, .08), (.138, .183, disc(.3, 0, .0995), .3, .072), (.138, .183, disc(.3, 0, .125), .3, .07), (.138, .183, disc(.3, 0, .15), .3, .075))
part("slab diffuser-1 d1-swirl C@black-polystyrene", cell(-.004, 0, wheel(.3, 0, 12, .07, .214, .022, .046, .32)), cell(-.006, 0, wheel(.3, 0, 10, .075, .218, .026, .062, .4)), None, None)
for name, u in (("rear", .06), ("front", .5)):
    strap = [(.138, -.272), (.172, -.272), (.172, -.262), (.145, -.255), (.145, .255), (.172, .262), (.172, .272), (.138, .272)]
    part(f"cross diffuser-1 d1-strap-{name} D", cell(u, u + .04, strap), None, None, None)
hollow("duct-collar", "collar", "magenta", "aluminium-flex", (.012, .118, disc(.3, 0, .122), .3, .1005), (.018, .118, disc(.3, 0, .135), .3, .1005), (.008, .118, disc(.3, 0, .165), .3, .126), (.008, .118, disc(.3, 0, .2), .3, .151))
shaft("stack", "lying-neck", .798, ("cyan", .1), ("cyan", .0985), None, None)
shaft("stack", "lying-shaft", .799, ("holo", .08), ("holo", .072), ("hull-deep", .07), ("hull-deep", .075))
shaft("diffuser-1", "d1-shaft", .184, ("holo", .08), ("holo", .072), ("hull-deep", .07), ("hull-deep", .075))
shaft("duct-collar", "collar-neck", .119, ("cyan", .1), ("cyan", .1), ("cyan", .125), ("cyan", .15))
shaft("duct-collar", "collar-shaft", .12, ("holo", .08), ("holo", .072), ("hull-deep", .07), ("hull-deep", .075))
for bone, inner, outer, low, high in (("rear", .2735, .286, .254, .27), ("front", .2875, .3, .272, .288)):
    for name, side in (("right", -1), ("left", 1)):
        part(f"cross hangers-{bone} rod-{bone}-{name} O@galvanised-steel", cell(-.01, .45, box(-.00625, min(side * inner, side * outer), .00625, max(side * inner, side * outer), .003)), cell(-.01, .45, box(-.008, min(side * low, side * high), .008, max(side * low, side * high))), None, None)
part("slab hangers-rear stirrup-rear O@galvanised-steel", None, None, cell(-.065, -.035, [(-.015, -.255), (.45, -.255), (.45, -.225), (.015, -.225), (.015, .225), (.45, .225), (.45, .255), (-.015, .255)]), cell(-.08, -.04, [(-.02, -.25), (.45, -.25), (.45, -.21), (.02, -.21), (.02, .21), (.45, .21), (.45, .25), (-.02, .25)]))
part("slab hangers-front stirrup-front O@galvanised-steel", None, None, cell(.035, .065, [(-.015, -.215), (.45, -.215), (.45, -.185), (.015, -.185), (.015, .185), (.45, .185), (.45, .215), (-.015, .215)]), cell(.04, .08, [(-.02, -.2), (.45, -.2), (.45, -.16), (.02, -.16), (.02, .16), (.45, .16), (.45, .2), (-.02, .2)]))

s.finish(
    ["A mesh box of used swirl diffusers as a cage of light: cyan pinwheels in dark wells behind the wires, one of them with a lost blade, two navy plenum boxes with round open spigots on top, and a torn duct end in magenta over the edge.",
     "Eine Gitterbox mit gebrauchten Drallauslässen als Lichtkäfig: zyanblaue Windräder in dunklen Mulden hinter den Drähten, einem fehlt eine Lamelle, obenauf zwei marineblaue Anschlusskästen mit runden offenen Stutzen und ein abgerissenes Rohrende in Magenta über der Kante.",
     "Box 1.24 by 0.835 by 0.97 m on four tapered feet; eight diffusers of 0.6 m on edge in four rows, spigot against spigot, two lying face down in a piece of ceiling grid; pinwheels 0.42 to 0.48 m across.",
     "Box 1,24 mal 0,835 mal 0,97 m auf vier verjüngten Füssen; acht Auslässe von 0,6 m hochkant in vier Reihen, Stutzen an Stutzen, zwei mit der Front nach unten in einem Stück Deckenraster; Windräder 0,42 bis 0,48 m gross."],
    [["The 24 straight blades of a face become a pinwheel of 12 leaning ones cut from one plate; the wires stand at 150 instead of 50 mm and are drawn as combs; each lying box is a thick block with a round shaft down to its face; the four lugs are the turned-up ends of two straps; the duct end is torn into three strips; the dust beyond the blade tips of the two near faces is a visor ring round each well, thrown out in six leaning fins; the label ghost and a wiped stripe in the dust are pale plates.",
      "Aus den 24 geraden Lamellen einer Front wird ein Windrad aus 12 schrägen, aus einer Platte geschnitten; die Drähte stehen im Abstand von 150 statt 50 mm und sind als Kämme gezeichnet; jeder liegende Kasten ist ein dicker Block mit rundem Schacht bis zur Front; die vier Laschen sind die aufgebogenen Enden zweier Bänder; das Rohrende ist in drei Streifen gerissen; der Staub jenseits der Lamellenspitzen der beiden nahen Fronten ist ein Visierring um jede Mulde, in sechs schrägen Finnen hinausgeschleudert; Etikettenrest und Wischspur im Staub sind helle Platten.",
      "Single floor boards, rivets, screws of the caps, rust strokes, latches, the perforated plate inside the boxes.",
      "Einzelne Bodenbretter, Nieten, Schrauben der Kappen, Roststriche, Verschlüsse, das Lochblech in den Kästen."],
     ["Ten blades per pinwheel; one comb per wall with wires of 16 mm at 200 mm; each row of two diffusers is one long box, the spigot pairs are two cyan bars between the rows; the duct end is one bent strip.",
      "Zehn Lamellen je Windrad; ein Kamm je Wand mit Drähten von 16 mm im Abstand von 200 mm; jede Reihe aus zwei Auslässen ist ein langer Kasten, die Stutzenpaare sind zwei zyanblaue Balken zwischen den Reihen; das Rohrende ist ein gebogener Streifen.",
      "Caps, straps with their lugs, floor, dust rings, label ghost, wiped stripe.",
      "Kappen, Bänder mit Laschen, Boden, Staubringe, Etikettenrest, Wischspur."],
     ["Posts, rim and base of a long side are one frame of 50 mm; the dark well grows over the whole face and carries eight broad blades; the stack is two halves; the mesh is one wire on the near side and two on each end; each pair of hanger rods is one stirrup that rests inside the box.",
      "Pfosten, Rand und Fuss einer Längsseite sind ein Rahmen von 50 mm; die dunkle Mulde wächst über die ganze Front und trägt acht breite Lamellen; der Stapel besteht aus zwei Hälften; das Gitter ist ein Draht auf der nahen Seite und zwei an jedem Ende; jedes Paar Abhängestäbe ist ein Bügel, der im Kasten ruht.",
      "Flap frame, sign plate, separate rows and spigot pairs, the mesh of the far side, the pale edge of the lying faces.",
      "Klappenrahmen, Schild, einzelne Reihen und Stutzenpaare, das Gitter der fernen Seite, der helle Rand der liegenden Fronten."],
     ["Two frames of 120 mm on two skids hold a dark panel with two cyan pinwheels of six broad blades, the left one with its gap; above, one cyan and one magenta ring and the duct end as a band of 240 mm.",
      "Zwei Rahmen von 120 mm auf zwei Kufen halten eine dunkle Tafel mit zwei zyanblauen Windrädern aus sechs breiten Lamellen, das linke mit seiner Lücke; darüber ein zyanblauer und ein magentafarbener Ring und das Rohrende als Band von 240 mm.",
      "Mesh, rail, single feet, the gap between the diffusers.",
      "Gitter, Riegel, einzelne Füsse, der Spalt zwischen den Auslässen."]])
fine_lines(s, {50: .11, 100: .09, 200: .07, 500: .04}, {50: .1, 100: .1, 200: .07, 500: .05})
paint_order(s)
seat_shafts()
