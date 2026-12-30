"""🍂 Aquarell sheet of the used leaf collection cart: a wet sienna heap of leaves behind a see-through zinc cage of single brush lines, one faded red rim, the leaf rake standing over the corner."""
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import flowing, E_, F_, P_, K, text, ring, lathe, stroke
from garden import Garden
from ra33_joinery import pool

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT = "🪑️objects/used-leaf-collection-cart", "axle"
TUBE, MESH, DECK, RUBBER, RED, LEAF, ASH, SPRING = "steel-galvanised", "mesh-galvanised", "plywood-film-faced", "rubber", "steel-red-paint", "leaf-litter", "ash-wood", "spring-steel"
INK = {"zinc": (TUBE, "ultramarine-pale", .88), "zinc2": (TUBE, "neutral-tint", .62), "rust": (TUBE, "burnt-sienna", .66), "wire": (MESH, "ultramarine-pale", .9), "patch": (MESH, "ultramarine-pale", .85), "tie": (MESH, "burnt-sienna", .66),
       "deck": (DECK, "neutral-tint-pale", .85), "worn": (DECK, "burnt-sienna-pale", .8), "grip": (RUBBER, "neutral-tint", .62), "leaf": (LEAF, "burnt-sienna-pale", .92), "leaf2": (LEAF, "burnt-sienna", .66), "humus": (LEAF, "sepia", .5),
       "gold": (LEAF, "yellow-ochre", .72), "wine": (LEAF, "alizarin", .66), "ash": (ASH, "neutral-tint-pale", .88), "ash2": (ASH, "neutral-tint", .6), "tine": (SPRING, "burnt-sienna-pale", .9), "tine2": (SPRING, "burnt-sienna", .66)}
NOTES = text("Used leaf collection cart painted wet: the heap of autumn leaves is the picture, sienna and ochre washes with a pooled sepia foot, seen through a cage of pale ultramarine tubes and thin neutral wires; the bent mesh field, the wire patch, the one faded red rim and the rusty rake stay as touches of the brush.",
             "Gebrauchter Laubsammelwagen, nass gemalt: der Haufen Herbstlaub ist das Bild, Lavierungen in Siena und Ocker mit gestautem Sepia am Fuß,"
             " gesehen durch einen Korb aus hellen Ultramarin-Rohren und dünnen neutralen Drähten; das eingedrückte Gitterfeld, der Drahtflicken, die eine verblasste rote Felge und der rostige Laubbesen bleiben als Tupfer des Pinsels.")


def hide(p, view, *ids):
    """🙈 Takes bodies out of the one view in which an equal one covers them completely."""
    p.s.views[view] = [shape for shape in p.s.views[view] if shape["id"] not in ids]


def strokes(s, id, bone, lines, ink, z):
    """🪥 Several hand-bowed brush lines (x0, y0, x1, y1, half width, bow) of one load in the side elevation as one wash without a line."""
    rings = []
    for x0, y0, x1, y1, h, b in lines:
        upright = abs(y1 - y0) > abs(x1 - x0)
        a, c = ((h, 0), (b, 0)) if upright else ((0, h), (0, b))
        mx, my = (x0 + x1) / 2 + c[0], (y0 + y1) / 2 + c[1]
        rings.append([(x0 - a[0], y0 - a[1], K), (mx - a[0], my - a[1]), (x1 - a[0], y1 - a[1], K), (x1 + a[0], y1 + a[1], K), (mx + a[0], my + a[1]), (x0 + a[0], y0 + a[1], K)])
    s.wash(E_, id, bone, rings[0], INK[ink][1], INK[ink][2], z, role="texture", holes=rings[1:])


def wire(p, id, bone, a, b, r, count=1, step=(0, 0, 0)):
    """🧵 A row of parallel mesh wires of the model between two world points."""
    at = p.local(bone, a)
    far = p.local(bone, tuple(q + d for q, d in zip(a, step)))
    p.add(stroke(id, bone, MESH, "ultramarine-pale", at, p.local(bone, b), r, r, role="texture", tone=.9, repeat={"count": count, "translation": [round(f - o, 5) for f, o in zip(far, at)]} if count > 1 else None))


def wheel(p, side, wide, tyre, wall, rim):
    """🛞 The turned wheel of one side: pale tyre, darker wall ring, rim and its darker edge."""
    material, pale, full = (RED, "alizarin-pale", "alizarin") if side == "r" else (TUBE, "ultramarine-pale", "neutral-tint")
    bone, axis, at = f"wheel-{side}", [0, 0, 1], [0, 0, 0]
    p.add(lathe(f"tyre-{side}", bone, RUBBER, "neutral-tint-pale", tyre, axis, at, tone=.82), lathe(f"tyre-wall-{side}", bone, RUBBER, "neutral-tint", wall, axis, at, role="texture", tone=.6),
          lathe(f"rim-{side}", bone, material, pale, rim, axis, at, tone=.88),
          lathe(f"rim-edge-{side}", bone, material, full, [[-wide, .094], [-wide, .114], [wide, .114], [wide, .094], [-wide, .094]], axis, at, role="texture", tone=.62))


def mound(p, id, z, rings, steps=3):
    """⛰️ A leaf mound swelling smoothly through hand-placed world rings (x, y, z, half x, half z, exponent)."""
    p.cloud(id, "leaves", "leaf", z, *((x, y, w, a, b, e) for y, x, w, a, b, e in flowing([(y, x, w, a, b, e) for x, y, w, a, b, e in rings], steps)))


def touch(p, id, ink, centre, radii, tilt=0.0, bone="leaves"):
    """🍁 A second wash of the model as a soft lens half sunk into the heap."""
    material, swatch, tone = INK[ink]
    p.add(p.s.cloud(id, bone, material, swatch, centre, radii, role="texture", tone=tone, tilt=tilt))


def sickle(p, id, ink, centre, half, steps):
    """🌙 A second wash of the model as a curved, tapering stroke round a mound: world centre (x, z), half extents (x, z) of its path and per point (degrees from ahead, left positive; height; thickness)."""
    material, swatch, tone = INK[ink]
    points = [(*p.local("leaves", (centre[0] + half[0] * math.cos(math.radians(a)), y, centre[1] + half[1] * math.sin(math.radians(a)))), t, t) for a, y, t in steps]
    p.tube(id, "leaves", points, swatch, material, tone, 0, line=False, views=())


def s50(p):
    s = p.s
    for side, z in (("r", -.335), ("l", .335)):
        p.branch(f"side-{side}", "chassis", "zinc", (5.0, 2.0 if side == "r" else 2.05, 5.0), (-.635, .03, z, .015), (-.637, .5, z, .015), (-.634, .966, z, .015), (-.617, .985, z, .015), (-.1, .983, z, .015), (.466, .986, z, .015), (.485, .967, z, .015), (.487, .62, z, .015), (.485, .294, z, .015), (.466, .275, z, .015), (-.1, .273, z, .015), (-.62, .276, z, .015))
        p.branch(f"foot-{side}", "chassis", "grip", (5.2, 2.2, 1.2), (-.635, .01, z, .02), (-.635, .032, z, .019))
        p.branch(f"skid-{side}", "chassis", "zinc2", (5.1, 5.6, 1.1), (.405, .256, z, .011), (.47, .243, z, .013), (.516, .238, z, .014))
        p.branch(f"bracket-{side}", "chassis", "zinc2", (5.1, 1.9, 1.0), (.0, .262, z, .012), (.001, .206, z, .014))
        p.branch(f"rail-shade-{side}", "chassis", "zinc2", (5.15, 1.95, 1.05), (-.32, .266, z, .008), (.1, .263, z, .01), (.455, .266, z, .008))
        p.branch(f"post-shade-{side}", "chassis", "zinc2", (5.15, 5.65, 4.9), (.494, .4, z * 1.012, .008), (.496, .58, z * 1.014, .01), (.494, .8, z * 1.012, .008))
        p.dab(f"rust-top-{side}", "chassis", "rust", (5.3, 5.7, 5.3), (.478, .945, z), (.019, .038, .02))
        p.dab(f"rust-leg-{side}", "chassis", "rust", (5.3, 2.3, 1.3), (-.633, .235, z), (.019, .045, .02))
    p.branch("cross-top-front", "chassis", "zinc", (4.9, 5.5, 5.1), (.485, .985, -.33, .015), (.487, .983, 0, .015), (.485, .985, .33, .015))
    p.branch("cross-bottom-front", "chassis", "zinc", (4.9, 5.4, 1.4), (.485, .275, -.33, .015), (.486, .272, 0, .015), (.485, .275, .33, .015))
    p.branch("cross-top-rear", "chassis", "zinc", (4.9, 1.5, 5.1), (-.635, .985, -.33, .015), (-.637, .983, 0, .015), (-.635, .985, .33, .015))
    p.branch("cross-bottom-rear", "chassis", "zinc", (4.9, 1.4, 1.4), (-.635, .275, -.33, .015), (-.636, .273, 0, .015), (-.635, .275, .33, .015))
    for name, x in (("a", -.255), ("b", .115)):
        p.add(stroke(f"cross-mid-{name}", "chassis", TUBE, "ultramarine-pale", p.local("chassis", (x, .274, -.325)), p.local("chassis", (x, .275, .325)), .014, .014, tone=.8))
    p.branch("push-bar", "chassis", "zinc", (5.4, 1.2, 5.5), (-.64, .987, -.335, .0135), (-.755, 1.014, -.336, .0135), (-.78, 1.021, -.318, .0135), (-.783, 1.02, 0, .0135), (-.78, 1.019, .318, .0135), (-.755, 1.013, .336, .0135), (-.64, .987, .335, .0135))
    p.branch("grip-r", "chassis", "grip", (5.5, 1.3, 5.6), (-.781, 1.021, -.295, .02), (-.783, 1.02, -.17, .021), (-.782, 1.02, -.055, .019))
    p.branch("grip-l", "chassis", "grip", (5.5, 1.3, 5.6), (-.782, 1.02, .075, .018), (-.783, 1.02, .19, .021), (-.78, 1.019, .295, .02))
    p.branch("axle", "axle", "zinc", (6.8, 1.6, .9), (0, .2, -.478, .0135), (.001, .199, 0, .0135), (0, .2, .478, .0135))
    p.cloud("deck-rear", "chassis", "deck", (2.5, 1.45, 2.5), (-.348, .287, 0, .27, .318, 30), (-.348, .295, .002, .272, .32, 30), (-.348, .303, 0, .27, .318, 30))
    p.cloud("deck-front", "chassis", "deck", (2.5, 1.45, 2.5), (.196, .287, 0, .272, .318, 30), (.196, .295, .001, .274, .32, 30), (.196, .303, 0, .272, .318, 30))
    p.cloud("drag-a", "chassis", "worn", (2.55, 1.46, 2.6), (.08, .3, .1, .27, .03, 2.4), (.1, .306, .108, .29, .036, 2.4), (.12, .309, .112, .25, .022, 2.4))
    p.cloud("drag-b", "chassis", "worn", (2.55, 1.46, 2.6), (.2, .3, -.09, .16, .042, 2.4), (.21, .306, -.098, .185, .05, 2.4), (.22, .309, -.1, .15, .034, 2.4))
    hide(p, E_, "drag-a", "drag-b"); hide(p, F_, "drag-a", "drag-b")
    mound(p, "heap", 3.0, [(-.075, .304, 0, .5, .275, 3), (-.08, .345, .004, .515, .287, 3), (-.09, .41, -.002, .485, .27, 2.7), (-.11, .465, .006, .4, .215, 2.4), (-.12, .5, .01, .24, .13, 2.1)])
    mound(p, "mound-rear", 3.2, [(-.22, .31, .01, .25, .21, 2.2), (-.22, .4, .01, .29, .235, 2.2), (-.225, .49, .02, .265, .222, 2.1), (-.2, .58, .008, .2, .172, 2.1), (-.185, .648, -.004, .11, .1, 2), (-.19, .676, 0, .03, .03, 2)])
    mound(p, "mound-front", 3.15, [(.2, .31, -.01, .2, .21, 2.2), (.2, .38, -.01, .225, .23, 2.2), (.205, .45, -.02, .2, .205, 2.1), (.19, .525, -.012, .145, .15, 2), (.195, .582, -.02, .075, .08, 2), (.2, .6, -.02, .02, .02, 2)])
    s.glaze(E_, "arc-rear", "leaves", [(-.105, .645), (-.02, .575), (.03, .485), (.035, .405), (-.03, .385), (-.13, .4), (-.055, .455), (-.045, .52), (-.085, .59)], "burnt-sienna", .64, 3.3)
    s.glaze(E_, "arc-front", "leaves", [(.27, .555), (.345, .5), (.395, .415), (.42, .345), (.39, .312), (.27, .314), (.17, .325), (.265, .37), (.31, .425), (.3, .495)], "burnt-sienna", .64, 3.32)
    s.glaze(E_, "foot-pool", "leaves", [(-.42, .345), (-.27, .37), (-.12, .352), (.04, .366), (.16, .345), (.13, .312), (-.1, .308), (-.38, .312)], "burnt-sienna", .6, 3.28)
    s.glaze(E_, "foot-core", "leaves", [(.23, .334), (.33, .358), (.395, .372), (.402, .33), (.37, .314), (.26, .314)], "sepia", .5, 3.4)
    s.glaze(F_, "arc-rear", "leaves", [(.09, .64), (.175, .57), (.225, .485), (.265, .4), (.25, .318), (.08, .314), (.13, .36), (.17, .43), (.155, .52), (.115, .59)], "burnt-sienna", .64, 3.3)
    s.glaze(F_, "arc-front", "leaves", [(-.2, .4), (-.09, .43), (.03, .395), (.11, .345), (.02, .315), (-.17, .318), (-.235, .345)], "burnt-sienna", .55, 3.32)
    s.glaze(F_, "foot-core", "leaves", [(.13, .335), (.2, .372), (.255, .368), (.25, .32), (.16, .314)], "sepia", .5, 3.4)
    s.glaze(P_, "arc-rear", "leaves", [(-.02, .13), (.045, .03), (.04, -.09), (-.03, -.18), (-.14, -.225), (-.27, -.215), (-.18, -.17), (-.08, -.12), (-.035, -.04), (-.035, .05)], "burnt-sienna", .64, 3.3)
    s.glaze(P_, "arc-front", "leaves", [(.36, .08), (.415, -.02), (.405, -.14), (.33, -.225), (.22, -.245), (.12, -.235), (.22, -.19), (.3, -.13), (.335, -.04)], "burnt-sienna", .64, 3.32)
    s.glaze(P_, "corner-pool", "leaves", [(-.52, .15), (-.44, .235), (-.3, .262), (-.36, .22), (-.45, .14), (-.5, .05)], "burnt-sienna", .55, 3.34)
    s.glaze(P_, "foot-core", "leaves", [(.27, -.215), (.36, -.185), (.41, -.12), (.4, -.19), (.33, -.245)], "sepia", .5, 3.4)
    sickle(p, "arc-rear-low", "leaf2", (-.215, .015), (.266, .216), [(28, .56, .018), (4, .51, .04), (-24, .475, .05), (-56, .46, .046), (-88, .47, .032), (-112, .49, .014)])
    sickle(p, "arc-rear-side", "leaf2", (-.215, .015), (.268, .218), [(62, .5, .014), (86, .465, .034), (112, .455, .042), (140, .47, .03), (160, .5, .012)])
    sickle(p, "arc-front-low", "leaf2", (.2, -.015), (.206, .203), [(58, .47, .014), (30, .435, .036), (2, .415, .046), (-30, .41, .046), (-62, .42, .034), (-94, .44, .014)])
    touch(p, "foot-right", "leaf2", (-.1, .37, -.235), (.3, .05, .06), 2)
    touch(p, "foot-core", "humus", (.37, .345, -.14), (.07, .04, .1), -14)
    for k, (ink, x, y, z, a, b, t) in enumerate((("gold", -.33, .605, -.13, .034, .017, 38), ("gold", -.12, .655, -.06, .036, .018, -28), ("wine", -.215, .54, -.2, .03, .017, 12), ("gold", -.44, .45, -.17, .036, .018, 48), ("wine", .13, .565, -.1, .03, .016, 30), ("gold", .235, .52, -.15, .035, .018, -32), ("gold", -.03, .425, -.245, .036, .018, -10), ("wine", -.34, .4, -.24, .03, .016, -20),
                                                    ("gold", -.28, .645, .08, .034, .018, 20), ("wine", -.1, .63, .1, .032, .018, -34), ("gold", .24, .565, .06, .034, .018, -18), ("gold", .33, .46, .1, .035, .018, -50), ("gold", -.4, .5, .12, .035, .018, 40))):
        p.dab(f"leaf-{k}", "leaves", ink, 3.6 + k * .001, (x, y, z), (a, b, a * .8))
        if z > 0: hide(p, E_, f"leaf-{k}")
        if x < 0: hide(p, F_, f"leaf-{k}")
        if y < .5: hide(p, P_, f"leaf-{k}")
    verticals = [(-.54, .004), (-.45, -.003), (-.36, .003), (-.29, -.002), (.03, .003), (.12, -.004), (.21, .003), (.3, -.002), (.39, .004)]
    strokes(s, "mesh-uprights", "chassis", [(x, .29, x + b, .97, .005, b) for x, b in verticals], "wire", 4.5)
    strokes(s, "mesh-levels", "chassis", [(-.62, y, -.28, y + b, .005, b) for y, b in ((.39, .003), (.49, -.003), (.59, .002), (.69, -.004), (.79, .003), (.89, -.002))] + [(.02, y, .47, y - b, .005, b) for y, b in ((.39, -.003), (.49, .003), (.59, -.002), (.69, .003), (.79, -.003), (.89, .002))], "wire", 4.51)
    strokes(s, "mesh-dent", "chassis", [(-.215, .29, -.205, .94, .005, .012), (-.14, .29, -.146, .93, .006, -.01), (-.06, .29, -.055, .945, .005, .012)] + [(-.28, y, .02, y, .005, b) for y, b in ((.39, -.008), (.49, -.014), (.59, -.018), (.69, -.024), (.79, -.03), (.89, -.036))], "wire", 4.52)
    strokes(s, "dent-shade", "chassis", [(-.14, .29, -.146, .93, .006, -.01)], "wire", 4.53)
    s.pencil(E_, "dent-top", "chassis", [(-.29, .962), (-.21, .94), (-.14, .918), (-.06, .94), (.03, .964)], 4.6)
    s.pencil(E_, "dent-crease", "chassis", [(-.14, .915), (-.149, .7), (-.138, .5), (-.143, .3)], 4.6)
    s.pencil(P_, "dent-top", "chassis", [(-.3, -.322), (-.2, -.308), (-.14, -.293), (-.06, -.308), (.04, -.322)], 5.4)
    for name, z in (("l", .335), ("r", -.335)):
        for part, x, count in (("rear", -.54, 3), ("front", .03, 5)) if name == "r" else (("all", -.54, 11),):
            wire(p, f"side-{name}-{part}-uprights", "chassis", (x, .285, z), (x + .002, .975, z), .004, count, (.09, 0, 0))
        for part, x0, x1 in (("rear", -.62, -.28), ("front", .02, .475)) if name == "r" else (("all", -.62, .475),):
            wire(p, f"side-{name}-{part}-levels", "chassis", (x0, .39, z), (x1, .392, z), .004, 6, (0, .1, 0))
    wire(p, "dent-levels-a", "chassis", (-.28, .39, -.335), (-.14, .38, -.295), .004, 6, (0, .098, 0))
    wire(p, "dent-levels-b", "chassis", (-.14, .38, -.295), (.02, .39, -.335), .004, 6, (0, .098, 0))
    for k, (x, z, top) in enumerate(((-.21, -.315, .945), (-.14, -.295, .92), (-.06, -.315, .945))):
        wire(p, f"dent-upright-{k}", "chassis", (x, .285, z), (x + .004, top, z), .004)
    for part, bone, x, zed in (("rear", "chassis", -.635, 1.7), ("gate", "gate", .492, 5.0)):
        for k, z in enumerate((-.2, -.1, 0, .1, .2)):
            p.branch(f"{part}-upright-{k}", bone, "wire", (4.8, zed, 1.35), (x, .32, z, .005), (x + .003, .63, z + (.003, -.002, .004, -.003, .002)[k], .005), (x, .945, z, .005))
        for k, y in enumerate((.42, .52, .62, .72, .82)):
            p.branch(f"{part}-level-{k}", bone, "wire", (4.8, zed + .01, 1.35), (x, y, -.295, .005), (x + .003, y + (.002, -.003, .003, -.002, .003)[k], 0, .005), (x, y, .295, .005))
        hide(p, E_, *(f"{part}-{way}-{k}" for way in ("upright", "level") for k in range(5)))
    p.branch("gate-frame", "gate", "zinc", (4.85, 5.2, 1.5), (.489, .316, .02, .0115), (.489, .314, .28, .0115), (.489, .332, .299, .0115), (.491, .63, .301, .0115), (.489, .928, .299, .0115), (.489, .945, .28, .0115), (.491, .943, 0, .0115), (.489, .945, -.28, .0115), (.489, .928, -.299, .0115), (.491, .63, -.301, .0115), (.489, .332, -.299, .0115), (.489, .314, -.28, .0115), (.489, .316, .0, .0115))
    p.branch("gate-shade", "gate", "zinc2", (4.86, 5.25, 1.51), (.498, .36, .304, .008), (.499, .52, .306, .009), (.498, .7, .304, .007))
    p.branch("gate-bolt", "gate", "zinc2", (4.87, 5.3, 1.52), (.503, .372, 0, .01), (.504, .3, .001, .012))
    p.dab("patch", "gate", "patch", (4.88, 5.05, 1.53), (.497, .47, .17), (.007, .056, .058))
    p.branch("tie-a", "gate", "tie", (4.89, 5.35, 1.54), (.505, .422, .122, .006), (.507, .472, .172, .006), (.505, .52, .219, .006))
    p.branch("tie-b", "gate", "tie", (4.89, 5.35, 1.54), (.505, .52, .124, .006), (.507, .47, .168, .006), (.505, .421, .22, .006))
    s.glaze(E_, "wheel-paper", "axle", ring(0, .2, [.196, .194, .196, .195, .196, .194, .196, .195]), "paper", .98, 5.9)
    s.glaze(E_, "wheel-paper-2", "axle", ring(0, .2, [.195, .193, .195, .194, .195, .193, .195, .194]), "paper", .98, 5.91)
    s.wash(E_, "tyre-r", "wheel-r", ring(0, .2, [.2, .198, .196, .199, .2, .197, .199, .196, .2, .198, .2, .197, .2, .199, .197, .2]), "neutral-tint-pale", .82, 6.0, holes=[ring(0, .2, [.112, .108, .113, .109, .111, .114, .108, .112, .11, .113])])
    s.glaze(E_, "tyre-shade", "axle", [(.168, .272), (.187, .195), (.168, .112), (.112, .049), (.04, .018), (-.045, .016), (-.108, .044), (-.06, .078), (.01, .079), (.075, .1), (.114, .148), (.123, .208), (.138, .252)], "neutral-tint", .62, 6.1)
    s.glaze(E_, "tyre-core", "axle", [(.015, .022), (.085, .044), (.136, .09), (.103, .079), (.05, .048)], "sepia", .5, 6.2)
    s.wash(E_, "rim-r", "wheel-r", ring(0, .2, [.106, .102, .107, .103, .105, .107, .102, .106, .104, .107]), "alizarin-pale", .9, 6.3, holes=[[(-.066, .24), (-.05, .262), (-.031, .254), (-.045, .236)]])
    s.glaze(E_, "rim-shade", "axle", [(.082, .236), (.092, .192), (.07, .135), (.02, .108), (-.035, .112), (.018, .134), (.052, .165), (.062, .208)], "alizarin", .66, 6.4)
    s.glaze(E_, "rim-rust", "wheel-r", [(-.07, .234), (-.052, .238), (-.044, .222), (-.057, .208), (-.074, .216)], "burnt-sienna", .66, 6.45)
    s.pencil(E_, "rim-dish", "wheel-r", ring(0, .2, [.047, .044, .048, .045, .047, .044]), 6.5, closed=True)
    s.pencil(E_, "valve", "wheel-r", [(.062, .262), (.078, .278)], 6.5)
    for side, a, b in (("r", -.482, -.378), ("l", .378, .482)):
        m = (a + b) / 2
        s.wash(F_, f"tyre-{side}", f"wheel-{side}", [(a + .012, .006), (m, .0), (b - .012, .005), (b, .05), (b + .001, .2), (b - .001, .345), (b - .014, .394), (m, .4), (a + .013, .395), (a, .35), (a - .001, .2), (a + .001, .055)], "neutral-tint-pale", .82, 2.6)
        s.glaze(F_, f"tyre-shade-{side}", "axle", [(m + .012, .02), (b - .014, .016), (b - .009, .07), (b - .008, .2), (b - .016, .31), (m + .02, .24), (m + .016, .1)], "neutral-tint", .62, 2.7)
        s.wash(P_, f"tyre-{side}", f"wheel-{side}", [(-.198, a + .014), (-.15, a + .001), (0, a), (.152, a + .001), (.199, a + .015), (.2, b - .013), (.15, b - .001), (0, b), (-.152, b - .001), (-.2, b - .014)], "neutral-tint-pale", .82, 1.6)
        s.glaze(P_, f"tyre-shade-{side}", "axle", [(-.09, a + .01), (.06, a + .008), (.172, a + .012), (.189, m), (.165, m + .012), (.12, a + .038), (.0, a + .03)], "neutral-tint", .62, 1.7)
        wheel(p, side, .036, [[-.042, .11], [-.05, .135], [-.05, .17], [-.036, .193], [0, .2], [.036, .193], [.05, .17], [.05, .135], [.042, .11], [-.042, .11]], [[-.0535, .128], [-.0535, .163], [.0535, .163], [.0535, .128], [-.0535, .128]],
              [[-.046, 0], [-.045, .03], [-.02, .042], [-.014, .088], [-.034, .1], [-.034, .111], [.034, .111], [.034, .1], [.014, .088], [.02, .042], [.045, .03], [.046, 0]])
    p.dab("rim-chip", "wheel-r", "rust", 6.45, (-.058, .226, -.448), (.022, .026, .008))
    hide(p, E_, "rim-chip"); hide(p, F_, "rim-chip"); hide(p, P_, "rim-chip")
    p.branch("rack-cup", "chassis", "zinc2", (6.9, 2.15, 1.55), (-.64, .165, -.4, .022), (-.64, .232, -.4, .023))
    p.branch("rack-lug", "chassis", "zinc2", (4.95, 2.1, 1.54), (-.636, .2, -.345, .01), (-.638, .2, -.39, .01))
    p.branch("rack-clip", "chassis", "zinc2", (7.2, 2.35, 5.2), (-.636, .905, -.34, .009), (-.65, .907, -.385, .01), (-.652, .906, -.422, .011))
    p.branch("rake-handle", "rake", "ash", (7.0, 2.25, 6.0), (-.652, .19, -.4, .0145), (-.657, .55, -.401, .0145), (-.65, .95, -.399, .0145), (-.64, 1.25, -.401, .014), (-.636, 1.42, -.4, .0135))
    p.branch("rake-split", "rake", "ash2", (7.1, 2.26, 5.9), (-.647, .26, -.405, .0075), (-.651, .4, -.406, .0095), (-.647, .56, -.405, .0075))
    p.branch("ferrule", "rake", "tine2", (7.2, 2.3, 6.1), (-.636, 1.385, -.4, .017), (-.635, 1.47, -.4, .019))
    p.soft("fan", "rake", [(1.285, 0, 0, .017, .009), (1.36, .001, 0, .062, .008), (1.45, -.002, 0, .13, .008), (1.532, 0, 0, .193, .008), (1.556, .001, 0, .168, .008), (1.578, .002, 0, .115, .008), (1.592, .0, 0, .06, .008), (1.6, 0, 0, .012, .006)], "burnt-sienna-pale", SPRING, .9, (7.3, 2.4, 6.2), cap=(0, 0), flow=0)
    s.glaze(E_, "fan-shade", "rake", [(-.622, 1.5), (-.56, 1.56), (-.482, 1.632), (-.462, 1.69), (-.505, 1.735), (-.545, 1.742), (-.55, 1.66), (-.588, 1.58)], "burnt-sienna", .64, 7.4)
    for k, (foot, head) in enumerate((((-.65, 1.5), (-.79, 1.69)), ((-.643, 1.51), (-.735, 1.735)), ((-.637, 1.52), (-.672, 1.758)), ((-.632, 1.52), (-.608, 1.757)), ((-.627, 1.51), (-.543, 1.738)), ((-.62, 1.5), (-.483, 1.69)))):
        s.pencil(E_, f"tine-{k}", "rake", [foot, ((foot[0] + head[0]) / 2 + .004, (foot[1] + head[1]) / 2 + .003), head], 7.5)
        p.add(stroke(f"tine-{k}", "rake", SPRING, "burnt-sienna", p.local("rake", (*foot, -.409)), p.local("rake", (*head, -.409)), .005, .006, role="texture", tone=.62), stroke(f"tine-back-{k}", "rake", SPRING, "burnt-sienna", p.local("rake", (*foot, -.391)), p.local("rake", (*head, -.391)), .005, .006, role="texture", tone=.62))
    s.pencil(E_, "handle-grain", "rake", [(-.661, .62), (-.655, .78), (-.658, .88)], 7.5)
    s.pencil(E_, "rail-scratch", "chassis", [(-.5, .987), (-.38, .981), (-.24, .986)], 5.6)
    s.glaze(E_, "rust-run-dent", "chassis", [(-.29, .972), (-.262, .974), (-.262, .93), (-.271, .885), (-.281, .925)], "burnt-sienna", .66, 5.35)
    s.glaze(E_, "caught-leaf", "chassis", [(.29, .725), (.322, .752), (.352, .745), (.336, .712), (.308, .702)], "yellow-ochre", .72, 4.7)
    p.add(s.cloud("caught-leaf", "chassis", LEAF, "yellow-ochre", (.32, .727, -.337), (.034, .021, .007), role="texture", tone=.72, tilt=28))
    pool(p, {i for side in "rl" for i in (f"foot-{side}", f"skid-{side}", f"bracket-{side}", f"rail-shade-{side}", f"post-shade-{side}", f"rust-top-{side}", f"rust-leg-{side}", f"grip-{side}")} | {f"leaf-{k}" for k in range(13)} | {f"{part}-{way}-{k}" for part in ("rear", "gate") for way in ("upright", "level") for k in range(5)}
         | {"deck-rear", "deck-front", "drag-a", "drag-b", "gate-shade", "gate-bolt", "patch", "tie-a", "tie-b", "rack-cup", "rack-lug", "rack-clip", "rake-split", "ferrule", "rim-chip"})
    hide(p, E_, "side-l", "foot-l", "skid-l", "bracket-l", "rail-shade-l", "post-shade-l", "rust-top-l", "rust-leg-l", "patch", "tie-a", "tie-b", "rack-lug", "cross-top-front", "cross-bottom-front", "cross-top-rear", "cross-bottom-rear")
    hide(p, P_, "rail-shade-r", "rail-shade-l", "rust-leg-r", "rust-leg-l", "bracket-r", "bracket-l", "rake-split", "post-shade-r", "post-shade-l")
    hide(p, F_, "rail-shade-r", "rail-shade-l", "bracket-r", "bracket-l", "post-shade-r", "rust-top-r")
    s.ground(E_, "ground", ROOT, [(-.78, 0), (-.3, .008), (.2, 0), (.62, .005), (.7, -.012), (.3, -.03), (-.35, -.026), (-.82, -.016)])
    s.ground(F_, "ground", ROOT, [(-.52, 0), (0, .007), (.54, .002), (.6, -.016), (.1, -.03), (-.55, -.02)])
    s.ground(P_, "ground", ROOT, [(-.45, -.5), (0, -.515), (.35, -.49), (.56, -.36), (.6, .1), (.68, -.2), (.62, -.48), (.35, -.58), (-.1, -.57)])


def s100(p):
    s = p.s
    for side, z in (("r", -.332), ("l", .332)):
        p.branch(f"side-{side}", "chassis", "zinc", (5.0, 2.0, 5.0), (-.632, .03, z, .018), (-.634, .95, z, .018), (-.6, .982, z, .018), (-.08, .979, z, .018), (.45, .982, z, .018), (.482, .95, z, .018), (.484, .62, z, .018), (.482, .31, z, .018), (.45, .278, z, .018), (-.6, .276, z, .018))
        p.branch(f"foot-{side}", "chassis", "grip", (5.2, 2.2, 1.2), (-.632, .016, z, .023), (-.632, .05, z, .021))
        p.branch(f"skid-{side}", "chassis", "zinc2", (5.1, 5.6, 1.1), (.42, .256, z, .017), (.512, .241, z, .018))
        p.branch(f"rail-shade-{side}", "chassis", "zinc2", (5.15, 1.95, 1.05), (-.2, .266, z, .014), (.44, .267, z, .015))
        p.dab(f"rust-top-{side}", "chassis", "rust", (5.3, 5.7, 5.3), (.472, .93, z), (.026, .055, .024))
    p.branch("cross-top-front", "chassis", "zinc", (4.9, 5.5, 5.1), (.482, .982, -.33, .018), (.485, .979, 0, .018), (.482, .982, .33, .018))
    p.branch("cross-bottom-front", "chassis", "zinc", (4.9, 5.4, 1.4), (.482, .278, -.33, .018), (.484, .275, 0, .018), (.482, .278, .33, .018))
    p.branch("cross-top-rear", "chassis", "zinc", (4.9, 1.5, 5.1), (-.632, .982, -.33, .018), (-.635, .98, 0, .018), (-.632, .982, .33, .018))
    p.branch("push-bar", "chassis", "zinc", (5.4, 1.2, 5.5), (-.64, .985, -.332, .017), (-.75, 1.011, -.333, .017), (-.778, 1.02, -.31, .017), (-.781, 1.019, 0, .017), (-.778, 1.018, .31, .017), (-.75, 1.011, .333, .017), (-.64, .985, .332, .017))
    p.branch("grip-r", "chassis", "grip", (5.5, 1.3, 5.6), (-.78, 1.02, -.285, .025), (-.781, 1.019, -.07, .025))
    p.branch("grip-l", "chassis", "grip", (5.5, 1.3, 5.6), (-.781, 1.019, .09, .025), (-.779, 1.018, .285, .025))
    p.branch("axle", "axle", "zinc", (6.8, 1.6, .9), (0, .2, -.476, .017), (0, .199, 0, .017), (0, .2, .476, .017))
    p.cloud("deck-rear", "chassis", "deck", (2.5, 1.45, 2.5), (-.346, .28, 0, .27, .316, 30), (-.346, .302, 0, .271, .317, 30))
    p.cloud("deck-front", "chassis", "deck", (2.5, 1.45, 2.5), (.196, .28, 0, .271, .316, 30), (.196, .302, 0, .271, .317, 30))
    p.cloud("drag-a", "chassis", "worn", (2.55, 1.46, 2.6), (.08, .3, .1, .27, .03, 2.4), (.1, .306, .108, .29, .036, 2.4), (.12, .309, .112, .25, .022, 2.4))
    p.cloud("drag-b", "chassis", "worn", (2.55, 1.46, 2.6), (.2, .3, -.09, .16, .042, 2.4), (.21, .306, -.098, .185, .05, 2.4), (.22, .309, -.1, .15, .034, 2.4))
    hide(p, E_, "drag-a", "drag-b"); hide(p, F_, "drag-a", "drag-b")
    mound(p, "heap", 3.0, [(-.075, .304, 0, .505, .275, 3), (-.09, .37, .004, .505, .282, 2.8), (-.11, .45, .0, .41, .22, 2.4), (-.12, .495, .01, .25, .13, 2.1)])
    mound(p, "mound-rear", 3.2, [(-.2, .31, .01, .25, .21, 2.2), (-.2, .4, .01, .29, .235, 2.2), (-.21, .52, .015, .25, .205, 2.1), (-.19, .63, 0, .14, .12, 2), (-.18, .676, 0, .03, .03, 2)])
    mound(p, "mound-front", 3.15, [(.2, .31, -.01, .2, .21, 2.2), (.2, .38, -.01, .225, .23, 2.2), (.195, .49, -.02, .175, .18, 2), (.195, .575, -.02, .085, .09, 2), (.195, .598, -.02, .02, .02, 2)])
    s.glaze(E_, "arc-rear", "leaves", [(-.09, .625), (.0, .55), (.035, .45), (.0, .385), (-.16, .39), (-.06, .45), (-.06, .54)], "burnt-sienna", .64, 3.3)
    s.glaze(E_, "arc-front", "leaves", [(.28, .54), (.375, .44), (.415, .345), (.36, .315), (.0, .32), (.2, .36), (.295, .43)], "burnt-sienna", .64, 3.32)
    s.glaze(E_, "foot-core", "leaves", [(.2, .334), (.34, .37), (.4, .35), (.36, .318), (.24, .316)], "sepia", .5, 3.4)
    s.glaze(F_, "arc-rear", "leaves", [(.09, .62), (.2, .53), (.262, .4), (.24, .32), (-.08, .32), (.1, .37), (.16, .46)], "burnt-sienna", .64, 3.3)
    s.glaze(P_, "arc-rear", "leaves", [(-.01, .11), (.045, -.03), (-.03, -.17), (-.2, -.225), (-.32, -.19), (-.12, -.15), (-.04, -.05)], "burnt-sienna", .64, 3.3)
    s.glaze(P_, "arc-front", "leaves", [(.37, .07), (.41, -.08), (.33, -.215), (.14, -.24), (.28, -.15), (.33, -.05)], "burnt-sienna", .64, 3.32)
    sickle(p, "arc-rear-low", "leaf2", (-.205, .012), (.264, .214), [(24, .56, .024), (-10, .495, .055), (-52, .47, .058), (-100, .49, .022)])
    sickle(p, "arc-rear-side", "leaf2", (-.205, .012), (.266, .216), [(66, .5, .02), (104, .46, .05), (150, .49, .02)])
    sickle(p, "arc-front-low", "leaf2", (.2, -.015), (.2, .2), [(52, .47, .02), (14, .425, .052), (-34, .415, .054), (-88, .44, .02)])
    touch(p, "foot-right", "leaf2", (-.1, .37, -.225), (.31, .055, .075), 2)
    touch(p, "foot-core", "humus", (.365, .35, -.13), (.08, .05, .11), -14)
    for k, (ink, x, y, z, a, b, t) in enumerate((("gold", -.34, .59, -.12, .056, .03, 38), ("gold", -.08, .64, .0, .055, .03, -28), ("wine", -.25, .5, -.2, .05, .029, 12), ("gold", .2, .555, -.1, .056, .03, -20), ("gold", -.27, .62, .1, .055, .03, 0), ("wine", .24, .52, .12, .052, .03, 0))):
        p.dab(f"leaf-{k}", "leaves", ink, 3.6 + k * .001, (x, y, z), (a, b, a * .8))
        if z > .05: hide(p, E_, f"leaf-{k}")
        if x < 0: hide(p, F_, f"leaf-{k}")
    strokes(s, "mesh-uprights", "chassis", [(x, .3, x + b, .965, .0085, b) for x, b in ((-.46, .005), (-.29, -.004), (.05, .004), (.2, -.005), (.34, .004))], "wire", 4.5)
    strokes(s, "mesh-levels", "chassis", [(-.61, y, .465, y + b, .0085, b) for y, b in ((.45, .004), (.62, -.005))], "wire", 4.51)
    strokes(s, "mesh-dent", "chassis", [(-.61, .79, -.29, .792, .0085, .004), (-.29, .792, -.13, .752, .0085, -.004), (-.13, .752, .05, .79, .0085, -.004), (.05, .79, .465, .793, .0085, -.003), (-.13, .3, -.133, .905, .0085, -.004)], "wire", 4.52)
    strokes(s, "dent-shade", "chassis", [(-.13, .3, -.133, .905, .0085, -.004)], "wire", 4.53)
    s.pencil(E_, "dent-top", "chassis", [(-.29, .955), (-.2, .93), (-.135, .905), (-.05, .932), (.045, .957)], 4.6)
    for name, z in (("l", .332), ("r", -.332)):
        wire(p, f"side-{name}-uprights-a", "chassis", (-.46, .285, z), (-.458, .975, z), .0075, 2, (.17, 0, 0))
        wire(p, f"side-{name}-uprights-b", "chassis", (.05, .285, z), (.052, .975, z), .0075, 3, (.145, 0, 0))
        for part, x0, x1 in (("a", -.62, -.29), ("b", .05, .475)) if name == "r" else (("a", -.62, .475),):
            wire(p, f"side-{name}-levels-{part}", "chassis", (x0, .45, z), (x1, .452, z), .0075, 3, (0, .17, 0))
    wire(p, "dent-levels-a", "chassis", (-.29, .45, -.332), (-.13, .43, -.292), .0075, 3, (0, .165, 0))
    wire(p, "dent-levels-b", "chassis", (-.13, .43, -.292), (.05, .45, -.332), .0075, 3, (0, .165, 0))
    wire(p, "dent-upright", "chassis", (-.13, .285, -.292), (-.132, .905, -.292), .0075)
    for part, bone, x, zed in (("rear", "chassis", -.632, 1.7), ("gate", "gate", .492, 5.0)):
        for k, z in enumerate((-.15, 0, .15)):
            p.branch(f"{part}-upright-{k}", bone, "wire", (4.8, zed, 1.35), (x, .33, z, .0085), (x + .003, .63, z + (.004, -.003, .004)[k], .0085), (x, .94, z, .0085))
        for k, y in enumerate((.45, .62, .79)):
            p.branch(f"{part}-level-{k}", bone, "wire", (4.8, zed + .01, 1.35), (x, y, -.29, .0085), (x + .003, y + (.003, -.004, .003)[k], 0, .0085), (x, y, .29, .0085))
        hide(p, E_, *(f"{part}-{way}-{k}" for way in ("upright", "level") for k in range(3)))
    p.branch("gate-frame", "gate", "zinc", (4.85, 5.2, 1.5), (.492, .322, .02, .0155), (.492, .32, .265, .0155), (.492, .345, .292, .0155), (.494, .63, .294, .0155), (.492, .915, .292, .0155), (.492, .938, .265, .0155), (.492, .938, -.265, .0155), (.492, .915, -.292, .0155), (.494, .63, -.294, .0155), (.492, .345, -.292, .0155), (.492, .32, -.265, .0155), (.492, .322, .0, .0155))
    p.dab("patch", "gate", "patch", (4.88, 5.05, 1.53), (.502, .47, .17), (.01, .066, .068))
    p.branch("tie", "gate", "tie", (4.89, 5.35, 1.54), (.512, .425, .125, .012), (.514, .47, .17, .013), (.512, .515, .216, .012))
    s.glaze(E_, "wheel-paper", "axle", ring(0, .2, [.194, .192, .194, .193, .194, .192, .194]), "paper", .98, 5.9)
    s.glaze(E_, "wheel-paper-2", "axle", ring(0, .2, [.193, .191, .193, .192, .193, .191, .193]), "paper", .98, 5.91)
    s.wash(E_, "tyre-r", "wheel-r", ring(0, .2, [.2, .197, .199, .196, .2, .198, .2, .197, .2, .198, .2, .197]), "neutral-tint-pale", .82, 6.0, holes=[ring(0, .2, [.112, .107, .113, .109, .111, .108, .112, .11])])
    s.glaze(E_, "tyre-shade", "axle", [(.165, .27), (.183, .18), (.14, .075), (.04, .022), (-.08, .035), (.0, .085), (.09, .115), (.125, .195)], "neutral-tint", .62, 6.1)
    s.wash(E_, "rim-r", "wheel-r", ring(0, .2, [.104, .1, .105, .102, .103, .1, .105, .102]), "alizarin-pale", .9, 6.3)
    s.glaze(E_, "rim-shade", "axle", [(.082, .23), (.085, .16), (.03, .108), (-.04, .118), (.03, .145), (.052, .195)], "alizarin", .66, 6.4)
    s.glaze(E_, "rim-rust", "wheel-r", [(-.082, .235), (-.05, .252), (-.036, .222), (-.062, .2)], "burnt-sienna", .66, 6.45)
    for side, a, b in (("r", -.484, -.376), ("l", .376, .484)):
        m = (a + b) / 2
        s.wash(F_, f"tyre-{side}", f"wheel-{side}", [(a + .012, .005, K), (b - .012, .002, K), (b, .06), (b + .001, .2), (b, .345), (b - .016, .394), (m, .4), (a + .016, .394), (a, .34), (a - .001, .2), (a, .06)], "neutral-tint-pale", .82, 2.6)
        s.glaze(F_, f"tyre-shade-{side}", "axle", [(m, .024), (b - .016, .02), (b - .015, .2), (b - .02, .31), (m + .016, .2)], "neutral-tint", .62, 2.7)
        s.wash(P_, f"tyre-{side}", f"wheel-{side}", [(-.199, a + .016), (-.14, a), (.142, a + .001), (.2, a + .017), (.199, b - .016), (.14, b), (-.142, b - .001), (-.2, b - .017)], "neutral-tint-pale", .82, 1.6)
        s.glaze(P_, f"tyre-shade-{side}", "axle", [(-.05, a + .017), (.17, a + .018), (.182, m + .008), (.08, m - .006)], "neutral-tint", .62, 1.7)
        wheel(p, side, .044, [[-.044, .108], [-.052, .16], [-.034, .194], [0, .2], [.034, .194], [.052, .16], [.044, .108], [-.044, .108]], [[-.06, .124], [-.06, .164], [.06, .164], [.06, .124], [-.06, .124]],
              [[-.05, 0], [-.05, .036], [-.018, .046], [-.018, .092], [-.038, .111], [.038, .111], [.018, .092], [.018, .046], [.05, .036], [.05, 0]])
    p.branch("rack-cup", "chassis", "zinc2", (6.9, 2.15, 1.55), (-.636, .175, -.395, .026), (-.636, .228, -.395, .026))
    p.branch("rack-clip", "chassis", "zinc2", (7.2, 2.35, 5.2), (-.636, .9, -.34, .016), (-.65, .902, -.41, .018))
    p.branch("rake-handle", "rake", "ash", (7.0, 2.25, 6.0), (-.655, .2, -.4, .018), (-.66, .6, -.401, .018), (-.65, 1.0, -.399, .018), (-.637, 1.42, -.4, .017))
    p.branch("ferrule", "rake", "tine2", (7.2, 2.3, 6.1), (-.636, 1.38, -.4, .023), (-.635, 1.47, -.4, .026))
    p.soft("fan", "rake", [(1.285, 0, 0, .025, .015), (1.4, .002, 0, .095, .015), (1.532, 0, 0, .192, .015), (1.558, .001, 0, .16, .015), (1.585, 0, 0, .085, .015), (1.6, 0, 0, .015, .012)], "burnt-sienna-pale", SPRING, .9, (7.3, 2.4, 6.2), cap=(0, 0), flow=0)
    s.glaze(E_, "fan-shade", "rake", [(-.615, 1.5), (-.53, 1.58), (-.468, 1.68), (-.53, 1.735), (-.555, 1.66), (-.59, 1.58)], "burnt-sienna", .64, 7.4)
    for k, (foot, head) in enumerate((((-.65, 1.52), (-.77, 1.69)), ((-.64, 1.53), (-.69, 1.745)), ((-.63, 1.53), (-.6, 1.75)), ((-.622, 1.52), (-.505, 1.69)))):
        if k < 3: s.pencil(E_, f"tine-{k}", "rake", [foot, ((foot[0] + head[0]) / 2 + .005, (foot[1] + head[1]) / 2 + .004), head], 7.5)
        p.add(stroke(f"tine-{k}", "rake", SPRING, "burnt-sienna", p.local("rake", (*foot, -.414)), p.local("rake", (*head, -.414)), .009, .012, role="texture", tone=.62), stroke(f"tine-back-{k}", "rake", SPRING, "burnt-sienna", p.local("rake", (*foot, -.386)), p.local("rake", (*head, -.386)), .009, .012, role="texture", tone=.62))
    pool(p, {i for side in "rl" for i in (f"foot-{side}", f"skid-{side}", f"rail-shade-{side}", f"rust-top-{side}", f"grip-{side}")} | {f"leaf-{k}" for k in range(6)} | {f"{part}-{way}-{k}" for part in ("rear", "gate") for way in ("upright", "level") for k in range(3)} | {"deck-rear", "deck-front", "drag-a", "drag-b", "patch", "tie", "rack-cup", "rack-clip", "ferrule"})
    hide(p, E_, "side-l", "foot-l", "skid-l", "rail-shade-l", "rust-top-l", "patch", "tie", "cross-top-front", "cross-bottom-front", "cross-top-rear")
    hide(p, P_, "rail-shade-r", "rail-shade-l")
    hide(p, F_, "rail-shade-r", "rail-shade-l", "rust-top-r")
    s.ground(E_, "ground", ROOT, [(-.78, 0), (-.2, .01), (.6, .002), (.72, -.02), (.2, -.05), (-.4, -.044), (-.84, -.024)])
    s.ground(F_, "ground", ROOT, [(-.52, 0), (.05, .01), (.56, 0), (.62, -.025), (.05, -.05), (-.56, -.03)])
    s.ground(P_, "ground", ROOT, [(-.4, -.51), (.2, -.51), (.55, -.36), (.62, .05), (.73, -.25), (.6, -.54), (.1, -.61)])


def s200(p):
    s = p.s
    for side, z in (("r", -.32), ("l", .32)):
        p.branch(f"side-{side}", "chassis", "zinc", (5.0, 2.0, 5.0), (-.622, .032, z, .028), (-.624, .93, z, .028), (-.58, .972, z, .028), (-.06, .968, z, .028), (.43, .972, z, .028), (.474, .93, z, .028), (.476, .6, z, .028), (.474, .33, z, .028), (.43, .288, z, .028), (-.58, .286, z, .028))
        p.branch(f"skid-{side}", "chassis", "zinc2", (5.1, 5.6, 1.1), (.1, .272, z, .026), (.4, .262, z, .028), (.5, .25, z, .027))
    p.branch("cross-top-front", "chassis", "zinc", (4.9, 5.5, 5.1), (.474, .972, -.31, .028), (.478, .968, 0, .028), (.474, .972, .31, .028))
    p.branch("cross-top-rear", "chassis", "zinc", (4.9, 1.5, 5.1), (-.622, .972, -.31, .028), (-.625, .969, 0, .028), (-.622, .972, .31, .028))
    p.branch("push-bar", "chassis", "grip", (5.4, 1.2, 5.5), (-.64, .98, -.32, .026), (-.74, 1.005, -.32, .026), (-.772, 1.014, -.28, .026), (-.776, 1.013, 0, .026), (-.772, 1.012, .28, .026), (-.74, 1.004, .32, .026), (-.64, .98, .32, .026))
    p.branch("axle", "axle", "zinc", (4.4, 1.6, .9), (0, .2, -.465, .028), (0, .199, 0, .028), (0, .2, .465, .028))
    p.cloud("deck-rear", "chassis", "deck", (2.5, 1.45, 2.5), (-.346, .262, 0, .27, .3, 30), (-.346, .302, 0, .271, .3, 30))
    p.cloud("deck-front", "chassis", "deck", (2.5, 1.45, 2.5), (.196, .262, 0, .271, .3, 30), (.196, .302, 0, .271, .3, 30))
    mound(p, "heap", 3.0, [(-.08, .304, 0, .505, .27, 2.8), (-.09, .38, .005, .5, .275, 2.6), (-.11, .5, .01, .37, .225, 2.2), (-.14, .61, .0, .23, .155, 2), (-.16, .676, 0, .05, .04, 2)])
    s.glaze(E_, "arc", "leaves", [(.03, .59), (.2, .5), (.345, .41), (.345, .335), (.05, .33), (-.2, .345), (.05, .4), (.09, .49)], "burnt-sienna", .64, 3.3)
    s.glaze(F_, "arc", "leaves", [(.08, .62), (.2, .5), (.24, .37), (.15, .33), (-.1, .335), (.08, .39), (.12, .5)], "burnt-sienna", .64, 3.3)
    s.glaze(P_, "arc", "leaves", [(.23, .12), (.36, -.04), (.28, -.19), (.05, -.23), (-.22, -.2), (.04, -.13), (.19, -.02)], "burnt-sienna", .64, 3.3)
    p.dab("gold-crown", "leaves", "gold", 3.5, (-.28, .575, -.06), (.095, .06, .09))
    sickle(p, "arc-low", "leaf2", (-.1, .0), (.345, .206), [(36, .53, .028), (4, .48, .062), (-36, .475, .068), (-78, .495, .056), (-116, .53, .024)])
    sickle(p, "arc-side", "leaf2", (-.1, .0), (.365, .216), [(66, .54, .028), (98, .505, .064), (136, .54, .026)])
    strokes(s, "mesh-dent", "chassis", [(-.12, .32, -.12, .94, .018, -.016)], "wire", 4.5)
    strokes(s, "mesh-levels", "chassis", [(-.59, .74, .445, .74, .017, -.018)], "wire", 4.51)
    for name, z in (("l", .32), ("r", -.32)):
        wire(p, f"side-{name}-upright", "chassis", (-.12, .29, z), (-.122, .965, z), .018)
        wire(p, f"side-{name}-level", "chassis", (-.61, .74, z), (.465, .735, z), .018)
    for part, bone, x, zed in (("rear", "chassis", -.622, 1.7), ("gate", "gate", .486, 5.0)):
        p.branch(f"{part}-upright", bone, "wire", (4.8, zed, 1.35), (x, .35, 0, .016), (x + .004, .64, .006, .017), (x, .91, 0, .016))
        p.branch(f"{part}-level", bone, "wire", (4.8, zed + .01, 1.35), (x, .64, -.26, .016), (x + .004, .632, 0, .017), (x, .64, .26, .016))
    p.branch("gate-frame", "gate", "zinc", (4.85, 5.2, 1.5), (.482, .332, .02, .026), (.482, .33, .22, .026), (.482, .365, .262, .026), (.484, .63, .264, .026), (.482, .885, .262, .026), (.482, .92, .22, .026), (.482, .92, -.22, .026), (.482, .885, -.262, .026), (.484, .63, -.264, .026), (.482, .365, -.262, .026), (.482, .33, -.22, .026), (.482, .332, .0, .026))
    p.dab("patch", "gate", "tie", (4.88, 5.35, 1.53), (.505, .47, .165), (.02, .055, .052))
    s.glaze(E_, "wheel-paper", "axle", ring(0, .2, [.192, .19, .192, .191, .192, .19]), "paper", .98, 5.9)
    s.glaze(E_, "wheel-paper-2", "axle", ring(0, .2, [.19, .188, .19, .189, .19, .188]), "paper", .98, 5.91)
    s.wash(E_, "tyre-r", "wheel-r", ring(0, .2, [.2, .197, .2, .198, .2, .197, .2, .198]), "neutral-tint-pale", .82, 6.0, holes=[ring(0, .2, [.108, .103, .109, .105, .107, .104])])
    s.glaze(E_, "tyre-shade", "axle", [(.155, .26), (.165, .14), (.06, .037), (-.07, .045), (.04, .09), (.115, .16)], "neutral-tint", .62, 6.1)
    s.wash(E_, "rim-r", "wheel-r", ring(0, .2, [.1, .096, .101, .097, .1, .098]), "alizarin", .66, 6.3, role="texture")
    for side, a, b in (("r", -.488, -.372), ("l", .372, .488)):
        m = (a + b) / 2
        s.wash(F_, f"tyre-{side}", f"wheel-{side}", [(a + .014, .006, K), (b - .014, .004, K), (b, .1), (b, .32), (m, .4), (a, .32), (a, .1)], "neutral-tint-pale", .82, 2.6)
        s.glaze(F_, f"tyre-shade-{side}", "axle", [(m - .012, .034), (b - .032, .032), (b - .03, .24), (m + .004, .16)], "neutral-tint", .62, 2.7)
        s.wash(P_, f"tyre-{side}", f"wheel-{side}", [(-.2, m), (-.16, a + .004), (.16, a + .003), (.2, m), (.16, b - .004), (-.16, b - .003)], "neutral-tint-pale", .82, 1.6)
        wheel(p, side, .064, [[-.05, .1], [-.058, .16], [-.03, .199], [.03, .199], [.058, .16], [.05, .1], [-.05, .1]], [[-.072, .12], [-.072, .168], [.072, .168], [.072, .12], [-.072, .12]], [[-.056, 0], [-.056, .108], [.056, .108], [.056, 0]])
    p.branch("rake-handle", "rake", "ash", (7.0, 2.25, 6.0), (-.655, .2, -.405, .027), (-.662, .7, -.405, .027), (-.64, 1.44, -.405, .025))
    p.soft("fan", "rake", [(1.27, 0, -.005, .035, .027), (1.4, .002, -.005, .105, .027), (1.53, 0, -.005, .192, .027), (1.575, .001, -.005, .125, .027), (1.6, 0, -.005, .025, .02)], "burnt-sienna-pale", SPRING, .9, (7.3, 2.4, 6.2), cap=(0, 0), flow=0)
    s.glaze(E_, "fan-shade", "rake", [(-.6, 1.52), (-.5, 1.63), (-.5, 1.705), (-.57, 1.715), (-.59, 1.62)], "burnt-sienna", .64, 7.4)
    touch(p, "fan-shade-r", "tine2", (-.55, 1.64, -.43), (.11, .032, .012), 56, "rake")
    touch(p, "fan-shade-l", "tine2", (-.55, 1.64, -.38), (.11, .032, .012), 56, "rake")
    pool(p, {"side-l", "side-r", "skid-r", "skid-l", "cross-top-front", "cross-top-rear", "push-bar", "axle", "deck-rear", "deck-front", "gold-crown", "rear-upright", "rear-level", "gate-upright", "gate-level", "gate-frame", "patch", "rake-handle"})
    hide(p, E_, "side-l", "skid-l", "rear-upright", "rear-level", "gate-upright", "gate-level", "patch", "cross-top-front", "cross-top-rear", "axle")
    hide(p, F_, "skid-r", "skid-l", "gold-crown", "cross-top-rear")
    hide(p, P_, "skid-r", "skid-l", "rear-upright", "rear-level", "patch")
    s.ground(E_, "ground", ROOT, [(-.78, 0), (.0, .014), (.62, 0), (.76, -.06), (.1, -.1), (-.86, -.06)])
    s.ground(F_, "ground", ROOT, [(-.52, 0), (.05, .012), (.58, 0), (.66, -.06), (0, -.1), (-.58, -.06)])
    s.ground(P_, "ground", ROOT, [(-.3, -.53), (.3, -.52), (.58, -.25), (.76, -.38), (.55, -.62), (.1, -.65)])


def s500(p):
    s = p.s
    p.branch("side-r", "chassis", "zinc", (5.0, 2.0, 5.0), (-.605, .05, -.3, .05), (-.606, .9, -.3, .05), (-.55, .955, -.3, .05), (.41, .953, -.3, .05), (.46, .9, -.3, .05), (.462, .6, -.3, .05), (.46, .27, -.3, .05))
    p.branch("side-l", "chassis", "zinc", (5.0, 2.0, 5.0), (-.605, .05, .3, .05), (-.604, .9, .3, .05), (-.55, .955, .3, .05), (.41, .957, .3, .05), (.46, .9, .3, .05), (.458, .6, .3, .05), (.46, .27, .3, .05))
    p.branch("cross-top-front", "chassis", "zinc", (4.9, 5.5, 5.1), (.46, .955, -.28, .05), (.464, .95, 0, .05), (.46, .955, .28, .05))
    p.branch("push-bar", "chassis", "grip", (5.4, 1.2, 5.5), (-.62, .97, -.3, .042), (-.73, .998, -.3, .042), (-.77, 1.006, -.24, .042), (-.772, 1.005, .24, .042), (-.73, .998, .3, .042), (-.62, .97, .3, .042))
    p.cloud("deck-rear", "chassis", "deck", (4.9, 1.45, 2.5), (-.34, .225, 0, .262, .3, 30), (-.34, .302, 0, .263, .3, 30))
    p.cloud("deck-front", "chassis", "deck", (4.9, 1.45, 2.5), (.188, .225, 0, .265, .3, 30), (.188, .302, 0, .266, .3, 30))
    mound(p, "heap", 3.0, [(-.08, .304, 0, .5, .27, 2.6), (-.09, .4, .01, .49, .275, 2.4), (-.11, .55, 0, .33, .2, 2.1), (-.13, .676, 0, .06, .05, 2)])
    s.glaze(E_, "drop", "leaves", [(.08, .57), (.32, .43), (.3, .36), (-.05, .37), (.08, .45)], "burnt-sienna", .66, 3.3)
    s.glaze(F_, "drop", "leaves", [(.07, .57), (.19, .44), (.15, .36), (-.06, .37), (.05, .45)], "burnt-sienna", .66, 3.3)
    s.glaze(P_, "drop", "leaves", [(.2, .1), (.33, -.06), (.16, -.19), (-.12, -.18), (.09, -.08)], "burnt-sienna", .66, 3.3)
    touch(p, "drop-front", "leaf2", (.17, .5, -.03), (.2, .1, .17), -32)
    touch(p, "drop-left", "leaf2", (-.12, .46, .17), (.28, .11, .12), 0)
    touch(p, "drop-right", "leaf2", (-.1, .43, -.17), (.32, .09, .13), 0)
    p.branch("gate-frame", "gate", "zinc", (4.85, 5.2, 1.5), (.47, .36, .02, .04), (.47, .36, .17, .04), (.47, .4, .215, .04), (.472, .91, .215, .04), (.474, .952, .17, .04), (.474, .952, -.17, .04), (.472, .91, -.215, .04), (.47, .4, -.215, .04), (.47, .36, -.17, .04), (.47, .36, 0, .04))
    s.glaze(E_, "wheel-paper", "axle", ring(0, .2, [.19, .188, .19, .189, .19]), "paper", .98, 5.9)
    s.wash(E_, "tyre-r", "wheel-r", ring(0, .2, [.2, .198, .2, .197, .2, .199]), "neutral-tint-pale", .82, 6.0, role="texture")
    s.glaze(E_, "rim-r", "wheel-r", ring(0, .2, [.105, .098, .103, .1, .104]), "alizarin", .66, 6.3)
    for side, a, b in (("r", -.49, -.36), ("l", .36, .49)):
        m = (a + b) / 2
        s.wash(F_, f"tyre-{side}", f"wheel-{side}", [(a + .01, .008, K), (b - .01, .006, K), (b, .2), (m, .398), (a, .2)], "neutral-tint-pale", .82, 2.6, role="texture")
        s.wash(P_, f"tyre-{side}", f"wheel-{side}", [(-.2, m), (-.1, a), (.12, a), (.2, m), (.1, b), (-.12, b)], "neutral-tint-pale", .82, 1.6, role="texture")
        red = (RED, "alizarin") if side == "r" else (TUBE, "neutral-tint")
        p.add(lathe(f"tyre-{side}", f"wheel-{side}", RUBBER, "neutral-tint-pale", [[-.054, 0], [-.06, .15], [-.03, .199], [.03, .199], [.06, .15], [.054, 0]], [0, 0, 1], [0, 0, 0], tone=.82), lathe(f"rim-{side}", f"wheel-{side}", red[0], red[1], [[-.078, 0], [-.078, .105], [.078, .105], [.078, 0]], [0, 0, 1], [0, 0, 0], role="texture", tone=.66))
    p.branch("rake-handle", "rake", "ash", (7.0, 2.25, 6.0), (-.635, .23, -.4, .045), (-.645, .8, -.4, .045), (-.635, 1.46, -.4, .042))
    p.soft("fan", "rake", [(1.24, 0, 0, .05, .045), (1.4, .003, 0, .12, .045), (1.53, 0, 0, .19, .045), (1.6, 0, 0, .05, .035)], "burnt-sienna", SPRING, .7, (7.3, 2.4, 6.2), cap=(0, 0), flow=0)
    pool(p, {"side-r", "side-l", "cross-top-front", "push-bar", "deck-rear", "deck-front", "gate-frame", "rake-handle", "fan"})
    hide(p, E_, "side-l", "cross-top-front")
    hide(p, F_, "deck-rear", "deck-front", "cross-top-front")
    s.ground(E_, "ground", ROOT, [(-.78, 0), (.1, .02), (.68, 0), (.86, -.14), (0, -.2), (-.88, -.12)])
    s.ground(F_, "ground", ROOT, [(-.52, 0), (.1, .02), (.6, 0), (.68, -.14), (0, -.2), (-.6, -.12)])
    s.ground(P_, "ground", ROOT, [(0, -.56), (.45, -.45), (.66, -.12), (.88, -.45), (.4, -.74)])


SHEETS = [
    (50, s50,
     [("The wet heap of leaves is the picture: three sienna mounds with a darker arc on the lower right, a pooled sepia foot and single ochre and wine-red leaves, seen through pale ultramarine tubes and thin neutral wires; one faded red rim, a rusty rake above the corner.",
       "Der nasse Laubhaufen ist das Bild: drei Hügel in Siena mit dunklerem Bogen unten rechts, gestautem Sepia am Fuß und einzelnen Blättern in Ocker und Weinrot,"
       " gesehen durch helle Ultramarin-Rohre und dünne neutrale Drähte; eine verblasste rote Felge, ein rostiger Laubbesen über der Ecke."),
      ("Tubes 30 mm and the gate 23 mm as in reality, wires painted 10 mm wide (0.2 mm on paper) every 90 to 100 mm instead of 50; the rake leans 20 mm back so that handle and post read apart.",
       "Rohre 30 mm und Klappe 23 mm wie in Wirklichkeit, Drähte 10 mm breit gemalt (0,2 mm auf dem Papier), alle 90 bis 100 mm statt 50; der Besen lehnt 20 mm zurück, damit Stiel und Pfosten getrennt lesbar sind."),
      ("Each side frame is one brush line from the foot round the cage; the bent field is sagging wires under a pencil arc with the crease wire washed twice, the patch a pale dab with two rusty ties.",
       "Jeder Seitenrahmen ist ein Pinselzug vom Fuß um den Korb; das eingedrückte Feld sind durchhängende Drähte unter einem Bleistiftbogen mit zweimal laviertem Draht in der Falte, der Flicken ein heller Tupfer mit zwei rostigen Bindern."),
      ("Every second mesh wire, wheel bolts, hinge eyes, tread; the left wheel in the side view, where the right one covers it.", "Jeder zweite Gitterdraht, Radschrauben, Scharnieraugen, Profil; das linke Rad in der Seitenansicht, wo das rechte es verdeckt.")],
     [("An open cage of round tubes and free wires without any skin, so the heap of three soft mounds with sienna sickles, a sepia foot and loose leaves shows through every side; turned tyres with a darker wall, the right rim red, the left one zinc.",
       "Ein offener Korb aus Rundrohren und freien Drähten ohne jede Haut, so dass der Haufen aus drei weichen Hügeln mit Siena-Sicheln, Sepia am Fuß und losen Blättern durch jede Seite scheint;"
       " gedrehte Reifen mit dunklerer Flanke, die rechte Felge rot, die linke verzinkt."),
      ("Cage 1.15 x 0.70 m, tubes 30 mm, wires 8 to 10 mm, heap 0.37 m high, tyres 0.40 m, rake to 1.77 m.", "Korb 1,15 x 0,70 m, Rohre 30 mm, Drähte 8 bis 10 mm, Haufen 0,37 m hoch, Reifen 0,40 m, Besen bis 1,77 m."),
      ("Square tubes are round; the bent field is a V of wires 40 mm deep; dark slim strokes under the rails are the second touch.", "Vierkantrohre sind rund; das eingedrückte Feld ist ein V aus Drähten, 40 mm tief; dunkle schmale Striche unter den Holmen sind der zweite Tupfer."),
      ("Ground wash, pencil strokes, bolts, valves.", "Bodenlavierung, Bleistiftstriche, Schrauben, Ventile.")]),
    (100, s100,
     [("Two leaf mounds on a low heap with one sienna arc each and a few ochre leaves behind a cage of pale tubes; the bent field is a kink in the upper wire under one pencil arc, its crease wire washed twice.",
       "Zwei Laubhügel auf einem flachen Haufen mit je einem Siena-Bogen und wenigen Ockerblättern hinter einem Korb aus hellen Rohren; das eingedrückte Feld ist ein Knick im oberen Draht unter einem Bleistiftbogen, der Draht in der Falte zweimal laviert."),
      ("Tubes painted 36 mm, wires 17 mm wide at 150 to 170 mm spacing, single leaves enlarged to 110 mm.", "Rohre 36 mm, Drähte 17 mm breit in 150 bis 170 mm Abstand gemalt, einzelne Blätter auf 110 mm vergrößert."),
      ("Gate with three wires each way and the patch with one tie; three tines stand for the fan.", "Klappe mit je drei Drähten und dem Flicken mit einem Binder; drei Zinken stehen für den Fächer."),
      ("Gate bolt, rack lug, axle brackets, handle grain, rust on the legs, valve.", "Fallriegel, Halterlasche, Achslaschen, Stielmaserung, Rost an den Stützen, Ventil.")],
     [("Open tube cage with few bold wires around a heap of two mounds; three sienna sickles, a foot touch and a sepia core on the shadow side, six loose leaves; tyres with wall ring, one red rim.",
       "Offener Rohrkorb mit wenigen kräftigen Drähten um einen Haufen aus zwei Hügeln; drei Siena-Sicheln, ein Fußtupfer und ein Sepiakern auf der Schattenseite, sechs lose Blätter; Reifen mit Flankenring, eine rote Felge."),
      ("Tubes 36 mm, wires 15 to 17 mm, deck 22 mm, fan 30 mm thick.", "Rohre 36 mm, Drähte 15 bis 17 mm, Boden 22 mm, Fächer 30 mm dick."),
      ("Three upright and three level wires on gate and rear, the bent field one kinked upright.", "Je drei stehende und liegende Drähte an Klappe und Rückseite, das eingedrückte Feld ein geknickter Steher."),
      ("Ground wash, brackets, bolt, middle cross tubes.", "Bodenlavierung, Laschen, Riegel, mittlere Querrohre.")]),
    (200, s200,
     [("One wash per mass: the leaf heap with a loose sienna arc and one ochre touch at the crown, the tyre, the fan; the cage is one pale brush line round it.",
       "Eine Lavierung je Masse: der Laubhaufen mit einem lockeren Siena-Bogen und einem Ockertupfer an der Krone, der Reifen, der Fächer; der Korb ist ein heller Pinselzug darum."),
      ("Tubes painted 56 mm wide (0.28 mm on paper), handle of the rake 54 mm.", "Rohre 56 mm breit gemalt (0,28 mm auf dem Papier), Besenstiel 54 mm."),
      ("The mesh is one upright and one level stroke, kinked where the field is bent; the red rim is one alizarin dot.", "Das Gitter ist ein stehender und ein liegender Strich, geknickt am eingedrückten Feld; die rote Felge ist ein Alizarinpunkt."),
      ("Single leaves, tines, rust, rack, feet, deck wear.", "Einzelne Blätter, Zinken, Rost, Halter, Füße, Abrieb am Boden.")],
     [("One leaf heap with two sienna sickles in an open cage of thick tubes, a rust-brown patch on the gate, two tyres with one red rim, the rake with a shaded fan.",
       "Ein Laubhaufen mit zwei Siena-Sicheln in einem offenen Korb aus dicken Rohren, ein rostbrauner Flicken an der Klappe, zwei Reifen mit einer roten Felge, der Besen mit schattiertem Fächer."),
      ("Tubes 56 mm, wires 32 to 36 mm, fan 54 mm thick.", "Rohre 56 mm, Drähte 32 bis 36 mm, Fächer 54 mm dick."),
      ("The mesh is a cross of one upright and one level wire on each of the four sides.", "Das Gitter ist auf jeder der vier Seiten ein Kreuz aus einem stehenden und einem liegenden Draht."),
      ("Ground wash, bent field, rack, grips as parts of their own.", "Bodenlavierung, eingedrücktes Feld, Halter, Griffe als eigene Teile.")]),
    (500, s500,
     [("A warm blot with a dark drop in a pale blue bracket: heap, cage line on the grey deck, wheel with a red dot, and the rake as the sign above the corner.",
       "Ein warmer Fleck mit dunklem Tropfen in einer hellblauen Klammer: Haufen, Korblinie auf dem grauen Boden, Rad mit rotem Punkt und der Besen als Zeichen über der Ecke."),
      ("Cage line 100 mm (0.2 mm on paper), rake handle 90 mm.", "Korblinie 100 mm (0,2 mm auf dem Papier), Besenstiel 90 mm."),
      ("Only the heap carries the pencil; the fan is one sienna touch.", "Nur der Haufen trägt den Bleistift; der Fächer ist ein Siena-Tupfer."),
      ("Mesh, bottom and rear top rails, axle, all traces except the red rim.", "Gitter, untere und hintere obere Holme, Achse, alle Spuren außer der roten Felge.")],
     [("A soft heap with three dark drops in a bold open frame, two tyres with a red and a grey rim, the rake standing above.",
       "Ein weicher Haufen mit drei dunklen Tropfen in einem kräftigen offenen Rahmen, zwei Reifen mit roter und grauer Felge, darüber der Besen."),
      ("Frame 100 mm, gate 80 mm, rims 0.21 m wide across the face.", "Rahmen 100 mm, Klappe 80 mm, Felgen 0,21 m im Durchmesser."),
      ("The gate stays a frame of its own on its hinge, the push bar one dark bow.", "Die Klappe bleibt ein eigener Rahmen am Scharnier, der Schiebebügel ein dunkler Bogen."),
      ("Ground wash, wires, rear top rail, axle, rack, skids.", "Bodenlavierung, Drähte, hinterer oberer Holm, Achse, Halter, Kufen.")]),
]
wanted = [int(a) for a in sys.argv[1:]]
for scale, artist, flat, model in SHEETS:
    if wanted and scale not in wanted: continue
    page = Garden(PATH, scale, INK)
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*t) for k, t in zip(keys, flat)}, {k: text(*t) for k, t in zip(keys, model)}, NOTES)
