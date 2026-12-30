"""🌬️ Retro: used hall unit heater in its swivel yoke on a Euro pallet, open teal casing with copper-orange coil and cream louvres, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/used-hall-unit-heater.md
"""
import math
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, decisions, turn
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-24"

SLUG, FOLDER = "used-hall-unit-heater", "🧱️components/used-hall-unit-heater"
PAL, UNIT, YOKE, FAN = "pallet", "unit", "bracket", "fan"
WOOD, STEEL, CASE, FINS, BLADE, MOTOR, WIRE, PIPE, CAP, RUST, PLATE, SOOT = "pallet-softwood", "bracket-steel", "hammer-finish", "aluminium-fins", "louvre-aluminium", "motor-paint", "guard-wire", "steel-pipe", "pe-cap", "rust", "plate-aluminium", "soot"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used hall unit heater: an open teal casing with a copper-orange coil, cream louvres of which the loose one is mustard, a mustard wire guard over the black fan, the brown-black yoke with rust in burnt orange, on a pallet of mustard and orange boards.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig des gebrauchten Hallen-Lufterhitzers gezeichnet: ein offenes petrolfarbenes Gehäuse mit kupferorangem Register, cremefarbene Lamellen, von denen die lose senfgelb ist, ein senfgelber Drahtkorb über dem schwarzen Ventilator, die braunschwarze Konsole mit Rost in Gebranntorange, auf einer Palette aus senfgelben und orangen Brettern."}


def order(near, ahead, up):
    """🧭️ Paint order of a part: the side elevation is seen from -z, the front from +x, the plan from above."""
    return (2 - near, ahead, up)


def box(f, id, bone, x0, x1, y0, y1, z0, z1, ink, material, c=0.0, **kw):
    """📦️ A box between two lateral positions whose side outline has corners cut by c."""
    outline = [(x0 + c, y0), (x1 - c, y0), (x1, y0 + c), (x1, y1 - c), (x1 - c, y1), (x0 + c, y1), (x0, y1 - c), (x0, y0 + c)] if c else [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
    f.slab(id, bone, outline, z0, z1, ink, material, order(z0, x1, y1), **kw)


def panel(f, id, x0, x1, cy, half, r, n, ink, material):
    """🕳️ The back panel with its round fan opening: two C halves on the yz plane, one flat per view."""
    for tag, s in (("upper", 1), ("lower", -1)):
        ring = [(cy + s * r * math.sin(math.radians(180 * i / n)), r * math.cos(math.radians(180 * i / n))) for i in range(n + 1)]
        outline = [(cy, -half), (cy + s * half, -half), (cy + s * half, half), (cy, half)] + ring
        lo, hi = sorted((cy, cy + s * half))
        f.plate(f"{id}-{tag}", UNIT, "yz", outline, x0, x1, ink, material)
        f.flat("elevation", f"{id}-{tag}", UNIT, [(x0, lo), (x1, lo), (x1, hi), (x0, hi)], ink, 2.3, role="body")
        f.flat("front", f"{id}-{tag}", UNIT, [(z, y) for y, z in outline], ink, x1, role="body")
        f.flat("plan", f"{id}-{tag}", UNIT, [(x0, -half), (x1, -half), (x1, half), (x0, half)], ink, hi, role="body")


def hoop(f, id, x0, x1, r0, r1, ink, material, cy=.504, n=24):
    """⭕️ A wire ring about the fan axis on the unit: a turned square wire, a bar in side and plan, a ring in front."""
    o = f.loc(UNIT, (0, cy, 0))
    a, b = x0 - f.rest[UNIT]["o"][0], x1 - f.rest[UNIT]["o"][0]
    f.solid(id, "revolve", UNIT, ink, material, "body", {"profile": [[a, r0], [a, r1], [b, r1], [b, r0], [a, r0]], "axis": [1, 0, 0], "origin": [0, o[1], 0], "slender": True})
    f.flat("elevation", id, UNIT, [(x0, cy - r1), (x1, cy - r1), (x1, cy + r1), (x0, cy + r1)], ink, 2 + r1, role="body")
    f.flat("front", id, UNIT, [(r1 * math.cos(2 * math.pi * i / n), cy + r1 * math.sin(2 * math.pi * i / n)) for i in range(n)], ink, x1, role="body")
    f.flat("plan", id, UNIT, [(x0, -r1), (x1, -r1), (x1, r1), (x0, r1)], ink, cy + r1, role="body")


def spoke(f, id, deg, x0, r0, x1, r1, t, ink, material, cy=.504):
    """🕸️ One wire of the dished guard from the ring down to the motor."""
    c, s = math.cos(math.radians(deg)), math.sin(math.radians(deg))
    f.path(id, UNIT, [(x0, cy + r0 * c, r0 * s, t), (x1, cy + r1 * c, r1 * s, t)], ink, material, order(min(r0 * s, r1 * s) - t, x0 + t, cy + max(r0 * c, r1 * c) + t), slender=True)


def blade(f, id, deg, x, r, radii, ink, cy=.504):
    """🍃️ One impeller blade on the fan bone, its long axis on the radius."""
    c, s = math.cos(math.radians(deg)), math.sin(math.radians(deg))
    f.orb(id, FAN, (x, cy + r * c, r * s), radii, ink, MOTOR, order(r * s - radii[2], x + radii[0], cy + r * c + radii[1]), rotation=turn("x", deg), steps=5)


def s50():
    f = Fig(SLUG, FOLDER, 50)
    box(f, "bottom-board-1", PAL, -.4, -.3, 0, .022, -.6, .6, OR, WOOD)
    box(f, "bottom-board-2", PAL, -.0725, .0725, 0, .022, -.6, .6, OR, WOOD)
    box(f, "bottom-board-3", PAL, .3, .4, 0, .022, -.6, .6, OR, WOOD)
    for i, (x0, x1) in enumerate([(-.4, -.3), (-.0725, .0725), (.3, .4)], 1):
        for j, (z0, z1) in enumerate([(-.6, -.455), (-.0725, .0725), (.455, .6)], 1):
            box(f, f"block-{i}-{j}", PAL, x0, x1, .022, .1, z0, z1, MU, WOOD, .008)
    box(f, "stringer-1", PAL, -.4, .4, .1, .122, -.6, -.455, BB, WOOD)
    box(f, "stringer-2", PAL, -.4, .4, .1, .122, -.0725, .0725, BB, WOOD)
    box(f, "stringer-3", PAL, -.4, .4, .1, .122, .455, .6, BB, WOOD)
    box(f, "top-board-1", PAL, -.4, -.255, .122, .144, -.6, .6, MU, WOOD)
    box(f, "top-board-2", PAL, -.21375, -.11375, .122, .144, -.6, .6, OR, WOOD)
    box(f, "top-board-3", PAL, -.0725, .0725, .122, .144, -.6, .6, MU, WOOD)
    box(f, "top-board-4", PAL, .11375, .21375, .122, .144, -.6, .6, OR, WOOD)
    box(f, "top-board-5", PAL, .255, .4, .122, .144, -.6, .6, MU, WOOD)
    box(f, "batten-1", PAL, -.1, .38, .144, .194, -.27, -.19, CR, WOOD, .006, role="detail")
    box(f, "batten-2", PAL, -.1, .38, .144, .194, .19, .27, CR, WOOD, .006, role="detail")

    box(f, "column-plate", YOKE, -.395, -.387, .144, .864, -.06, .06, BB, STEEL)
    box(f, "upright", YOKE, -.387, -.347, .144, .864, -.02, .02, BB, STEEL)
    f.slab("arm-lower", YOKE, [(-.347, .144), (.178, .144), (.178, .172), (-.28, .184), (-.347, .25)], -.02, .02, BB, STEEL, order(-.02, .178, .184))
    f.slab("arm-upper", YOKE, [(-.347, .864), (.178, .864), (.178, .836), (-.28, .824), (-.347, .758)], -.02, .02, BB, STEEL, order(-.02, .178, .864))
    f.stack("pivot-bearing-lower", YOKE, [(.172, .138, .03, .03, 2), (.194, .138, .03, .03, 2)], MU, STEEL, order(-.03, .168, .194))
    f.stack("pivot-bearing-upper", YOKE, [(.814, .138, .03, .03, 2), (.838, .138, .03, .03, 2)], MU, STEEL, order(-.03, .168, .838))
    f.slab("rust-arm-upper-end", YOKE, [(.018, .864), (.178, .864), (.178, .836), (.05, .833), (.03, .845)], -.023, -.02, OR, RUST, order(-.023, .178, .8641), role="detail")
    box(f, "rust-arm-upper-top", YOKE, .03, .178, .862, .864, -.02, .012, OR, RUST, role="detail", d3=False)
    f.slab("rust-upright-head", YOKE, [(-.387, .744), (-.36, .758), (-.347, .75), (-.347, .864), (-.387, .864)], -.023, -.02, OR, RUST, order(-.023, -.347, .864), role="detail")
    f.slab("rust-upright-foot", YOKE, [(-.387, .144), (-.347, .144), (-.347, .29), (-.37, .304), (-.387, .27)], -.023, -.02, OR, RUST, order(-.023, -.347, .304), role="detail")
    f.slab("rust-arm-lower-weld", YOKE, [(-.347, .144), (-.227, .144), (-.24, .17), (-.3, .184), (-.347, .182)], -.0235, -.0205, OR, RUST, order(-.0235, -.227, .184), role="detail")
    box(f, "rust-arm-lower-cut", YOKE, .178, .181, .146, .17, -.018, .018, OR, RUST, role="detail")
    box(f, "rust-arm-upper-cut", YOKE, .178, .181, .838, .862, -.018, .018, OR, RUST, role="detail")
    for i, (y, z) in enumerate([(.204, -.035), (.204, .035), (.804, -.035), (.804, .035)], 1):
        f.orb(f"anchor-hole-{i}", YOKE, (-.395, y, z), (.003, .009, .009), CR, STEEL, order(z - .009, -.392, y + .009), role="detail", steps=5)

    f.slab("casing-bottom", UNIT, [(-.037, .194), (.313, .194), (.313, .224), (-.037, .224)], -.31, .31, TE, CASE, order(-.31, .313, .224))
    f.slab("casing-top", UNIT, [(-.037, .784), (.313, .784), (.313, .806), (.305, .814), (-.029, .814), (-.037, .806)], -.31, .31, TE, CASE, order(-.31, .313, .814))
    box(f, "casing-side-right", UNIT, -.037, .313, .224, .784, -.31, -.28, TE, CASE)
    box(f, "casing-side-left", UNIT, -.037, .313, .224, .784, .28, .31, TE, CASE)
    panel(f, "back-panel", -.037, -.027, .504, .28, .245, 14, TE, CASE)
    f.run("coil", UNIT, [(.133, .504, .27, .27, 14), (.203, .504, .27, .27, 14)], OR, FINS, order(-.27, .203, .774))
    for i, y in enumerate([.279, .369, .459, .549, .639, .729], 1):
        f.slab(f"louvre-blade-{i}", f"louvre-{i}", [(.2575, y - .003), (.2975, y - .006), (.3425, y - .002), (.3425, y + .002), (.2975, y + .006), (.2575, y + .003)], -.2695, .2695, MU if i == 5 else CR, BLADE, order(-.2695, .3425, y + .006), role="detail")
    hoop(f, "guard-ring", -.049, -.037, .243, .255, MU, WIRE)
    hoop(f, "guard-hoop-1", -.079, -.071, .187, .195, MU, WIRE)
    hoop(f, "guard-hoop-2", -.116, -.108, .125, .133, MU, WIRE)
    for i in range(8):
        spoke(f, f"guard-spoke-{i + 1}", 22.5 + 45 * i, -.043, .249, -.146, .074, .004, MU, WIRE)
    f.run("fan-motor", UNIT, [(-.15, .504, .058, .058, 2), (-.14, .504, .07, .07, 2), (-.045, .504, .07, .07, 2)], BB, MOTOR, order(-.07, -.045, .574))
    f.turned("fan-hub", FAN, [(0, 0), (0, .07), (.03, .07), (.045, .042), (.045, 0)], BB, MOTOR, order(-.07, 0, .574))
    for i in range(5):
        blade(f, f"fan-blade-{i + 1}", 72 * i, -.02, .147, (.012, .078, .05), BB)
    f.path("stub-return", UNIT, [(.168, .314, -.37, .017), (.168, .314, -.31, .017)], MU, PIPE, order(-.37, .185, .331))
    f.path("stub-flow", UNIT, [(.168, .694, -.37, .017), (.168, .694, -.31, .017)], MU, PIPE, order(-.37, .185, .711))
    f.path("cap-return", UNIT, [(.168, .314, -.39, .021), (.168, .314, -.386, .024), (.168, .314, -.37, .024)], OR, CAP, order(-.39, .192, .338))
    f.path("cap-flow", UNIT, [(.168, .694, -.39, .021), (.168, .694, -.386, .024), (.168, .694, -.37, .024)], OR, CAP, order(-.39, .192, .718))
    box(f, "terminal-box", UNIT, -.017, .083, .46, .54, -.36, -.31, BB, MOTOR, .008)
    f.path("cut-cable", UNIT, [(.033, .462, -.335, .005), (.037, .39, -.335, .005), (.03, .31, -.335, .005), (.035, .24, -.335, .005)], BB, CAP, order(-.34, .042, .462), slender=True)
    box(f, "type-plate", UNIT, -.017, .083, .63, .69, -.313, -.31, CR, PLATE, .006, role="detail")
    f.slab("soot-side", UNIT, [(.313, .812), (.205, .812), (.232, .765), (.262, .742), (.276, .68), (.298, .655), (.313, .596)], -.313, -.31, BB, SOOT, order(-.313, .3131, .812), role="detail")
    box(f, "soot-top", UNIT, .213, .305, .814, .817, -.3, .3, BB, SOOT, role="detail")
    drawn = decisions(
        ("An open teal box on a pallet of mustard and orange boards: six cream louvres in front of the copper-orange coil, the loose fifth one mustard, a mustard wire guard dished over the black motor at the back, and the brown-black yoke clasping the box from behind with wedge arms, mustard pivot bearings and burnt-orange rust.", "Ein offener petrolfarbener Kasten auf einer Palette aus senfgelben und orangen Brettern: sechs cremefarbene Lamellen vor dem kupferorangen Register, die lose fünfte senfgelb, ein senfgelber Drahtkorb, der sich hinten über den schwarzen Motor wölbt, und die braunschwarze Konsole, die den Kasten von hinten mit Keilarmen, senfgelben Drehlagern und gebranntorangem Rost umgreift."),
        ("Envelope 0.8 x 1.2 x 0.864 m. Casing walls 30 mm; the yoke arms taper inwards from 40 mm at the upright to 28 mm at the tip and have a 66 mm gusset at the weld; pallet blocks have 8 mm cut corners, battens 6 mm; louvres are 12 mm wedges, 85 mm deep.", "Hüllmass 0,8 x 1,2 x 0,864 m. Gehäusewände 30 mm; die Konsolarme verjüngen sich nach innen von 40 mm am Pfosten auf 28 mm an der Spitze und haben an der Schweissnaht eine Knagge von 66 mm; die Palettenklötze haben 8 mm gebrochene Ecken, die Kanthölzer 6 mm; die Lamellen sind 12 mm starke Keile, 85 mm tief."),
        ("The guard is a ring, two hoops instead of three and eight spokes of 8 mm wire; the five blades are black ellipsoids; soot is a black lick on the right side and a strip on the top; rust is six burnt-orange plates on the yoke and one mark on top of the upper arm; the anchor holes are four cream dots; the cut cable sways in four stations.", "Der Korb ist ein Ring, zwei statt drei Reifen und acht Speichen aus 8 mm Draht; die fünf Schaufeln sind schwarze Ellipsoide; der Russ ist eine schwarze Zunge auf der rechten Seite und ein Streifen auf der Decke; der Rost besteht aus sechs gebranntorangen Platten an der Konsole und einer Marke auf dem oberen Arm; die Ankerlöcher sind vier cremefarbene Punkte; das abgeschnittene Kabel schwingt über vier Stationen."),
        ("Hammer-finish texture, screws, sheet folds, coil headers and fins, pallet nails and grain.", "Hammerschlagstruktur, Schrauben, Blechfalze, Sammler und Lamellen des Registers, Palettennägel und Maserung."))
    modelled = decisions(
        ("The same cut-out in the round and hollow: 78 unlit solids; the casing is four walls and a back panel with the round fan opening, so coil, impeller and guard are seen through it.", "Derselbe Scherenschnitt als hohler Körper: 78 unbeleuchtete Volumen; das Gehäuse besteht aus vier Wänden und einer Rückwand mit der runden Ventilatoröffnung, sodass Register, Laufrad und Korb hindurch zu sehen sind."),
        ("Extruded plates for boards, walls and yoke, a boxy loft for the coil, turned square wires for ring and hoops, rods for spokes, stubs and cable, round lofts for motor and bearings, ellipsoids for the blades.", "Extrudierte Platten für Bretter, Wände und Konsole, ein kantiger Loft für das Register, gedrehte Vierkantdrähte für Ring und Reifen, Stäbe für Speichen, Stutzen und Kabel, runde Lofts für Motor und Lager, Ellipsoide für die Schaufeln."),
        ("Soot, rust and type plate are 2 to 3 mm plates on the surface they mark; the rust mark on top of the upper arm is drawn in the plan only, so the height stays 0.864 m.", "Russ, Rost und Typenschild sind 2 bis 3 mm starke Platten auf der Fläche, die sie zeichnen; die Rostmarke auf dem oberen Arm ist nur im Grundriss gezeichnet, damit die Höhe 0,864 m bleibt."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100)
    box(f, "bottom-board-1", PAL, -.4, -.3, 0, .03, -.6, .6, OR, WOOD)
    box(f, "bottom-board-2", PAL, -.0725, .0725, 0, .03, -.6, .6, OR, WOOD)
    box(f, "bottom-board-3", PAL, .3, .4, 0, .03, -.6, .6, OR, WOOD)
    for i, (x0, x1) in enumerate([(-.4, -.3), (-.0725, .0725), (.3, .4)], 1):
        for j, (z0, z1) in enumerate([(-.6, -.455), (-.0725, .0725), (.455, .6)], 1):
            box(f, f"block-{i}-{j}", PAL, x0, x1, .03, .1, z0, z1, MU, WOOD)
    box(f, "deck-board-1", PAL, -.4, -.255, .1, .144, -.6, .6, OR, WOOD)
    box(f, "deck-board-2", PAL, -.214, -.114, .1, .144, -.6, .6, MU, WOOD)
    box(f, "deck-board-3", PAL, -.0725, .0725, .1, .144, -.6, .6, OR, WOOD)
    box(f, "deck-board-4", PAL, .114, .214, .1, .144, -.6, .6, MU, WOOD)
    box(f, "deck-board-5", PAL, .255, .4, .1, .144, -.6, .6, OR, WOOD)
    box(f, "batten-1", PAL, -.1, .38, .144, .194, -.27, -.19, CR, WOOD, role="detail")
    box(f, "batten-2", PAL, -.1, .38, .144, .194, .19, .27, CR, WOOD, role="detail")

    box(f, "upright", YOKE, -.395, -.347, .144, .864, -.03, .03, BB, STEEL)
    f.slab("arm-lower", YOKE, [(-.347, .144), (.178, .144), (.178, .174), (-.27, .184), (-.347, .26)], -.02, .02, BB, STEEL, order(-.02, .178, .184))
    f.slab("arm-upper", YOKE, [(-.347, .864), (.178, .864), (.178, .834), (-.27, .824), (-.347, .748)], -.02, .02, BB, STEEL, order(-.02, .178, .864))
    f.stack("pivot-bearing-lower", YOKE, [(.174, .138, .032, .032, 2), (.194, .138, .032, .032, 2)], MU, STEEL, order(-.032, .17, .194))
    f.stack("pivot-bearing-upper", YOKE, [(.814, .138, .032, .032, 2), (.834, .138, .032, .032, 2)], MU, STEEL, order(-.032, .17, .834))
    f.slab("rust-arm-upper-end", YOKE, [(.0, .864), (.178, .864), (.178, .834), (.04, .831)], -.025, -.02, OR, RUST, order(-.025, .1781, .8641), role="detail")
    f.slab("rust-upright-foot", YOKE, [(-.395, .144), (-.347, .144), (-.347, .3), (-.375, .33), (-.395, .29)], -.035, -.03, OR, RUST, order(-.035, -.347, .33), role="detail")

    box(f, "casing-bottom", UNIT, -.037, .313, .194, .224, -.31, .31, TE, CASE)
    box(f, "casing-top", UNIT, -.037, .313, .784, .814, -.31, .31, TE, CASE)
    box(f, "casing-side-right", UNIT, -.037, .313, .224, .784, -.31, -.28, TE, CASE)
    box(f, "casing-side-left", UNIT, -.037, .313, .224, .784, .28, .31, TE, CASE)
    panel(f, "back-panel", -.037, -.017, .504, .28, .24, 10, TE, CASE)
    f.run("coil", UNIT, [(.133, .504, .27, .27, 14), (.203, .504, .27, .27, 14)], OR, FINS, order(-.27, .203, .774))
    for i, y in enumerate([.279, .369, .459, .549, .639, .729], 1):
        f.slab(f"louvre-blade-{i}", f"louvre-{i}", [(.2575, y - .01), (.3425, y - .006), (.3425, y + .006), (.2575, y + .01)], -.2695, .2695, MU if i == 5 else CR, BLADE, order(-.2695, .3425, y + .01), role="detail")
    hoop(f, "guard-ring", -.057, -.037, .235, .255, MU, WIRE, n=20)
    for i in range(4):
        spoke(f, f"guard-spoke-{i + 1}", 45 + 90 * i, -.047, .245, -.14, .08, .01, MU, WIRE)
    f.run("fan-motor", UNIT, [(-.15, .504, .07, .07, 2), (-.045, .504, .07, .07, 2)], BB, MOTOR, order(-.07, -.045, .574))
    f.turned("fan-hub", FAN, [(0, 0), (0, .07), (.045, .07), (.045, 0)], BB, MOTOR, order(-.07, 0, .574))
    for i in range(5):
        blade(f, f"fan-blade-{i + 1}", 72 * i, -.02, .145, (.015, .08, .055), BB)
    f.path("stub-return", UNIT, [(.168, .314, -.36, .021), (.168, .314, -.31, .021)], MU, PIPE, order(-.36, .189, .335))
    f.path("stub-flow", UNIT, [(.168, .694, -.36, .021), (.168, .694, -.31, .021)], MU, PIPE, order(-.36, .189, .715))
    f.path("cap-return", UNIT, [(.168, .314, -.39, .028), (.168, .314, -.36, .028)], OR, CAP, order(-.39, .196, .342))
    f.path("cap-flow", UNIT, [(.168, .694, -.39, .028), (.168, .694, -.36, .028)], OR, CAP, order(-.39, .196, .722))
    box(f, "terminal-box", UNIT, -.017, .083, .46, .54, -.36, -.31, BB, MOTOR)
    f.path("cut-cable", UNIT, [(.033, .462, -.335, .01), (.038, .35, -.335, .01), (.031, .24, -.335, .01)], BB, CAP, order(-.345, .048, .462), slender=True)
    box(f, "type-plate", UNIT, -.017, .083, .63, .69, -.314, -.31, CR, PLATE, role="detail")
    f.slab("soot-side", UNIT, [(.313, .812), (.2, .812), (.25, .74), (.285, .66), (.313, .59)], -.314, -.31, BB, SOOT, order(-.314, .3131, .812), role="detail")
    drawn = decisions(
        ("Poster cut: the open teal box with six cream louvres, one of them mustard, before the orange coil, the mustard guard ring with four wires over the black motor, the brown-black yoke with mustard bearings, on five deck boards in orange and mustard.", "Plakatschnitt: der offene petrolfarbene Kasten mit sechs cremefarbenen Lamellen, eine davon senfgelb, vor dem orangen Register, der senfgelbe Korbring mit vier Drähten über dem schwarzen Motor, die braunschwarze Konsole mit senfgelben Lagern, auf fünf Deckbrettern in Orange und Senfgelb."),
        ("Envelope 0.8 x 1.2 x 0.864 m. Louvres are 20 mm at the pivot and 12 mm at the tip; guard ring and its wires 20 mm; the cable 20 mm instead of 10 mm; caps 56 mm wide and 30 mm long; bottom boards 30 mm instead of 22 mm, thickened upwards into the blocks; deck boards 44 mm.", "Hüllmass 0,8 x 1,2 x 0,864 m. Die Lamellen sind am Zapfen 20 mm und an der Spitze 12 mm stark; Korbring und Drähte 20 mm; das Kabel 20 mm statt 10 mm; Kappen 56 mm breit und 30 mm lang; Bodenbretter 30 mm statt 22 mm, nach oben in die Klötze verdickt; Deckbretter 44 mm."),
        ("Against 1:50: stringers and top boards are merged into five deck boards of 44 mm; column plate and upright are one upright of 48 x 60 mm; guard hoops dropped and spokes counted down from eight to four; rust counted down from seven to two plates of 180 x 30 mm and 48 x 186 mm; soot only on the side, 113 x 222 mm; all corners square.", "Gegenüber 1:50: Längsbretter und Deckbretter sind zu fünf Deckbrettern von 44 mm verschmolzen; Stützenplatte und Pfosten sind ein Pfosten von 48 x 60 mm; Korbreifen entfallen, Speichen von acht auf vier reduziert; Rost von sieben auf zwei Platten mit 180 x 30 mm und 48 x 186 mm reduziert; Russ nur an der Seite, 113 x 222 mm; alle Ecken rechtwinklig."),
        ("Guard hoops, anchor holes, soot on the top, rust at the weld, the upright head and the cut arm ends, cut corners.", "Korbreifen, Ankerlöcher, Russ auf der Decke, Rost an der Schweissnaht, am Pfostenkopf und an den Armenden, gebrochene Ecken."))
    modelled = decisions(
        ("The poster cut in the round and hollow: 59 unlit solids, the casing four walls and a back panel with the fan opening.", "Der Plakatschnitt als hohler Körper: 59 unbeleuchtete Volumen, das Gehäuse aus vier Wänden und einer Rückwand mit Ventilatoröffnung."),
        ("Extruded plates for boards, walls and yoke, a boxy loft for the coil, a turned square wire for the ring, rods for wires, stubs, caps and cable, ellipsoids for the blades.", "Extrudierte Platten für Bretter, Wände und Konsole, ein kantiger Loft für das Register, ein gedrehter Vierkantdraht für den Ring, Stäbe für Drähte, Stutzen, Kappen und Kabel, Ellipsoide für die Schaufeln."),
        ("Rust, soot and type plate are 4 to 5 mm plates on their surface.", "Rost, Russ und Typenschild sind 4 bis 5 mm starke Platten auf ihrer Fläche."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.1)
    for i, (x0, x1) in enumerate([(-.4, -.3), (-.0725, .0725), (.3, .4)], 1):
        for j, (z0, z1) in enumerate([(-.6, -.455), (-.0725, .0725), (.455, .6)], 1):
            box(f, f"block-{i}-{j}", PAL, x0, x1, 0, .094, z0, z1, OR, WOOD)
    box(f, "deck", PAL, -.4, .4, .094, .144, -.6, .6, MU, WOOD)
    box(f, "batten-1", PAL, -.1, .38, .144, .194, -.27, -.19, CR, WOOD, role="detail")
    box(f, "batten-2", PAL, -.1, .38, .144, .194, .19, .27, CR, WOOD, role="detail")

    box(f, "post", YOKE, -.395, -.345, .144, .864, -.03, .03, BB, STEEL)
    box(f, "arm-lower", YOKE, -.345, .178, .144, .194, -.025, .025, BB, STEEL)
    box(f, "arm-upper", YOKE, -.345, .058, .814, .864, -.025, .025, BB, STEEL)
    box(f, "arm-upper-rust", YOKE, .058, .178, .814, .864, -.025, .025, OR, RUST)

    box(f, "casing-bottom", UNIT, -.037, .313, .194, .244, -.31, .31, TE, CASE)
    box(f, "casing-top", UNIT, -.037, .313, .764, .814, -.31, .31, TE, CASE)
    box(f, "casing-side-right", UNIT, -.037, .313, .244, .764, -.31, -.26, TE, CASE)
    box(f, "casing-side-left", UNIT, -.037, .313, .244, .764, .26, .31, TE, CASE)
    panel(f, "back-panel", -.037, .003, .504, .26, .2, 7, TE, CASE)
    f.run("coil", UNIT, [(.12, .504, .25, .25, 14), (.2, .504, .25, .25, 14)], OR, FINS, order(-.25, .2, .754))
    box(f, "louvre-blade-1", "louvre-1", .2575, .3425, .259, .299, -.255, .255, CR, BLADE, role="detail")
    box(f, "louvre-blade-3", "louvre-3", .2575, .3425, .439, .479, -.255, .255, CR, BLADE, role="detail")
    box(f, "louvre-blade-5", "louvre-5", .2575, .3425, .619, .659, -.255, .255, MU, BLADE, role="detail")
    hoop(f, "guard-ring", -.073, -.037, .219, .255, MU, WIRE, n=14)
    for i in range(4):
        spoke(f, f"guard-spoke-{i + 1}", 45 + 90 * i, -.055, .23, -.13, .09, .018, MU, WIRE)
    f.run("fan-motor", UNIT, [(-.15, .504, .08, .08, 2), (-.037, .504, .08, .08, 2)], BB, MOTOR, order(-.08, -.037, .584))
    f.turned("fan-hub", FAN, [(.048, 0), (.048, .08), (.098, .08), (.098, 0)], BB, MOTOR, order(-.08, .053, .584))
    for i in range(3):
        blade(f, f"fan-blade-{i + 1}", 120 * i, .028, .135, (.025, .07, .06), BB)
    f.path("stub-return", UNIT, [(.168, .314, -.39, .03), (.168, .314, -.31, .03)], OR, PIPE, order(-.39, .198, .344))
    f.path("stub-flow", UNIT, [(.168, .694, -.39, .03), (.168, .694, -.31, .03)], OR, PIPE, order(-.39, .198, .724))
    box(f, "terminal-box", UNIT, -.017, .083, .46, .54, -.38, -.31, BB, MOTOR)
    f.slab("soot-side", UNIT, [(.313, .812), (.19, .812), (.26, .7), (.313, .58)], -.316, -.31, BB, SOOT, order(-.316, .3131, .812), role="detail")
    drawn = decisions(
        ("Three inks and black: an open teal frame with three louvres, two cream and the hanging one mustard, before the orange coil, a mustard guard ring on four wires over the black motor, the black yoke with an orange rusted arm end, on a mustard deck with orange blocks.", "Drei Farben und Schwarz: ein offener petrolfarbener Rahmen mit drei Lamellen, zwei cremefarben und die hängende senfgelb, vor dem orangen Register, ein senfgelber Korbring auf vier Drähten über dem schwarzen Motor, die schwarze Konsole mit orange verrostetem Armende, auf einem senfgelben Deck mit orangen Klötzen."),
        ("Envelope 0.8 x 1.2 x 0.864 m. Casing walls 50 mm instead of 30 mm, thickened inwards; louvres 40 mm; yoke post 50 x 60 mm and arms 50 mm; guard ring and wires 36 mm; stubs 60 mm; the fan opening 400 mm instead of 490 mm; deck 50 mm, blocks 94 mm.", "Hüllmass 0,8 x 1,2 x 0,864 m. Gehäusewände 50 mm statt 30 mm, nach innen verdickt; Lamellen 40 mm; Konsolpfosten 50 x 60 mm und Arme 50 mm; Korbring und Drähte 36 mm; Stutzen 60 mm; die Ventilatoröffnung 400 mm statt 490 mm; Deck 50 mm, Klötze 94 mm."),
        ("Against 1:100: the deck is one slab and the bottom boards are part of the blocks; louvres counted down from six to three, blades from five to three of 140 x 120 mm; stubs and caps are one orange stub; the pivot bearings are part of the arms; rust is the front 120 mm of the upper arm in orange; soot one wedge of 123 x 232 mm.", "Gegenüber 1:100: das Deck ist eine Platte, die Bodenbretter sind Teil der Klötze; Lamellen von sechs auf drei reduziert, Schaufeln von fünf auf drei mit 140 x 120 mm; Stutzen und Kappen sind ein oranger Stutzen; die Drehlager sind Teil der Arme; der Rost ist die vorderen 120 mm des oberen Arms in Orange; der Russ ein Keil von 123 x 232 mm."),
        ("Louvres 2, 4 and 6, cable, type plate, bearings, rust at the upright, arm gussets.", "Lamellen 2, 4 und 6, Kabel, Typenschild, Lager, Rost am Pfosten, Armknaggen."))
    modelled = decisions(
        ("The same figure in the round and hollow: 40 unlit solids; four walls and a back panel with the opening keep the box open, the impeller turns on its own bone behind the guard.", "Dieselbe Figur als hohler Körper: 40 unbeleuchtete Volumen; vier Wände und eine Rückwand mit Öffnung halten den Kasten offen, das Laufrad dreht an seinem eigenen Knochen hinter dem Korb."),
        ("Extruded boxes for pallet, yoke, walls and louvres, a boxy loft for the coil, a turned ring, rods for wires and stubs, ellipsoids for the blades.", "Extrudierte Kästen für Palette, Konsole, Wände und Lamellen, ein kantiger Loft für das Register, ein gedrehter Ring, Stäbe für Drähte und Stutzen, Ellipsoide für die Schaufeln."),
        ("The soot is a 6 mm plate on the right wall.", "Der Russ ist eine 6 mm starke Platte auf der rechten Wand."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.1)
    f.slab("pallet", PAL, [(-.4, 0), (.4, 0), (.4, .144), (-.4, .144)], -.6, .6, OR, WOOD, order(-.6, .4, .144))
    box(f, "post", YOKE, -.4, -.32, .144, .864, -.04, .04, BB, STEEL)
    box(f, "arm-lower", YOKE, -.32, -.037, .144, .224, -.04, .04, BB, STEEL)
    box(f, "arm-upper", YOKE, -.32, .178, .784, .864, -.04, .04, BB, STEEL)
    f.slab("unit-block", UNIT, [(-.037, .144), (.313, .144), (.313, .244), (.213, .244), (.213, .784), (-.037, .784)], -.31, .31, TE, CASE, order(-.31, .213, .784))
    box(f, "outlet-face", UNIT, .213, .313, .244, .784, -.31, .31, MU, BLADE)
    f.run("fan-drum", UNIT, [(-.15, .504, .2, .2, 2), (-.037, .504, .2, .2, 2)], MU, WIRE, order(-.2, -.037, .704))
    drawn = decisions(
        ("A sign: a teal block with a mustard outlet face and a mustard fan drum, held by a black C yoke, on an orange pallet.", "Ein Zeichen: ein petrolfarbener Block mit senfgelber Ausblasfläche und senfgelber Ventilatortrommel, gehalten von einer schwarzen C-Konsole, auf einer orangen Palette."),
        ("Envelope 0.8 x 1.2 x 0.864 m. Yoke post and arms are 80 mm instead of 40 mm, widened inwards and into the block, whose top is lowered to 0.784 m under the upper arm; the outlet face is 100 mm deep; the fan drum 400 mm.", "Hüllmass 0,8 x 1,2 x 0,864 m. Konsolpfosten und Arme sind 80 mm statt 40 mm stark, nach innen und in den Block verbreitert, dessen Oberkante unter dem oberen Arm auf 0,784 m gesenkt ist; die Ausblasfläche ist 100 mm tief; die Ventilatortrommel 400 mm."),
        ("Against 1:200: the pallet is one block; casing, coil and battens are one block; the louvres are one mustard face; guard, motor and impeller are one drum; the lower arm ends at the block.", "Gegenüber 1:200: die Palette ist ein Block; Gehäuse, Register und Kanthölzer sind ein Block; die Lamellen sind eine senfgelbe Fläche; Korb, Motor und Laufrad sind eine Trommel; der untere Arm endet am Block."),
        ("Single louvres, stubs, terminal box, rust, soot, the hollow of the casing.", "Einzelne Lamellen, Stutzen, Klemmenkasten, Rost, Russ, der Hohlraum des Gehäuses."))
    modelled = decisions(
        ("The sign in the round: seven unlit solids.", "Das Zeichen als Körper: sieben unbeleuchtete Volumen."),
        ("Extruded boxes and one round loft for the drum.", "Extrudierte Kästen und ein runder Loft für die Trommel."),
        ("The casing is closed at this scale; the mustard face stands for the open outlet.", "Das Gehäuse ist in diesem Massstab geschlossen; die senfgelbe Fläche steht für den offenen Ausblas."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


if __name__ == "__main__":
    s50()
    s100()
    s200()
    s500()
