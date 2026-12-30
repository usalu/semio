"""♨️ Used hall unit heater in its swivel yoke on a Euro pallet in aquarell at 1:50, 1:100, 1:200 and 1:500: the grey casing left as bare paper with a neutral shade and a soot cloud at the outlet, the coil a cool blue field behind six pencil louvres, the black yoke one dark brush line with sienna rust, two red caps as the accent. Every number is placed by hand."""
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, K, ALL, text, stroke, lathe, cut, blob
from garden import Garden
from ra33_joinery import pool

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT = "🧱️components/used-hall-unit-heater", "yard"
PW, BS, HF, AF, LA, MP, GW, SP, PC, PA, SO, RU = "pallet-softwood", "bracket-steel", "hammer-finish", "aluminium-fins", "louvre-aluminium", "motor-paint", "guard-wire", "steel-pipe", "pe-cap", "plate-aluminium", "soot", "rust"
INK = {"wood": (PW, "yellow-ochre-pale", .9), "wood2": (PW, "yellow-ochre", .68), "batten": (PW, "burnt-sienna-pale", .88), "batten2": (PW, "burnt-sienna", .66),
       "sheet": (HF, "paper", .95), "shade": (HF, "neutral-tint-pale", .8), "core": (HF, "neutral-tint", .62), "soot": (SO, "neutral-tint", .6), "soot2": (SO, "sepia", .5),
       "coil": (AF, "shadow-blue", .78), "coil2": (AF, "neutral-tint", .65), "louvre": (LA, "paper", .95), "tag": (PA, "shadow-blue", .8),
       "motor": (MP, "neutral-tint-pale", .85), "motor2": (MP, "neutral-tint", .6), "hub": (MP, "sepia", .5), "wire": (GW, "ultramarine-pale", .85),
       "steel": (BS, "neutral-tint", .62), "plate": (BS, "neutral-tint-pale", .85), "knuckle": (BS, "sepia", .5), "rust": (RU, "burnt-sienna", .66),
       "pipe": (SP, "burnt-sienna", .68), "cap": (PC, "alizarin", .68), "cable": (PC, "neutral-tint", .6)}
NOTES = text("Used hall unit heater stored in its swivel yoke on two battens on a Euro pallet, painted wet: the grey hammer-finish casing stays bare paper inside a swaying pencil contour with a neutral shade low on the right and a soot cloud at the upper front corner, the coil is a cool blue field behind six pencil louvres, the wire guard is a few pencil hoops round the dark impeller, the black yoke is one dark brush line with sienna rust at its ends, the two capped stubs are red dots and the pallet a pale ochre wash.",
             "Gebrauchter Hallen-Lufterhitzer in seiner Schwenkkonsole auf zwei Kanthölzern auf einer Europalette, nass gemalt: das graue Gehäuse mit Hammerschlaglack bleibt blankes Papier in einer schwankenden Bleistiftkontur"
             " mit einem neutralen Schatten unten rechts und einer Rußwolke an der oberen Vorderecke, das Register ist ein kühles blaues Feld hinter sechs Bleistiftlamellen, der Schutzkorb sind wenige Bleistiftringe um das dunkle Laufrad,"
             " die schwarze Konsole ist ein dunkler Pinselstrich mit Rost in Siena an den Enden, die zwei verschlossenen Stutzen sind rote Tupfer und die Palette eine helle Ockerlavierung.")
ROWS = ((1, -.35, .05), (2, 0.0, .0725), (3, .35, .05))
FILES = ((1, -.5275), (2, 0.0), (3, .5275))
AXIS = (0.0, .504, 0.0)


def hide(p, view, *ids):
    """🙈 Takes bodies out of the one view in which another part covers them completely in every pose."""
    p.s.views[view] = [shape for shape in p.s.views[view] if shape["id"] not in ids]


def shell(p, id, bone, ink, *rings):
    """🧱 A wall of the hollow casing that only the model has: its three faces are drawn flat by hand instead."""
    p.cloud(id, bone, ink, 0, *rings)
    for view in ALL: hide(p, view, id)


def lay(p, view, id, bone, ink, outline, lo, hi):
    """🌘 The second touch on a flat face in the model: a thin body cut from the hand-drawn outline of its glaze in that view, between the world depths lo and hi."""
    o = p.s.bones[bone]["frame"]["o"]
    material, swatch, tone = INK[ink]
    k, plane, profile = {E_: (2, "xy", [(a - o[0], b - o[1]) for a, b, *_ in outline]), F_: (0, "yz", [(b - o[1], a - o[2]) for a, b, *_ in outline]), P_: (1, "zx", [(b - o[2], a - o[0]) for a, b, *_ in outline])}[view]
    p.add(cut(id, bone, material, swatch, profile, plane, min(lo, hi) - o[k], max(lo, hi) - o[k], role="texture", tone=tone))


def touch(p, view, id, bone, ink, outline, z, lo, hi):
    """💧 A second wash on a flat face, the same outline in the drawing and as a proud body in the model."""
    p.s.glaze(view, id, bone, outline, INK[ink][1], INK[ink][2], z)
    lay(p, view, id, bone, ink, outline, lo, hi)


def hoop(p, id, x, radius, wire):
    """⭕ One wire hoop of the guard in the model, turned about the motor axis."""
    origin = p.local("unit", AXIS)
    p.add(lathe(id, "unit", GW, "graphite", [[x - wire, radius - wire], [x + wire, radius - wire], [x + wire, radius + wire], [x - wire, radius + wire], [x - wire, radius - wire]], [1, 0, 0], origin, role="detail", tone=.35))


def spoke(p, id, a, b, wire):
    """✏️ One wire spoke of the guard in the model from the world point a to b."""
    p.add(stroke(id, "unit", GW, "graphite", p.local("unit", a), p.local("unit", b), wire, wire, role="detail", tone=.35))


def s50(p):
    s = p.s
    print(s.ruler[str(s.scale)], {b: s.bones[b]["frame"] for b in ("pallet", "unit", "bracket", "fan", "louvre-5")})
    s.ground(E_, "ground", ROOT, [(-.46, 0.0), (-.1, .008), (.3, 0.0), (.45, .005), (.5, -.022), (.1, -.03), (-.44, -.026)])
    s.ground(F_, "ground", ROOT, [(-.66, 0.0), (-.2, .008), (.3, 0.0), (.65, .006), (.7, -.022), (.1, -.03), (-.64, -.026)])
    s.ground(P_, "ground", ROOT, [(-.2, -.612), (.2, -.622), (.412, -.61), (.42, -.2), (.414, .3), (.455, .1), (.47, -.63), (.38, -.675), (-.1, -.665)])
    for i, x, h in ROWS:
        p.cloud(f"bottom-board-{i}", "pallet", "wood2", 1, (x, 0.0, 0, h, .6, 8), (x + .002, .011, .003, h + .001, .6, 8), (x, .022, 0, h, .599, 8))
        for j, z in FILES:
            p.cloud(f"block-{i}-{j}", "pallet", "wood", 2, (x, .022, z, h, .0725, 6), (x - .002, .06, z + .001, h + .001, .0735, 6), (x, .1, z, h, .0725, 6))
    for j, z in FILES:
        p.cloud(f"stringer-{j}", "pallet", "wood2", 3, (0.0, .1, z, .4, .0725, 10), (.002, .111, z, .4, .073, 10), (0.0, .122, z, .4, .0725, 10))
    p.cloud("deck", "pallet", "wood", (4, 4, 1), (0.0, .122, 0, .4, .6, 10), (.002, .133, -.002, .4, .6, 10), (0.0, .144, 0, .4, .6, 10))
    touch(p, P_, "deck-shade", "pallet", "wood2", [(.392, -.592, K), (.394, -.1), (.39, .46), (.345, .12), (.33, -.38), (.16, -.5), (-.14, -.53), (-.36, -.556), (-.384, -.594, K), (0.0, -.597)], 1.1, .143, .149)
    for k, (x, z0, z1) in enumerate(((-.234, -.58, .57), (-.093, -.57, .585), (.093, -.585, -.34), (.094, .33, .58), (.235, -.58, -.345))):
        s.pencil(P_, f"deck-gap-{k}", "pallet", [(x, z0), (x + .003, (z0 + z1) / 2), (x - .001, z1)], 1.2)
    for k, x in ((0, -.234), (1, -.093)):
        p.add(stroke(f"deck-gap-{k}", "pallet", PW, "graphite", p.local("pallet", (x, .145, -.58)), p.local("pallet", (x, .145, .575)), .003, .003, role="detail", tone=.35))
    for j, z in ((1, -.23), (2, .23)):
        p.cloud(f"batten-{j}", "pallet", "batten", (7, 5, 2), (.14, .144, z, .24, .04, 8), (.142, .17, z + .001, .24, .0405, 8), (.14, .194, z, .24, .04, 8))
    p.dab("batten-shade", "pallet", "batten2", (7.1, 5.1, 2.1), (.33, .165, -.245), (.045, .02, .03))
    hide(p, E_, "batten-2", "stringer-2", "stringer-3", *[f"block-{i}-{j}" for i in (1, 2, 3) for j in (2, 3)])
    hide(p, F_, "bottom-board-1", "bottom-board-2", *[f"block-{i}-{j}" for i in (1, 2) for j in (1, 2, 3)])
    hide(p, P_, *[f"bottom-board-{i}" for i in (1, 2, 3)], *[f"stringer-{j}" for j in (1, 2, 3)], *[f"block-{i}-{j}" for i in (1, 2, 3) for j in (1, 2, 3)])

    p.cloud("column-plate", "bracket", "plate", (6, 1, 7), (-.391, .144, 0, .008, .06, 8), (-.3905, .5, .002, .008, .06, 8), (-.391, .864, 0, .008, .06, 8))
    p.cloud("upright", "bracket", "steel", (6.1, 1, 7), (-.367, .144, 0, .02, .02, 6), (-.365, .5, .001, .0205, .02, 6), (-.367, .864, 0, .02, .02, 6))
    p.cloud("arm-lower", "bracket", "steel", (6.2, 2, 1), (-.0845, .144, 0, .2625, .02, 10), (-.0845, .165, .001, .2625, .0205, 10), (-.0845, .184, 0, .2625, .02, 10))
    p.cloud("arm-upper", "bracket", "steel", (6.2, 2, 7), (-.0845, .824, 0, .2625, .02, 10), (-.0845, .845, -.001, .2625, .0205, 10), (-.0845, .864, 0, .2625, .02, 10))
    p.dab("bearing-lower", "bracket", "knuckle", (6.3, 2.1, 1), (.138, .172, 0), (.034, .02, .034))
    p.dab("bearing-upper", "bracket", "knuckle", (6.3, 2.1, 7.1), (.138, .838, 0), (.034, .022, .034))
    p.dab("rust-arm-upper", "bracket", "rust", (6.4, 2.2, 7.2), (.085, .845, -.012), (.07, .018, .014))
    p.dab("rust-upright-head", "bracket", "rust", (6.4, 2.2, 7.2), (-.362, .8, -.012), (.016, .058, .014))
    p.dab("rust-upright-foot", "bracket", "rust", (6.4, 2.2, 7.2), (-.362, .226, -.012), (.016, .078, .014))
    p.dab("rust-arm-weld", "bracket", "rust", (6.4, 2.2, 1), (-.29, .164, -.012), (.056, .017, .014))
    p.dab("rust-upper-cut", "bracket", "rust", (6.4, 2.3, 7.2), (.176, .844, 0.0), (.006, .017, .017))
    p.dab("rust-lower-cut", "bracket", "rust", (6.4, 2.3, 1), (.176, .164, 0.0), (.006, .017, .017))
    for k, (y, z) in enumerate(((.204, .036), (.204, -.036), (.804, .036), (.804, -.036))):
        p.add(blob(f"anchor-hole-{k}", "bracket", BS, "sepia", p.local("bracket", (-.399, y, z)), (.003, .009, .009), role="detail", tone=.4))
    pool(p, {"upright", "arm-lower", "arm-upper", "bearing-lower", "bearing-upper", "rust-arm-upper", "rust-upright-head", "rust-upright-foot", "rust-arm-weld", "rust-upper-cut", "rust-lower-cut"})
    hide(p, E_, "rust-upper-cut", "rust-lower-cut")
    hide(p, F_, "column-plate", "upright", "rust-arm-upper", "rust-upright-head", "rust-upright-foot", "rust-arm-weld")
    hide(p, P_, "arm-lower", "bearing-lower", "rust-arm-weld", "rust-upright-foot", "rust-lower-cut")
    s.wash(F_, "column-plate-top", "bracket", [(-.06, .816, K), (-.061, .864, K), (.06, .863, K), (.061, .815, K)], "neutral-tint-pale", .85, 1, curve=False)

    p.branch("fan-motor", "unit", "motor", (6.6, 0, 3), (-.15, .504, 0, .064), (-.1, .505, 0, .07), (-.046, .504, 0, .07))
    p.dab("fan-motor-shade", "unit", "motor2", (6.7, 0, 3.1), (-.096, .47, -.032), (.045, .03, .045))
    for k, (y, z, ry, rz) in enumerate(((.644, 0.0, .076, .07), (.547, -.133, .078, .068), (.391, -.082, .075, .072), (.391, .082, .077, .069), (.547, .133, .074, .071))):
        p.dab(f"fan-blade-{k + 1}", "fan", "motor2", (6.5, 0, 2.9), (-.058, y, z), (.012, ry, rz))
    pool(p, {"fan-motor-shade", *[f"fan-blade-{k}" for k in (1, 2, 3, 4, 5)]})
    hide(p, F_, "fan-motor", "fan-motor-shade", *[f"fan-blade-{k}" for k in (1, 2, 3, 4, 5)])
    for id, x, radius in (("guard-ring", -.044, .249), ("guard-hoop-1", -.075, .19), ("guard-hoop-2", -.105, .135), ("guard-hoop-3", -.135, .085)):
        hoop(p, id, x, radius, .005)
        s.pencil(E_, id, "unit", [(x, .504 - radius), (x - .003, .504), (x, .504 + radius)], 6.9)
        s.pencil(P_, id, "unit", [(x, -radius), (x - .003, 0.0), (x, radius)], 3.3)
    for k, (dy, dz) in enumerate(((1, 0), (-1, 0), (0, 1), (0, -1))):
        spoke(p, f"guard-spoke-{k}", (-.042, .504 + .25 * dy, .25 * dz), (-.146, .504 + .072 * dy, .072 * dz), .004)
    s.pencil(E_, "guard-top", "unit", [(-.04, .756), (-.09, .672), (-.146, .578)], 6.9)
    s.pencil(E_, "guard-bottom", "unit", [(-.04, .252), (-.092, .34), (-.146, .43)], 6.9)
    s.pencil(P_, "guard-left", "unit", [(-.04, .252), (-.09, .168), (-.146, .074)], 3.3)
    s.pencil(P_, "guard-right", "unit", [(-.04, -.252), (-.092, -.164), (-.146, -.074)], 3.3)

    shell(p, "back-panel", "unit", "sheet", (-.029, .194, 0, .008, .31, 10), (-.028, .5, .002, .008, .31, 10), (-.029, .814, 0, .008, .31, 10))
    shell(p, "wall-right", "unit", "sheet", (.138, .194, -.3025, .175, .0075, 10), (.139, .5, -.3025, .175, .0075, 10), (.138, .814, -.3025, .175, .0075, 10))
    shell(p, "wall-left", "unit", "sheet", (.138, .194, .3025, .175, .0075, 10), (.137, .5, .3025, .175, .0075, 10), (.138, .814, .3025, .175, .0075, 10))
    shell(p, "wall-top", "unit", "sheet", (.138, .799, 0, .175, .31, 10), (.139, .807, 0, .175, .31, 10), (.138, .814, 0, .175, .31, 10))
    shell(p, "wall-bottom", "unit", "sheet", (.138, .194, 0, .175, .31, 10), (.137, .202, 0, .175, .31, 10), (.138, .209, 0, .175, .31, 10))
    p.cloud("coil", "unit", "coil", (0, 4, 0), (.168, .234, 0, .035, .27, 8), (.169, .5, .002, .035, .27, 8), (.168, .774, 0, .035, .27, 8))
    pool(p, {"coil"})
    hide(p, E_, "coil")
    hide(p, P_, "coil")
    touch(p, F_, "coil-shade", "unit", "coil2", [(.264, .24, K), (.267, .5), (.261, .7), (.226, .52), (.15, .36), (-.02, .278), (-.2, .252), (-.05, .239)], 4.1, .203, .207)
    for k, (z, y0, y1) in enumerate(((-.16, .26, .75), (.05, .3, .74))):
        s.pencil(F_, f"coil-fin-{k}", "unit", [(z, y0), (z + .004, (y0 + y1) / 2), (z - .001, y1)], 4.2)
        p.add(stroke(f"coil-fin-{k}", "unit", AF, "graphite", p.local("unit", (.205, y0, z)), p.local("unit", (.205, y1, z)), .003, .003, role="detail", tone=.35))
    for k in (1, 2, 3, 4, 5, 6):
        y = .189 + .09 * k
        p.cloud(f"louvre-blade-{k}", f"louvre-{k}", "louvre", (4, 6, 3), (.3, y - .0075, 0, .0425, .28, 8), (.3005, y, .002, .0425, .28, 8), (.3, y + .0075, 0, .0425, .28, 8))
    hide(p, P_, *[f"louvre-blade-{k}" for k in (1, 2, 3, 4, 5)])
    s.wash(E_, "casing-face", "unit", [(-.037, .194, K), (-.039, .35), (-.035, .52), (-.038, .68), (-.037, .814, K), (.06, .817), (.16, .812), (.25, .815), (.313, .814, K), (.315, .66), (.311, .5), (.314, .34), (.313, .194, K), (.22, .191), (.12, .196), (.03, .193)], "paper", .95, 8)
    s.wash(F_, "casing-face", "unit", [(-.31, .194, K), (-.312, .4), (-.308, .62), (-.31, .814, K), (-.1, .817), (.12, .812), (.31, .814, K), (.312, .6), (.308, .38), (.31, .194, K), (.1, .191), (-.12, .196)], "paper", .95, 5,
           holes=[[(-.295, .209, K), (-.293, .5), (-.295, .799, K), (0.0, .797), (.295, .799, K), (.293, .5), (.295, .209, K), (0.0, .211)]])
    s.glaze(P_, "casing-under", "unit", [(-.037, -.31, K), (-.037, .31, K), (.313, .31, K), (.313, -.31, K)], "paper", .95, 3.8, curve=False)
    s.wash(P_, "casing-face", "unit", [(-.037, -.31, K), (-.039, -.1), (-.035, .12), (-.037, .31, K), (.08, .313), (.2, .308), (.313, .31, K), (.315, .1), (.311, -.12), (.313, -.31, K), (.2, -.313), (.07, -.308)], "paper", .95, 4)
    touch(p, E_, "casing-shade", "unit", "shade", [(.305, .2, K), (.306, .5), (.303, .59), (.25, .55), (.17, .42), (.09, .3), (-.02, .24), (-.03, .202, K), (.14, .2)], 8.1, -.31, -.3145)
    touch(p, E_, "casing-core", "unit", "core", [(.303, .203, K), (.304, .36), (.285, .3), (.2, .226), (.08, .21), (.2, .204)], 8.2, -.3135, -.3175)
    touch(p, E_, "soot-side", "unit", "soot", [(.31, .81, K), (.308, .7), (.3, .612), (.262, .604), (.236, .66), (.21, .72), (.222, .79), (.25, .811)], 8.3, -.31, -.316)
    touch(p, E_, "soot-core", "unit", "soot2", [(.306, .806, K), (.304, .74), (.285, .7), (.268, .76), (.275, .806)], 8.4, -.315, -.3185)
    touch(p, P_, "soot-top", "unit", "soot", [(.31, -.305, K), (.311, 0.0), (.309, .3, K), (.25, .302), (.225, .15), (.238, -.05), (.215, -.2), (.24, -.303)], 4.1, .814, .817)
    touch(p, P_, "top-shade", "unit", "shade", [(-.03, -.303, K), (.2, -.3), (.204, -.2), (.1, -.17), (-.02, -.212)], 4.2, .814, .8165)
    touch(p, E_, "type-plate", "unit", "tag", [(-.016, .632, K), (-.017, .689, K), (.083, .69, K), (.082, .63, K)], 8.5, -.31, -.313)
    s.pencil(E_, "type-plate-edge", "unit", [(-.016, .632, K), (-.017, .689, K), (.083, .69, K), (.082, .63, K)], 8.6, closed=True)
    p.cloud("terminal-box", "unit", "motor2", (9, 5, 5), (.033, .46, -.335, .05, .025, 6), (.034, .5, -.336, .051, .025, 6), (.033, .54, -.335, .05, .025, 6))
    p.dab("terminal-box-core", "unit", "hub", (9.1, 5.1, 5.1), (.058, .476, -.351), (.02, .012, .009))
    p.branch("cut-cable", "unit", "cable", (9.2, 5.2, 0), (.03, .462, -.335, .0075), (.036, .38, -.337, .0075), (.028, .3, -.334, .0075), (.034, .24, -.335, .007))
    for name, y in (("flow", .694), ("return", .314)):
        p.branch(f"stub-{name}", "unit", "pipe", (0, 5, 5), (.168, y, -.312, .017), (.168, y + .001, -.345, .017), (.168, y, -.372, .017))
        p.dab(f"cap-{name}", "unit", "cap", (9, 5.1, 5.1), (.168, y, -.381), (.021, .021, .01))
    pool(p, {"terminal-box-core", "cut-cable", "stub-flow", "stub-return", "cap-flow", "cap-return"})
    hide(p, E_, "stub-flow", "stub-return")
    hide(p, P_, "cut-cable", "stub-return", "cap-return")


def s100(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.48, 0.0), (0.0, .012), (.46, 0.0), (.52, -.035), (.05, -.05), (-.46, -.04)])
    s.ground(F_, "ground", ROOT, [(-.68, 0.0), (0.0, .012), (.66, 0.0), (.72, -.035), (.05, -.05), (-.66, -.04)])
    s.ground(P_, "ground", ROOT, [(-.15, -.615), (.25, -.628), (.415, -.61), (.425, .25), (.47, .05), (.49, -.64), (.37, -.7), (-.05, -.69)])
    for i, x, h in ROWS:
        for j, z in FILES:
            p.cloud(f"block-{i}-{j}", "pallet", "wood2", 1, (x, 0.0, z, h, .0725, 5), (x + .003, .05, z - .002, h + .002, .074, 5), (x, .1, z, h, .0725, 5))
    p.cloud("deck", "pallet", "wood", 2, (0.0, .1, 0, .4, .6, 8), (.003, .122, -.003, .4, .6, 8), (0.0, .144, 0, .4, .6, 8))
    touch(p, P_, "deck-shade", "pallet", "wood2", [(.39, -.59, K), (.392, .0), (.388, .42), (.335, -.3), (.1, -.5), (-.34, -.55), (-.38, -.592, K)], 2.1, .142, .153)
    for j, z in ((1, -.23), (2, .23)):
        p.cloud(f"batten-{j}", "pallet", "batten", (5, 3, 3), (.14, .144, z, .24, .04, 6), (.143, .17, z, .24, .041, 6), (.14, .194, z, .24, .04, 6))
    pool(p, {f"block-{i}-{j}" for i in (1, 2, 3) for j in (1, 2, 3)})
    hide(p, E_, "batten-2", *[f"block-{i}-{j}" for i in (1, 2, 3) for j in (2, 3)])
    hide(p, F_, *[f"block-{i}-{j}" for i in (1, 2) for j in (1, 2, 3)])
    hide(p, P_, *[f"block-{i}-{j}" for i in (1, 2, 3) for j in (1, 2, 3)])

    p.cloud("post", "bracket", "steel", (4, 1, 6), (-.371, .144, 0, .024, .03, 5), (-.368, .5, .002, .025, .03, 5), (-.371, .864, 0, .024, .03, 5))
    p.cloud("arm-lower", "bracket", "steel", (4.1, 2, 1), (-.0845, .144, 0, .2625, .02, 8), (-.0845, .164, .002, .2625, .021, 8), (-.0845, .184, 0, .2625, .02, 8))
    p.cloud("arm-upper", "bracket", "steel", (4.1, 2, 6), (-.0845, .824, 0, .2625, .02, 8), (-.0845, .846, -.002, .2625, .021, 8), (-.0845, .864, 0, .2625, .02, 8))
    p.dab("rust-arm-upper", "bracket", "rust", (4.2, 2.1, 6.1), (.1, .845, -.008), (.076, .019, .017))
    p.dab("rust-post-foot", "bracket", "rust", (4.2, 2.1, 6.1), (-.366, .24, -.012), (.02, .09, .022))
    pool(p, {"post", "arm-lower", "arm-upper", "rust-arm-upper", "rust-post-foot"})
    hide(p, F_, "post", "rust-post-foot")
    hide(p, P_, "arm-lower", "rust-post-foot")
    s.wash(F_, "post-top", "bracket", [(-.03, .818, K), (-.031, .864, K), (.03, .863, K), (.031, .817, K)], "neutral-tint", .62, 1, role="texture", curve=False)

    p.branch("fan-motor", "unit", "motor", (4.6, 0, 3), (-.15, .504, 0, .066), (-.095, .506, 0, .072), (-.05, .504, 0, .07))
    p.dab("fan-motor-shade", "unit", "motor2", (4.7, 0, 3.1), (-.1, .468, -.036), (.044, .032, .046))
    for k, (y, z) in enumerate(((.642, 0.0), (.546, -.131), (.393, -.08), (.392, .083), (.548, .13))):
        p.dab(f"fan-blade-{k + 1}", "fan", "motor2", (4.5, 0, 2.9), (-.06, y, z), (.015, .083, .076))
    pool(p, {"fan-motor-shade", *[f"fan-blade-{k}" for k in (1, 2, 3, 4, 5)]})
    hide(p, F_, "fan-motor", "fan-motor-shade", *[f"fan-blade-{k}" for k in (1, 2, 3, 4, 5)])
    hoop(p, "guard-ring", -.047, .245, .008)
    hoop(p, "guard-hoop", -.1, .15, .008)
    for k, (dy, dz) in enumerate(((1, 0), (-1, 0), (0, 1), (0, -1))):
        spoke(p, f"guard-spoke-{k}", (-.045, .504 + .245 * dy, .245 * dz), (-.144, .504 + .074 * dy, .074 * dz), .006)
    s.pencil(E_, "guard-top", "unit", [(-.04, .754), (-.1, .66), (-.146, .58)], 4.9)
    s.pencil(E_, "guard-bottom", "unit", [(-.04, .254), (-.098, .35), (-.146, .428)], 4.9)
    s.pencil(E_, "guard-hoop", "unit", [(-.1, .354), (-.104, .5), (-.1, .654)], 4.9)
    s.pencil(P_, "guard-left", "unit", [(-.04, .25), (-.1, .156), (-.146, .076)], 3.3)
    s.pencil(P_, "guard-right", "unit", [(-.04, -.25), (-.098, -.152), (-.146, -.076)], 3.3)
    s.pencil(P_, "guard-hoop", "unit", [(-.1, -.15), (-.104, 0.0), (-.1, .15)], 3.3)

    shell(p, "back-panel", "unit", "sheet", (-.022, .194, 0, .015, .31, 8), (-.021, .5, .003, .015, .31, 8), (-.022, .814, 0, .015, .31, 8))
    shell(p, "wall-right", "unit", "sheet", (.138, .194, -.295, .175, .015, 8), (.14, .5, -.295, .175, .015, 8), (.138, .814, -.295, .175, .015, 8))
    shell(p, "wall-left", "unit", "sheet", (.138, .194, .295, .175, .015, 8), (.136, .5, .295, .175, .015, 8), (.138, .814, .295, .175, .015, 8))
    shell(p, "wall-top", "unit", "sheet", (.138, .784, 0, .175, .31, 8), (.14, .8, 0, .175, .31, 8), (.138, .814, 0, .175, .31, 8))
    shell(p, "wall-bottom", "unit", "sheet", (.138, .194, 0, .175, .31, 8), (.136, .21, 0, .175, .31, 8), (.138, .224, 0, .175, .31, 8))
    p.cloud("coil", "unit", "coil", (0, 4, 0), (.16, .234, 0, .04, .265, 6), (.162, .5, .003, .04, .267, 6), (.16, .774, 0, .04, .265, 6))
    pool(p, {"coil"})
    hide(p, E_, "coil")
    hide(p, P_, "coil")
    touch(p, F_, "coil-shade", "unit", "coil2", [(.258, .245, K), (.262, .52), (.25, .68), (.2, .46), (.06, .3), (-.16, .256)], 4.1, .2, .21)
    for k in (1, 2, 3, 4, 5, 6):
        y = .189 + .09 * k
        p.cloud(f"louvre-blade-{k}", f"louvre-{k}", "louvre", (3, 6, 3), (.3, y - .015, 0, .0425, .275, 6), (.302, y, .003, .0425, .275, 6), (.3, y + .015, 0, .0425, .275, 6))
    hide(p, P_, *[f"louvre-blade-{k}" for k in (1, 2, 3, 4, 5)])
    s.wash(E_, "casing-face", "unit", [(-.037, .194, K), (-.041, .42), (-.034, .63), (-.037, .814, K), (.1, .819), (.22, .81), (.313, .814, K), (.317, .6), (.31, .4), (.313, .194, K), (.18, .189), (.06, .198)], "paper", .95, 6)
    s.wash(F_, "casing-face", "unit", [(-.31, .194, K), (-.314, .5), (-.31, .814, K), (-.05, .819), (.15, .81), (.31, .814, K), (.314, .52), (.31, .194, K), (.08, .189), (-.14, .198)], "paper", .95, 5,
           holes=[[(-.28, .224, K), (-.277, .5), (-.28, .784, K), (0.0, .781), (.28, .784, K), (.277, .5), (.28, .224, K), (0.0, .227)]])
    s.glaze(P_, "casing-under", "unit", [(-.037, -.31, K), (-.037, .31, K), (.313, .31, K), (.313, -.31, K)], "paper", .95, 3.8, curve=False)
    s.wash(P_, "casing-face", "unit", [(-.037, -.31, K), (-.041, 0.0), (-.037, .31, K), (.14, .315), (.313, .31, K), (.317, .05), (.313, -.31, K), (.16, -.315)], "paper", .95, 4)
    touch(p, E_, "casing-shade", "unit", "shade", [(.303, .203, K), (.305, .47), (.298, .57), (.2, .44), (.08, .29), (-.025, .235), (-.028, .204, K)], 6.1, -.31, -.318)
    touch(p, E_, "casing-core", "unit", "core", [(.3, .206, K), (.301, .35), (.24, .26), (.1, .215)], 6.2, -.317, -.324)
    touch(p, E_, "soot-side", "unit", "soot", [(.308, .808, K), (.306, .68), (.29, .6), (.24, .65), (.205, .74), (.23, .806)], 6.3, -.31, -.32)
    touch(p, P_, "soot-top", "unit", "soot", [(.308, -.303, K), (.31, 0.0), (.307, .298, K), (.24, .3), (.215, .1), (.235, -.12), (.22, -.3)], 4.1, .814, .824)
    p.cloud("terminal-box", "unit", "motor2", (7, 5, 5), (.033, .46, -.335, .05, .025, 5), (.035, .5, -.337, .052, .025, 5), (.033, .54, -.335, .05, .025, 5))
    p.branch("cut-cable", "unit", "cable", (7.1, 5.1, 0), (.03, .462, -.335, .015), (.037, .36, -.337, .015), (.031, .24, -.335, .014))
    for name, y in (("flow", .694), ("return", .314)):
        p.dab(f"cap-{name}", "unit", "cap", (7, 5.1, 5.1), (.168, y, -.35), (.026, .026, .04))
    pool(p, {"terminal-box", "cut-cable", "cap-flow", "cap-return"})
    hide(p, P_, "cut-cable", "cap-return")


def s200(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.5, 0.0), (0.0, .02), (.48, 0.0), (.56, -.07), (.0, -.1), (-.46, -.08)])
    s.ground(F_, "ground", ROOT, [(-.7, 0.0), (0.0, .02), (.68, 0.0), (.76, -.07), (.0, -.1), (-.66, -.08)])
    s.ground(P_, "ground", ROOT, [(-.1, -.62), (.3, -.64), (.42, -.6), (.43, .2), (.5, -.1), (.52, -.66), (.36, -.74), (.0, -.72)])
    for i, x, h in ROWS:
        p.cloud(f"runner-{i}", "pallet", "wood2", 1, (x, 0.0, 0, h, .6, 5), (x + .004, .04, .004, h + .003, .6, 5), (x, .084, 0, h, .6, 5))
    p.cloud("deck", "pallet", "wood", 2, (0.0, .084, 0, .4, .6, 6), (.004, .115, -.004, .4, .6, 6), (0.0, .144, 0, .4, .6, 6))
    touch(p, P_, "deck-shade", "pallet", "wood2", [(.385, -.585, K), (.388, .1), (.38, .38), (.3, -.36), (-.3, -.53), (-.37, -.588, K)], 2.1, .14, .162)
    for j, z in ((1, -.23), (2, .23)):
        p.cloud(f"batten-{j}", "pallet", "wood2", (5, 3, 3), (.14, .144, z, .24, .04, 5), (.144, .17, z, .24, .042, 5), (.14, .194, z, .24, .04, 5))
    pool(p, {"runner-1", "runner-2", "runner-3", "batten-1", "batten-2"})
    hide(p, E_, "batten-2")
    hide(p, F_, "runner-1", "runner-2")
    hide(p, P_, "runner-1", "runner-2", "runner-3")

    p.cloud("post", "bracket", "steel", (4, 1, 6), (-.365, .144, 0, .03, .03, 5), (-.361, .5, .003, .031, .03, 5), (-.365, .864, 0, .03, .03, 5))
    p.cloud("arm-lower", "bracket", "steel", (4.1, 2, 1), (-.0785, .144, 0, .2565, .03, 6), (-.0785, .17, .003, .2565, .031, 6), (-.0785, .194, 0, .2565, .03, 6))
    p.cloud("arm-upper", "bracket", "steel", (4.1, 2, 6), (-.0785, .814, 0, .2565, .03, 6), (-.0785, .84, -.003, .2565, .031, 6), (-.0785, .864, 0, .2565, .03, 6))
    p.dab("rust-arm-upper", "bracket", "rust", (4.2, 2.1, 6.1), (.11, .84, -.012), (.066, .023, .03))
    pool(p, {"post", "arm-lower", "arm-upper", "rust-arm-upper"})
    hide(p, F_, "post")
    hide(p, P_, "arm-lower")

    cone = [(-.15, .07), (-.092, .17), (-.037, .255)]
    p.add(lathe("guard", "unit", GW, "ultramarine-pale", [[-.15, 0.0], *[[x, q] for x, q in cone], [-.037, 0.0]], [1, 0, 0], p.local("unit", AXIS), role="texture", tone=.85))
    s.wash(E_, "guard", "unit", [(-.15, .434, K), (-.15, .574, K), (-.092, .676), (-.037, .759, K), (-.037, .249, K), (-.094, .336)], "ultramarine-pale", .85, 4.5, role="texture")
    s.wash(P_, "guard", "unit", [(-.15, -.07, K), (-.15, .07, K), (-.092, .172), (-.037, .255, K), (-.037, -.255, K), (-.094, -.168)], "ultramarine-pale", .85, 3)
    p.branch("fan", "fan", "motor2", (4.6, 0, 3.1), (-.118, .504, 0, .145), (-.095, .505, 0, .185), (-.07, .504, 0, .215))
    pool(p, {"fan"})
    hide(p, F_, "fan")
    for shapes in s.views.values():
        for shape in shapes:
            if shape["id"] == "guard": shape["role"] = "texture"

    shell(p, "wall-right", "unit", "sheet", (.138, .194, -.28, .175, .03, 6), (.141, .5, -.28, .175, .03, 6), (.138, .814, -.28, .175, .03, 6))
    shell(p, "wall-left", "unit", "sheet", (.138, .194, .28, .175, .03, 6), (.135, .5, .28, .175, .03, 6), (.138, .814, .28, .175, .03, 6))
    shell(p, "wall-top", "unit", "sheet", (.138, .754, 0, .175, .31, 6), (.141, .785, 0, .175, .31, 6), (.138, .814, 0, .175, .31, 6))
    shell(p, "wall-bottom", "unit", "sheet", (.138, .194, 0, .175, .31, 6), (.135, .225, 0, .175, .31, 6), (.138, .254, 0, .175, .31, 6))
    p.cloud("coil", "unit", "coil", (0, 4, 0), (.08, .25, 0, .117, .255, 5), (.083, .5, .004, .117, .258, 5), (.08, .758, 0, .117, .255, 5))
    pool(p, {"coil"})
    hide(p, E_, "coil")
    hide(p, P_, "coil")
    for k in (1, 3, 5):
        y = .189 + .09 * k
        p.cloud(f"louvre-blade-{k}", f"louvre-{k}", "louvre", (3, 6, 3), (.3, y - .02, 0, .0425, .245, 5), (.303, y, .004, .0425, .247, 5), (.3, y + .02, 0, .0425, .245, 5))
    hide(p, P_, "louvre-blade-1", "louvre-blade-3")
    s.wash(E_, "casing-face", "unit", [(-.037, .194, K), (-.044, .5), (-.037, .814, K), (.14, .822), (.313, .814, K), (.32, .5), (.313, .194, K), (.13, .186)], "paper", .95, 6)
    s.wash(F_, "casing-face", "unit", [(-.31, .194, K), (-.317, .5), (-.31, .814, K), (.0, .822), (.31, .814, K), (.317, .5), (.31, .194, K), (.0, .186)], "paper", .95, 5,
           holes=[[(-.25, .254, K), (-.246, .5), (-.25, .754, K), (0.0, .75), (.25, .754, K), (.246, .5), (.25, .254, K), (0.0, .258)]])
    s.glaze(P_, "casing-under", "unit", [(-.037, -.31, K), (-.037, .31, K), (.313, .31, K), (.313, -.31, K)], "paper", .95, 3.8, curve=False)
    s.wash(P_, "casing-face", "unit", [(-.037, -.31, K), (-.044, 0.0), (-.037, .31, K), (.14, .318), (.313, .31, K), (.32, .0), (.313, -.31, K), (.14, -.318)], "paper", .95, 4)
    touch(p, E_, "casing-shade", "unit", "shade", [(.3, .21, K), (.302, .5), (.2, .4), (.0, .27), (-.02, .212, K)], 6.1, -.31, -.326)
    touch(p, E_, "soot-side", "unit", "soot", [(.305, .805, K), (.303, .62), (.25, .66), (.2, .78), (.24, .803)], 6.3, -.31, -.332)
    touch(p, P_, "soot-top", "unit", "soot", [(.305, -.3, K), (.308, 0.0), (.304, .295, K), (.23, .28), (.21, .0), (.23, -.29)], 4.1, .814, .832)
    p.cloud("terminal-box", "unit", "motor2", (7, 5, 5), (.033, .46, -.345, .05, .035, 4), (.036, .5, -.347, .052, .035, 4), (.033, .54, -.345, .05, .035, 4))
    for name, y in (("flow", .694), ("return", .314)):
        p.dab(f"cap-{name}", "unit", "cap", (7, 5.1, 5.1), (.168, y, -.35), (.03, .03, .04))
    pool(p, {"terminal-box", "cap-flow", "cap-return"})
    hide(p, P_, "cap-return")


def s500(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.52, 0.0), (.0, .03), (.54, 0.0), (.5, -.2), (-.46, -.18)])
    s.ground(F_, "ground", ROOT, [(-.72, 0.0), (.0, .03), (.74, 0.0), (.7, -.2), (-.66, -.18)])
    s.ground(P_, "ground", ROOT, [(.0, -.66), (.44, -.62), (.46, .2), (.62, -.3), (.5, -.82)])
    p.cloud("pallet", "pallet", "wood", 1, (0.0, 0.0, 0, .4, .6, 5), (.006, .07, -.006, .4, .6, 5), (0.0, .144, 0, .4, .6, 5))
    touch(p, P_, "pallet-touch", "pallet", "wood2", [(.38, -.58, K), (.385, .1), (.33, -.3), (.0, -.5), (-.3, -.585, K)], 1.1, .14, .19)
    p.cloud("post", "bracket", "steel", (2, 1, 5), (-.345, .144, 0, .055, .055, 5), (-.339, .5, .005, .056, .055, 5), (-.345, .864, 0, .055, .055, 5))
    p.cloud("arm-lower", "bracket", "steel", (2, 1, 1), (-.165, .144, 0, .135, .055, 5), (-.165, .2, .004, .135, .056, 5), (-.165, .254, 0, .135, .055, 5))
    p.cloud("arm-upper", "bracket", "steel", (2, 5, 5), (-.071, .754, 0, .249, .055, 5), (-.071, .81, -.004, .249, .056, 5), (-.071, .864, 0, .249, .055, 5))
    p.branch("fan-drum", "fan", "motor2", (2.5, 0, 2.5), (-.15, .504, 0, .13), (-.1, .506, 0, .195), (-.037, .504, 0, .2))
    p.cloud("unit-block", "unit", "sheet", (3, 3, 3), (.138, .144, 0, .175, .31, 5), (.144, .45, .006, .177, .31, 5), (.138, .77, 0, .175, .31, 5))
    touch(p, E_, "soot", "unit", "soot", [(.3, .75, K), (.302, .45), (.297, .22), (.262, .4), (.24, .62), (.25, .74)], 3.1, -.31, -.35)
    touch(p, F_, "outlet", "unit", "coil", [(-.24, .22), (-.25, .48), (-.232, .7), (.0, .71), (.24, .695), (.25, .45), (.236, .212), (.0, .2)], 3.1, .313, .345)
    pool(p, {"pallet", "post", "arm-lower", "arm-upper", "fan-drum"})
    hide(p, F_, "post", "arm-lower", "fan-drum")
    hide(p, P_, "arm-lower")


SHEETS = [
    (50, s50,
     [("The casing face is bare paper inside a swaying pencil contour with a neutral shade over the lower right half, a narrow dark pool at the front foot and the soot cloud with a sepia core at the upper front corner; the coil is a cool blue field behind six pencil louvres, the guard four pencil hoops and two contour strokes round five dark blades.",
       "Die Gehäuseseite ist blankes Papier in einer schwankenden Bleistiftkontur mit neutralem Schatten über der unteren rechten Hälfte, einer schmalen dunklen Lache am vorderen Fuß und der Rußwolke mit Sepiakern an der oberen Vorderecke;"
       " das Register ist ein kühles blaues Feld hinter sechs Bleistiftlamellen, der Korb vier Bleistiftringe und zwei Konturstriche um fünf dunkle Flügel."),
      ("Louvres, casing walls and cable are painted 15 mm thick (0.3 mm on paper), the column plate 16 mm instead of 8 mm; the yoke tubes keep their 40 mm, the pallet its 144 mm.",
       "Lamellen, Gehäusewände und Kabel sind 15 mm dick gemalt (0,3 mm auf dem Papier), die Stützenplatte 16 mm statt 8 mm; die Konsolrohre behalten 40 mm, die Palette 144 mm."),
      ("The five deck boards are one ochre wash with open pencil gaps; stringers and bottom boards are the darker ochre without a line; the pivot bearings are sepia knuckles round the arm ends.",
       "Die fünf Deckbretter sind eine Ockerlavierung mit offenen Bleistiftfugen; Längsbretter und Bodenbretter sind dunkler Ocker ohne Linie; die Drehlager sind Sepiaknoten um die Armenden."),
      ("Hammer-finish texture, screws, coil headers, the stipple of rust and soot (painted as blooms), anchor holes in the drawing.",
       "Hammerschlagstruktur, Schrauben, Registersammler, die Punktierung von Rost und Ruß (als Blüten gemalt), Ankerlöcher in der Zeichnung.")],
     [("The casing is hollow: four walls and a back panel round the recessed coil block, six louvre blades on their own bones in the open frame; shade, core, soot and type plate are thin sheets cut from the painted outlines, 3 to 8 mm proud.",
       "Das Gehäuse ist hohl: vier Wände und eine Rückwand um den zurückgesetzten Registerblock, sechs Lamellen auf eigenen Knochen im offenen Rahmen; Schatten, Kern, Ruß und Typenschild sind dünne Blätter aus den gemalten Umrissen, 3 bis 8 mm vorstehend."),
      ("Walls 15 mm, guard wire 10 mm, spokes 8 mm, impeller blades as five round paddles of 150 mm on the fan bone.",
       "Wände 15 mm, Korbdraht 10 mm, Speichen 8 mm, Laufradflügel als fünf runde Paddel von 150 mm auf dem Ventilatorknochen."),
      ("The guard is four turned hoops and four spokes, so the impeller shows through; the rust films are soft lenses on the right side of the yoke and on both cut arm ends.",
       "Der Korb sind vier gedrehte Ringe und vier Speichen, das Laufrad bleibt sichtbar; die Rostfilme sind weiche Linsen auf der rechten Seite der Konsole und an beiden Schnittenden der Arme."),
      ("Ground wash, coil fins beyond two graphite strokes, the fan opening in the back panel (closed behind the impeller).",
       "Bodenlavierung, Registerlamellen bis auf zwei Graphitstriche, die Ventilatoröffnung in der Rückwand (hinter dem Laufrad geschlossen).")]),
    (100, s100,
     [("Casing face as paper with one neutral shade, a small dark pool and one soot touch; six louvres as pencil bars over the blue coil; the yoke is a dark line with two rust touches, the caps are two red dots.",
       "Gehäuseseite als Papier mit einem neutralen Schatten, einer kleinen dunklen Lache und einem Rußtupfer; sechs Lamellen als Bleistiftbalken über dem blauen Register; die Konsole ist eine dunkle Linie mit zwei Rosttupfern, die Kappen sind zwei rote Punkte."),
      ("Louvres, walls and cable 30 mm (0.3 mm on paper); plate and upright merge into one post of 48 by 60 mm.",
       "Lamellen, Wände und Kabel 30 mm (0,3 mm auf dem Papier); Platte und Pfosten verschmelzen zu einem Pfosten von 48 mal 60 mm."),
      ("Deck with stringers is one wash, the nine blocks with their bottom boards are darker ochre touches without a line; stub and cap are one red touch; the guard is three pencil strokes.",
       "Deck mit Längsbrettern ist eine Lavierung, die neun Klötze mit ihren Bodenbrettern sind dunklere Ockertupfer ohne Linie; Stutzen und Kappe sind ein roter Tupfer; der Korb sind drei Bleistiftstriche."),
      ("Type plate, pivot bearings, deck gaps, coil fins, sepia cores, anchor holes.", "Typenschild, Drehlager, Deckfugen, Registerlamellen, Sepiakerne, Ankerlöcher.")],
     [("Hollow casing of four walls of 30 mm and a back panel round the coil block; second touches as cut sheets 8 to 14 mm proud.",
       "Hohles Gehäuse aus vier Wänden von 30 mm und einer Rückwand um den Registerblock; zweite Lagen als geschnittene Blätter, 8 bis 14 mm vorstehend."),
      ("Guard wire 16 mm, spokes 12 mm, five paddles of 165 mm on the fan bone.", "Korbdraht 16 mm, Speichen 12 mm, fünf Paddel von 165 mm auf dem Ventilatorknochen."),
      ("Guard reduced to the panel ring, one hoop and four spokes; two rust lenses.", "Korb auf den Rückwandring, einen Ring und vier Speichen reduziert; zwei Rostlinsen."),
      ("Ground wash, type plate, bearings, deck gaps.", "Bodenlavierung, Typenschild, Lager, Deckfugen.")]),
    (200, s200,
     [("One wash per mass: deck, casing face, guard cone; the runners, battens, yoke, terminal box and impeller are touches without a line, the soot is one dark touch at the upper front corner, the caps two red dots.",
       "Eine Lavierung je Masse: Deck, Gehäuseseite, Korbkegel; Kufen, Kanthölzer, Konsole, Klemmenkasten und Laufrad sind Tupfer ohne Linie, der Ruß ist ein dunkler Tupfer an der oberen Vorderecke, die Kappen zwei rote Punkte."),
      ("Yoke tubes 60 mm wide and 50 mm high, louvres 40 mm thick, deck 60 mm (0.3 mm on paper), walls 60 mm.",
       "Konsolrohre 60 mm breit und 50 mm hoch, Lamellen 40 mm dick, Deck 60 mm (0,3 mm auf dem Papier), Wände 60 mm."),
      ("Louvres 1, 3 and 5 only; blocks and bottom boards merge into three runners; motor and hoops merge into the pale guard cone with the impeller as its dark band.",
       "Nur die Lamellen 1, 3 und 5; Klötze und Bodenbretter verschmelzen zu drei Kufen; Motor und Ringe gehen im hellen Korbkegel auf, das Laufrad ist sein dunkles Band."),
      ("Cable, type plate, pencil details, all rust but one touch on the upper arm.", "Kabel, Typenschild, Bleistiftdetails, aller Rost bis auf einen Tupfer am oberen Arm.")],
     [("Hollow casing of four walls of 60 mm round the coil block that fills the back; three louvre bars in the opening; shade and soot as sheets 16 to 22 mm proud.",
       "Hohles Gehäuse aus vier Wänden von 60 mm um den Registerblock, der die Rückseite füllt; drei Lamellenbalken in der Öffnung; Schatten und Ruß als Blätter, 16 bis 22 mm vorstehend."),
      ("The guard is one turned cone from 510 mm down to 140 mm; the impeller band stands 15 mm proud of it on the fan bone.",
       "Der Korb ist ein gedrehter Kegel von 510 mm auf 140 mm; das Laufradband steht 15 mm vor und sitzt auf dem Ventilatorknochen."),
      ("Back panel and coil are one block; three runners carry the deck.", "Rückwand und Register sind ein Block; drei Kufen tragen das Deck."),
      ("Ground wash, cable, hoops, bearings.", "Bodenlavierung, Kabel, Ringe, Lager.")]),
    (500, s500,
     [("A pale paper block in pencil on an ochre blot, the dark C of the yoke behind and above it, the dark drum of the fan at the back, one soot drop down the front edge.",
       "Ein heller Papierblock in Bleistift auf einem Ockerfleck, das dunkle C der Konsole dahinter und darüber, die dunkle Trommel des Ventilators hinten, ein Rußtropfen an der Vorderkante."),
      ("Yoke painted 110 mm wide instead of 40 mm, so the block ends at 0.77 m under the upper arm; the height stays 0.864 m.",
       "Konsole 110 mm breit gemalt statt 40 mm, daher endet der Block bei 0,77 m unter dem oberen Arm; die Höhe bleibt 0,864 m."),
      ("Casing, coil, louvres and battens are one block; the lower arm ends at the block; only the block carries the pencil.",
       "Gehäuse, Register, Lamellen und Kanthölzer sind ein Block; der untere Arm endet am Block; nur der Block trägt den Bleistift."),
      ("Louvres, stubs and caps, terminal box, cable, rust, all pencil details.", "Lamellen, Stutzen und Kappen, Klemmenkasten, Kabel, Rost, alle Bleistiftdetails.")],
     [("Four masses: pallet, block, yoke of three bars, fan drum on the fan bone; the soot is a sheet 40 mm proud on the right side, the outlet a blue sheet on the front.",
       "Vier Massen: Palette, Block, Konsole aus drei Balken, Ventilatortrommel auf dem Ventilatorknochen; der Ruß ist ein Blatt 40 mm vor der rechten Seite, der Ausblas ein blaues Blatt auf der Front."),
      ("Yoke bars 110 mm square, drum 400 mm across.", "Konsolbalken 110 mm im Quadrat, Trommel 400 mm im Durchmesser."),
      ("The block is solid at this scale; an ochre sheet 46 mm proud marks the shadow edges of the pallet top.", "Der Block ist in diesem Massstab massiv; ein Ockerblatt, 46 mm vorstehend, markiert die Schattenkanten der Palettenoberseite."),
      ("Ground wash, louvres, every small part.", "Bodenlavierung, Lamellen, alle Kleinteile.")]),
]
for scale, artist, drawn, modelled in SHEETS:
    page = Garden(PATH, scale, INK)
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
    print(scale, {view: len(shapes) for view, shapes in page.s.views.items()}, len(page.solids))
