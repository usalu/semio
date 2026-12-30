"""🪈️ Retro: used concert flute and piccolo in their two open cases beside a sheet-steel music stand, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/used-flute-and-piccolo.md
"""
import math
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, arc, blob, decisions
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-24"

SLUG, FOLDER = "used-flute-and-piccolo", "🪑️objects/used-flute-and-piccolo"
ST, DE, FC, FL, PC, PL = "stand", "stand-desk", "flute-case", "flute-lid", "picc-case", "picc-lid"
HE, BO, FO, RH, PB, PH = "head", "body", "foot", "rh-keys", "picc-body", "picc-head"
SILVER, WORN, SKIN, PLUSH, STEEL, BARE, NICKEL, RUBBER, PAPER = "silver-plate-tarnished", "plating-worn", "leatherette", "plush-lining", "steel-painted", "steel-bare", "steel-nickel", "rubber", "paper-label"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
HINGE = {"flute": .029, "picc": .023}
CORNER = {FC: (-.55, -.21), PC: (-.50, -.41)}
SEAT = {HE: (.022, -.236), BO: (.022, -.184), FO: (.022, -.236), RH: (.0305, -.1965), PB: (.0166, -.394), PH: (.0166, -.426)}
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used flute and piccolo: a teal desk with a burnt-orange ledge on a tapered tripod, and two open cases in exchanged inks, the flute case burnt orange with teal plush, the piccolo case teal with burnt-orange plush; the joints are mustard lathe work with cream key cups; the lip plates, where the silver is worn through, are burnt orange on the flute and cream on the piccolo.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig der gebrauchten Querflöte mit Piccolo gezeichnet: ein petrolfarbenes Pult mit gebranntoranger Ablage auf einem verjüngten Dreibein und zwei offene Koffer in vertauschten Farben, der Flötenkoffer gebranntorange mit petrolfarbenem Plüsch, der Piccolokoffer petrolfarben mit gebranntorangem Plüsch; die Stücke sind senfgelbe Drechselarbeit mit cremefarbenen Klappendeckeln; die Mundlochplatten, wo das Silber durchgerieben ist, sind an der Flöte gebranntorange und am Piccolo cremefarben."}


def rank(near, ahead, top):
    """🧭️ Paint order of a part: elevation by its near (lowest lateral) face, front by its forward face, plan by its top."""
    return (3 - near, ahead, top)


def on(bone, near, top):
    """🧭️ Paint order of an instrument part from its near side and its top, both from the axis of its joint; the end wall of the case covers it in the front view."""
    y, z = SEAT[bone]
    return (3 - z - near, -.2 + top, y + top)


def box(f, id, bone, u0, u1, w0, w1, v0, v1, ink, material, z, **kw):
    """🧱️ A cuboid in the frame of its bone: along, lateral, normal."""
    f.board(id, bone, [(u0, w0), (u1, w0), (u1, w1), (u0, w1)], v0, v1, ink, material, z, **kw)


def tray(f, pre, length, half, rim, wall, floor, bed, cut, ink, plush):
    """🧳️ The open tray of a case: floor, plush bed, long walls with cut lower corners, two end walls."""
    bone = f"{pre}-case"
    x, z = CORNER[bone]
    box(f, f"{pre}-floor", bone, cut, length - cut, -half + wall, half - wall, 0, floor, ink, SKIN, rank(z - half + wall, x + length - cut, floor))
    box(f, f"{pre}-bed", bone, wall, length - wall, -half + wall, half - wall, floor, bed, plush, PLUSH, rank(z - half + wall, x + length - wall, bed), role="texture")
    for tag, a, b in [("front", -half, -half + wall), ("back", half - wall, half)]:
        f.slab(f"{pre}-wall-{tag}", bone, [(0, cut), (cut, 0), (length - cut, 0), (length, cut), (length, rim), (0, rim)], z + a, z + b, ink, SKIN, rank(z + a, x + length, rim), world=False)
    for tag, a, b in [("left", 0, wall), ("right", length - wall, length)]:
        box(f, f"{pre}-wall-{tag}", bone, a, b, -half + wall, half - wall, cut, rim, ink, SKIN, rank(z - half + wall, x + b, (cut + rim) / 2))


def lid(f, pre, length, width, height, wall, roof, lining, near, top, ink, plush):
    """🚪️ The open lid of a case: roof, plush lining and four rims, hollow towards the tray."""
    bone = f"{pre}-lid"
    x = CORNER[f"{pre}-case"][0]
    f.board(f"{pre}-roof", bone, [(0, -width + .008), (.008, -width), (length - .008, -width), (length, -width + .008), (length, 0), (0, 0)], roof, height, ink, SKIN, (near, x + length - .002, top - .004))
    box(f, f"{pre}-lining", bone, wall, length - wall, -width + wall, -wall, lining, roof, plush, PLUSH, (near + .01, x + length - wall, top - .008), role="texture")
    box(f, f"{pre}-rim-top", bone, 0, length, -width, -width + wall, 0, roof, ink, SKIN, (near + .03, x + length - .001, top))
    box(f, f"{pre}-rim-hinge", bone, 0, length, -wall, 0, 0, roof, ink, SKIN, (near + .03, x + length - .001, HINGE[pre] + wall))
    for tag, a, b in [("left", 0, wall), ("right", length - wall, length)]:
        box(f, f"{pre}-rim-{tag}", bone, a, b, -width + wall, -wall, 0, roof, ink, SKIN, (near + .03, x + b, top - .005))


def pipe(f, id, bone, outer, bore):
    """🏺️ A hollow turned joint: outer half profile and the bore back to the start; the drawing takes the outer one."""
    r = max(r for _, r in outer)
    f.turned(id, bone, [(outer[0][0], 0)] + outer + [(outer[-1][0], 0)], MU, SILVER, on(bone, -r, r), d3=False)
    f.turned(id, bone, outer + bore, MU, SILVER, 0, views=())


def bead(f, id, bone, profile, ink, material):
    """💍️ A solid turned ring, crown or barrel painted over its joint."""
    r = max(r for _, r in profile) + .0003
    f.turned(id, bone, [(profile[0][0], 0)] + profile + [(profile[-1][0], 0)], ink, material, on(bone, -r, r))


def ring(f, id, bone, u0, u1, r_in, r_out, ink, material):
    """⭕️ A hollow socket ring with a rounded shoulder round the open end of a joint."""
    k = (u1 - u0) * .2
    outer = [(u0, r_out - .0012), (u0 + k, r_out), (u1 - k, r_out), (u1, r_out - .0012)]
    f.turned(id, bone, [(u0, 0)] + outer + [(u1, 0)], ink, material, on(bone, -r_out, r_out + .0003), d3=False)
    f.turned(id, bone, outer + [(u1, r_in), (u0, r_in)], ink, material, 0, views=())


def cup(f, id, bone, u, w, r, rod, v0, v1, h=.0024, n=12):
    """🍭️ A key cup with its arm to the rod: one lollipop plate."""
    b = math.degrees(math.asin(h / r))
    f.board(id, bone, arc(u, w, r, r, -90 + b, 270 - b, n) + [(u - h, rod), (u + h, rod)], v0, v1, CR, SILVER, on(bone, w - r, v1))


def oval(f, id, bone, u, w, a, b, v0, v1, ink, material, n=18):
    """🥚️ A flat oval on the key side: lip plate, embouchure hole, touch."""
    f.board(id, bone, arc(u, w, a, b, n=n), v0, v1, ink, material, on(bone, w - b, v1))


def patch(f, id, bone, points, v0, v1, n=3):
    """🟠️ A tarnished patch as a flat pebble on the tube."""
    f.board(id, bone, blob(points, n), v0, v1, OR, SILVER, on(bone, min(w for _, w in points), v1), role="texture")


def s50():
    f = Fig(SLUG, FOLDER, 50, pen=.13)
    f.turned("stand-lower-tube", ST, [(.098, 0), (.098, .0085), (.106, .0120), (.300, .0118), (.720, .0095), (.720, 0)], TE, STEEL, rank(.198, .312, .72))
    f.turned("stand-upper-tube", ST, [(.715, 0), (.715, .0080), (1.150, .0060), (1.150, 0)], BB, STEEL, rank(.202, .308, 1.15))
    f.turned("stand-hub", ST, [(.272, 0), (.272, .0125), (.284, .0185), (.302, .0210), (.314, .0180), (.324, .0125), (.324, 0)], MU, STEEL, rank(.189, .321, .324))
    f.turned("stand-collar", ST, [(.126, 0), (.126, .0125), (.134, .0170), (.146, .0170), (.154, .0125), (.154, 0)], MU, STEEL, rank(.193, .317, .154))
    f.turned("stand-clamp", ST, [(.690, 0), (.690, .0115), (.700, .0165), (.722, .0165), (.738, .0090), (.738, 0)], OR, STEEL, rank(.1935, .3165, .738))
    f.slab("stand-wing-screw", ST, [(.313, .711), (.319, .711), (.329, .700), (.336, .702), (.336, .728), (.329, .730), (.319, .719), (.313, .719)], .205, .215, MU, NICKEL, rank(.193, .336, .73))
    for i, (x0, z0, x1, z1, xm, zm, xf, zf, near) in enumerate([
            (.312, .210, .543, .210, .441, .210, .5475, .210, .201),
            (.294, .2204, .1785, .4205, .2295, .3321, .1762, .4245, .211),
            (.294, .1996, .1785, -.0005, .2295, .0879, .1762, -.0045, -.007)]):
        f.path(f"stand-leg-{i + 1}", ST, [(x0, .299, z0, .0092), (x1, .014, z1, .0060)], BB, STEEL, rank(near, x1, .30))
        f.path(f"stand-strut-{i + 1}", ST, [(.300, .140, .210, .0052), (xm, .139, zm, .0038)], BB, STEEL, rank(near + .003, xm - .001, .143))
        f.stack(f"stand-foot-{i + 1}", ST, [(0, xf, .0115, .0115, 3), (.011, xf, .0105, .0105, 3), (.027, xf - (xf - .3) * .025, .0075, .0075, 2)], OR, RUBBER, rank(near - .001, xf + .011, .0275), zc=zf)
    for i, (u0, u1, u2, u3, side) in enumerate([(.332, .346, .366, .384, -.0032), (.512, .534, .572, .594, -.0036), (.640, .650, .662, .672, .0030)]):
        f.limb(f"stand-chip-{i + 1}", ST, [(u0, -.0026, .0020, .0020, 2, side), (u1, -.0032, .0082, .0082, 2, side), (u2, -.0032, .0076, .0076, 2, side), (u3, -.0026, .0016, .0016, 2, side)], OR, BARE, rank(.1975, .3126, .3))
    f.slab("desk-block", DE, [(-.026, -.016), (.020, -.020), (.026, -.002), (-.020, -.002)], .196, .224, MU, STEEL, rank(.196, .325, 1.18), world=False)
    f.board("desk-sheet", DE, [(-.099, -.2084), (.196, -.240), (.212, -.234), (.220, -.218), (.220, .218), (.212, .234), (.196, .240), (-.099, .2084)], -.002, .008, TE, STEEL, rank(-.030, .300, 1.369))
    f.board("desk-hem", DE, [(-.112, -.207), (-.099, -.2084), (-.099, .2084), (-.112, .207)], -.002, .008, TE, STEEL, rank(-.030, .268, 1.068))
    f.board("desk-ledge", DE, [(-.123, -.206), (-.112, -.206), (-.112, .206), (-.123, .206)], -.002, .042, OR, STEEL, rank(.004, .250, 1.066))
    f.board("desk-lip", DE, [(-.123, -.206), (-.099, -.200), (-.099, .200), (-.123, .206)], .042, .053, MU, STEEL, rank(.0041, .215, 1.075))
    for i, (u, w) in enumerate([(.016, .198), (.136, .211)]):
        f.board(f"desk-bead-{i + 1}", DE, [(u, -w), (u + .010, -w), (u + .010, w), (u, w)], -.0055, -.002, MU, STEEL, rank(0, .318 + i * .04, 1.17 + u * .94))
    f.board("desk-wear", DE, blob([(.156, .150), (.190, .138), (.210, .168), (.203, .212), (.172, .222), (.152, .190)], 4), -.0048, -.002, OR, STEEL, rank(.347, .37, 1.35), role="texture")

    tray(f, "flute", .400, .055, .030, .006, .006, .012, .008, OR, TE)
    for i, u in enumerate([.083, .288]):
        f.slab(f"flute-latch-{i + 1}", FC, [(u + .003, .010), (u + .026, .010), (u + .031, .030), (u - .002, .030)], -.271, -.265, MU, NICKEL, rank(-.271, u - .519, .0301), world=False)
        box(f, f"flute-hinge-{i + 1}", FC, u, u + .029, .055, .0585, .018, .030, MU, NICKEL, rank(-.155, u - .521, .0242))
    f.path("flute-handle", FC, [(-.390, .015, -.264, .0045), (-.383, .015, -.279, .0055), (-.367, .015, -.287, .0065), (-.333, .015, -.287, .0065), (-.317, .015, -.279, .0055), (-.310, .015, -.264, .0045)], BB, SKIN, rank(-.2935, -.31, .0215))
    f.slab("flute-scuff-1", FC, [(.0005, .0085), (.0085, .0005), (.036, .0005), (.028, .006), (.014, .009), (.010, .018), (.0005, .021)], -.2662, -.265, CR, SKIN, rank(-.2662, -.51, .02), world=False, role="texture")
    f.slab("flute-scuff-2", FC, [(.372, .0005), (.3915, .0005), (.3995, .0085), (.3995, .017), (.391, .014), (.384, .006)], -.2662, -.265, CR, SKIN, rank(-.2662, -.151, .017), world=False, role="texture")
    lid(f, "flute", .400, .110, .020, .006, .014, .0115, 3.10, .138, OR, TE)
    f.board("flute-label", FL, [(.146, -.088), (.256, -.088), (.256, -.036), (.250, -.030), (.146, -.030)], .0098, .0115, CR, PAPER, (3.12, -.3, .1305), role="texture")
    box(f, "flute-label-number", FL, .164, .232, -.070, -.058, .0086, .0098, BB, PAPER, (3.125, -.32, .1306), role="texture")

    tray(f, "picc", .200, .0375, .024, .005, .005, .010, .007, TE, OR)
    f.slab("picc-latch", PC, [(.088, .007), (.113, .007), (.117, .024), (.084, .024)], -.4515, -.4475, MU, NICKEL, rank(-.4515, -.383, .0241), world=False)
    box(f, "picc-hinge", PC, .086, .115, .0375, .0405, .014, .024, MU, NICKEL, rank(-.3725, -.385, .0192))
    f.slab("picc-scuff-1", PC, [(.0005, .0075), (.0075, .0005), (.028, .0005), (.018, .006), (.008, .015), (.0005, .016)], -.4486, -.4475, CR, SKIN, rank(-.4486, -.472, .016), world=False, role="texture")
    f.slab("picc-scuff-2", PC, [(.178, .0005), (.1925, .0005), (.1995, .0075), (.1995, .014), (.191, .009)], -.4486, -.4475, CR, SKIN, rank(-.4486, -.301, .014), world=False, role="texture")
    lid(f, "picc", .200, .075, .016, .005, .011, .0088, 3.317, .098, TE, OR)

    pipe(f, "head-tube", HE, [(-.025, .0094), (0, .0094), (0, .0106), (.008, .0106), (.014, .0098), (.110, .0098), (.180, .0088)], [(.180, .0080), (-.025, .0086)])
    bead(f, "head-crown", HE, [(.172, .0088), (.177, .0112), (.187, .0112), (.195, .0070)], MU, SILVER)
    oval(f, "head-lip-plate", HE, .143, 0, .0270, .0150, .0080, .0148, OR, WORN)
    oval(f, "head-embouchure", HE, .144, 0, .0085, .0062, .0148, .0158, BB, WORN, 14)
    patch(f, "head-tarnish", HE, [(.022, -.004), (.050, -.0065), (.085, -.004), (.102, .002), (.070, .0065), (.036, .005)], .006, .0108)
    pipe(f, "body-tube", BO, [(-.012, .0094), (0, .0094), (0, .0104), (.010, .0098), (.306, .0098), (.306, .0110), (.338, .0110)], [(.338, .0097), (.310, .0097), (.310, .0088), (-.012, .0088)])
    ring(f, "body-barrel", BO, .304, .338, .0105, .0126, OR, SILVER)
    for name, u, w, r in [("fs", .119, 0, .0100), ("g2", .172, .002, .0098), ("g1", .196, 0, .0098), ("a", .220, 0, .0098), ("b", .244, 0, .0092), ("c", .271, 0, .0076)]:
        cup(f, f"body-cup-{name}", BO, u, w, r, -.0150, .0092, .0164)
    f.board("body-trill-key", BO, blob([(.130, -.009), (.136, -.0010), (.146, -.004), (.156, .0000), (.158, -.009), (.144, -.012)], 3), .0092, .0152, CR, SILVER, on(BO, -.012, .0152))
    f.limb("body-rod", BO, [(.108, .0085, .0024, .0024, 2, -.0136), (.288, .0085, .0024, .0024, 2, -.0136)], MU, SILVER, on(BO, -.0160, .0110))
    oval(f, "body-thumb-key", BO, .250, 0, .0100, .0080, -.0155, -.0092, CR, SILVER, 14)
    f.board("body-g-sharp-lever", BO, [(.148, .0085), (.188, .0085), (.184, .0170), (.160, .0170)], .0020, .0068, CR, SILVER, on(BO, .0085, .0068))
    patch(f, "body-tarnish-1", BO, [(.288, -.004), (.298, -.0066), (.3035, .001), (.293, .006)], .006, .0108)
    patch(f, "body-tarnish-2", BO, [(.003, -.006), (.022, -.005), (.030, .003), (.012, .0066)], .006, .0108)
    for name, w in [("f", -.064), ("e", -.039), ("d", -.014)]:
        b = math.degrees(math.asin(.24))
        f.board(f"rh-cup-{name}", RH, arc(.0125, w, .0100, .0100, 180 + b, 540 - b, 12) + [(-.0020, w + .0024), (-.0020, w - .0024)], .0032, .0104, CR, SILVER, on(RH, .0025, .0104))
    f.path("rh-rod", RH, [(-.504, .0305, -.1970, .0026), (-.422, .0305, -.1970, .0026)], MU, SILVER, on(RH, -.0030, .0026))
    pipe(f, "foot-tube", FO, [(0, .0106), (.006, .0106), (.010, .0098), (.121, .0098), (.121, .0110), (.137, .0110)], [(.137, .0097), (.121, .0097), (.121, .0088), (0, .0088)])
    ring(f, "foot-socket", FO, .120, .137, .0105, .0122, OR, SILVER)
    for name, u, w, r in [("e-flat", .094, .003, .0098), ("c-sharp", .063, 0, .0106), ("c", .034, 0, .0106)]:
        cup(f, f"foot-cup-{name}", FO, u, w, r, -.0150, .0092, .0164)
    f.limb("foot-rod", FO, [(.014, .0085, .0024, .0024, 2, -.0136), (.114, .0085, .0024, .0024, 2, -.0136)], MU, SILVER, on(FO, -.0160, .0110))
    f.board("foot-touches", FO, blob([(.101, .008), (.112, .006), (.119, .010), (.117, .0185), (.104, .0180)], 3), .0040, .0125, CR, SILVER, on(FO, .006, .0125))
    patch(f, "foot-tarnish", FO, [(.003, -.005), (.014, -.0066), (.021, .002), (.010, .006)], .006, .0110)

    pipe(f, "picc-body-tube", PB, [(.001, .0056), (.158, .0064), (.160, .0072), (.185, .0072)], [(.185, .0061), (.166, .0061), (.162, .0050), (.001, .0040)])
    ring(f, "picc-socket", PB, .160, .185, .0068, .0082, BB, SILVER)
    for i, u in enumerate([.038, .055, .072, .098, .115, .132]):
        cup(f, f"picc-cup-{i + 1}", PB, u, 0, .0062, -.0092, .0048, .0096, .0018, 10)
    f.limb("picc-rod", PB, [(.030, .0050, .0018, .0018, 2, -.0084), (.142, .0050, .0018, .0018, 2, -.0084)], MU, SILVER, on(PB, -.0102, .0068))
    f.board("picc-touch", PB, [(.010, .0040), (.028, .0040), (.025, .0112), (.013, .0112)], .0020, .0076, CR, SILVER, on(PB, .0040, .0076))
    pipe(f, "picc-head-tube", PH, [(-.015, .0060), (0, .0060), (0, .0070), (.120, .0064)], [(.120, .0054), (-.015, .0052)])
    bead(f, "picc-crown", PH, [(.115, .0064), (.119, .0080), (.129, .0080), (.135, .0052)], MU, SILVER)
    oval(f, "picc-lip-plate", PH, .096, 0, .0145, .0092, .0052, .0102, CR, WORN, 14)
    oval(f, "picc-embouchure", PH, .097, 0, .0056, .0044, .0102, .0110, BB, WORN, 10)
    patch(f, "picc-tarnish", PH, [(.010, -.003), (.036, -.0042), (.058, .001), (.030, .0042)], .004, .0078)
    n = len(f.body)
    drawn = decisions(
        ("A tall thin sign and two small treasure boxes, 27 mm high on paper: the teal desk with its burnt-orange ledge leans back on a brown-black and teal mast that tapers up from an orange-footed tripod; on the floor the flute case is burnt orange with teal plush, the piccolo case teal with burnt-orange plush. In them lie the mustard joints with rows of cream lollipop keys an orange lip plate on the flute and a cream one on the piccolo.", "Ein hohes dünnes Schild und zwei kleine Schatzkisten, 27 mm hoch auf dem Papier: Das petrolfarbene Pult mit gebranntoranger Ablage lehnt auf einem braunschwarz-petrolfarbenen Mast, der sich aus einem Dreibein mit orangen Füssen verjüngt; auf dem Boden steht der Flötenkoffer in Gebranntorange mit petrolfarbenem Plüsch und der Piccolokoffer in Petrol mit gebranntorangem Plüsch. Darin liegen die senfgelben Stücke mit Reihen cremefarbener Lutscherklappen einer orangen Mundlochplatte an der Flöte und einer cremefarbenen am Piccolo."),
        ("Envelope 1.109 x 1.369 x 0.901 m. The desk is a trapezoid 480 mm wide at the top and 412 mm at the ledge with cut corners, 10 mm thick instead of 1 mm, thickened to its back. Lower tube 24 to 19 mm, upper tube 16 to 12 mm, legs 18 mm at the hub and 12 mm at the foot (true 12 mm). Case walls 6 and 5 mm. Cups 15 to 21 mm across (true 13 to 19 mm), rods 5 mm (true 3 mm), lip plate 54 x 30 mm (true 48 x 27 mm); pen 0.13 mm.", "Hüllmass 1,109 x 1,369 x 0,901 m. Das Pult ist ein Trapez, oben 480 mm und an der Ablage 412 mm breit, mit geschnittenen Ecken und 10 mm stark statt 1 mm, nach hinten verstärkt. Unteres Rohr 24 bis 19 mm, oberes Rohr 16 bis 12 mm, Beine 18 mm an der Nabe und 12 mm am Fuss (wahr 12 mm). Kofferwände 6 und 5 mm. Klappendeckel 15 bis 21 mm breit (wahr 13 bis 19 mm), Stangen 5 mm (wahr 3 mm), Mundlochplatte 54 x 30 mm (wahr 48 x 27 mm); Stift 0,13 mm."),
        ("Each cup and its arm are one plate, the two trill keys one kidney. Silver is mustard, because cream tubes would vanish on the paper when the flute is played; cream stays for cups and touches; the socket rings are orange on the flute and brown-black on the piccolo, so that the joined tube never looks broken and the piccolo on the ledge never borrows a tab from the teal desk. Traces kept: orange tarnish on head, middle, foot and piccolo head, the lip plate of the flute worn to orange, that of the piccolo to pale nickel silver, three rust almonds on the mast, an orange worn patch on the back of the desk, scuffed case corners, the yellowed label with a dark number bar.", "Jeder Deckel und sein Arm sind eine Platte, die zwei Trillerklappen eine Niere. Silber ist senfgelb, weil cremefarbene Rohre beim Spielen auf dem Papier verschwänden; Creme bleibt für Deckel und Drücker; die Hülsenringe sind an der Flöte orange und am Piccolo braunschwarz, damit das zusammengesetzte Rohr nie zerbrochen wirkt und das Piccolo auf der Ablage keine Lasche vom petrolfarbenen Pult leiht. Behaltene Spuren: oranger Anlauf auf Kopf, Mittelstück, Fuss und Piccolokopf, die Mundlochplatte der Flöte orange, die des Piccolos bis aufs helle Neusilber durchgerieben, drei Rostmandeln am Mast, eine orange blanke Stelle hinten am Pult, abgestossene Kofferecken, das vergilbte Etikett mit dunklem Nummernbalken."),
        ("Posts of the key rods, chimneys under the open keys, second latch and hinge detail, springs, pads and seams.", "Säulchen der Klappenstangen, Kamine unter den offenen Klappen, Einzelheiten von Schlössern und Scharnieren, Federn, Polster und Nähte."))
    modelled = decisions(
        (f"The same cut-out in the round: {n} unlit solids, one per drawn part, on the stand, the tilting desk, both cases and lids, the five joints and the moving right-hand keys.", f"Derselbe Scherenschnitt als Körper: {n} unbeleuchtete Volumen, eines je gezeichnetem Teil, an Ständer, neigbarem Pult, beiden Koffern und Deckeln, den fünf Stücken und den beweglichen Klappen der rechten Hand."),
        ("Trays and lids are hollow boxes with a floor, a plush bed and four walls; all five joints are hollow lathe work with a bore of 17.6 mm in the flute and 8 to 12 mm in the piccolo.", "Wannen und Deckel sind hohle Kästen mit Boden, Plüschbett und vier Wänden; alle fünf Stücke sind hohle Drechselarbeit mit einer Bohrung von 17,6 mm in der Flöte und 8 bis 12 mm im Piccolo."),
        ("Cups, touches and lip plates are extruded plates 5 to 7 mm thick; hub, collar, clamp and crowns are turned beads; worn spots, label and scuffs are plates 1 to 3 mm proud.", "Deckel, Drücker und Mundlochplatten sind extrudierte Platten von 5 bis 7 mm Stärke; Nabe, Muffe, Klemme und Kronen sind gedrechselte Wülste; blanke Stellen, Etikett und Schürfungen sind Platten, die 1 bis 3 mm vorstehen."),
        ("The lowest 13 mm of the desk sheet are a hem of their own behind the ledge: it lies lower than the piccolo put down there, so the piccolo is painted over it in plan. The parts omitted from the drawing have no solid.", "Die untersten 13 mm des Pultblechs sind ein eigener Saum hinter der Ablage: Er liegt tiefer als das dort abgelegte Piccolo, das im Grundriss darum über ihm gemalt wird. Die in der Zeichnung weggelassenen Teile haben kein Volumen."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100, pen=.13)
    f.turned("stand-lower-tube", ST, [(.098, 0), (.098, .0130), (.300, .0140), (.720, .0115), (.720, 0)], TE, STEEL, rank(.196, .314, .72))
    f.turned("stand-upper-tube", ST, [(.715, 0), (.715, .0110), (1.142, .0095), (1.142, 0)], BB, STEEL, rank(.199, .311, 1.142))
    f.turned("stand-hub", ST, [(.268, 0), (.268, .0160), (.284, .0240), (.308, .0240), (.326, .0160), (.326, 0)], MU, STEEL, rank(.186, .324, .326))
    f.turned("stand-clamp", ST, [(.688, 0), (.688, .0140), (.698, .0205), (.722, .0205), (.742, .0130), (.742, 0)], OR, STEEL, rank(.1895, .3205, .742))
    for i, (x0, z0, x1, z1, xf, zf, near) in enumerate([(.313, .210, .539, .210, .543, .210, .199), (.2935, .2213, .1805, .4170, .1785, .4205, .211), (.2935, .1987, .1805, .0030, .1785, -.0005, -.009)]):
        f.path(f"stand-leg-{i + 1}", ST, [(x0, .297, z0, .0120), (x1, .018, z1, .0100)], BB, STEEL, rank(near, x1, .30))
        f.stack(f"stand-foot-{i + 1}", ST, [(0, xf, .016, .016, 3), (.030, xf - (xf - .3) * .02, .0135, .0135, 3)], OR, RUBBER, rank(near - .001, xf + .016, .0305), zc=zf)
    f.limb("stand-chip", ST, [(.500, -.004, .003, .003, 2, -.004), (.530, -.0050, .0112, .0112, 2, -.0050), (.572, -.0048, .0106, .0106, 2, -.0048), (.602, -.004, .003, .003, 2, -.004)], OR, BARE, rank(.1955, .3145, .3), role="texture")
    f.board("desk-sheet", DE, [(-.094, -.2127), (.192, -.240), (.220, -.214), (.220, .214), (.192, .240), (-.094, .2127)], -.010, .008, TE, STEEL, rank(-.030, .300, 1.369))
    f.board("desk-hem", DE, [(-.112, -.211), (-.094, -.2127), (-.094, .2127), (-.112, .211)], -.010, .008, TE, STEEL, rank(-.030, .277, 1.071))
    f.board("desk-ledge", DE, [(-.132, -.210), (-.112, -.210), (-.112, .210), (-.132, .210)], -.010, .044, OR, STEEL, rank(0, .250, 1.066))
    f.board("desk-bead", DE, [(.030, -.196), (.052, -.196), (.052, .196), (.030, .196)], -.0145, -.010, MU, STEEL, rank(.014, .322, 1.19), role="texture")
    f.board("desk-wear", DE, blob([(.132, .136), (.180, .124), (.204, .160), (.196, .212), (.150, .218), (.124, .182)], 3), -.0130, -.010, OR, STEEL, rank(.334, .372, 1.35), role="texture")

    tray(f, "flute", .400, .055, .030, .008, .006, .012, .010, OR, TE)
    for i, u in enumerate([.080, .286]):
        f.slab(f"flute-latch-{i + 1}", FC, [(u, .006), (u + .034, .006), (u + .034, .030), (u, .030)], -.271, -.265, MU, NICKEL, rank(-.271, u - .516, .0301), world=False)
    f.path("flute-handle", FC, [(-.394, .015, -.262, .0070), (-.376, .015, -.283, .0090), (-.324, .015, -.283, .0090), (-.306, .015, -.262, .0070)], BB, SKIN, rank(-.292, -.306, .024))
    f.slab("flute-scuff", FC, [(.0006, .0104), (.0104, .0006), (.046, .0006), (.034, .010), (.016, .014), (.012, .026), (.0006, .028)], -.2670, -.265, CR, SKIN, rank(-.267, -.504, .028), world=False, role="texture")
    lid(f, "flute", .400, .110, .020, .008, .012, .009, 3.10, .138, OR, TE)
    box(f, "flute-label", FL, .138, .262, -.092, -.030, .0065, .009, CR, PAPER, (3.12, -.29, .1305), role="texture")
    tray(f, "picc", .200, .0375, .024, .007, .005, .010, .008, TE, OR)
    f.slab("picc-latch", PC, [(.080, .004), (.114, .004), (.114, .024), (.080, .024)], -.4515, -.4475, MU, NICKEL, rank(-.4515, -.386, .0241), world=False)
    lid(f, "picc", .200, .075, .016, .007, .009, .007, 3.317, .098, TE, OR)

    pipe(f, "head-tube", HE, [(-.025, .0094), (0, .0108), (.110, .0104), (.182, .0096), (.182, .0118), (.195, .0100)], [(.195, .0010), (.170, .0010), (.170, .0080), (-.025, .0084)])
    oval(f, "head-lip-plate", HE, .143, 0, .0310, .0170, .0080, .0156, OR, WORN, 16)
    patch(f, "head-tarnish", HE, [(.012, -.006), (.056, -.0078), (.092, .002), (.040, .0078)], .006, .0122, 4)
    pipe(f, "body-tube", BO, [(-.012, .0094), (0, .0106), (.300, .0104), (.300, .0110), (.338, .0110)], [(.338, .0088), (-.012, .0086)])
    ring(f, "body-barrel", BO, .302, .338, .0105, .0134, OR, SILVER)
    for i, u in enumerate([.052, .088, .150, .188, .226, .264]):
        oval(f, f"body-cup-{i + 1}", BO, u, 0, .0140, .0125, .0090, .0170, CR, SILVER, 14)
    f.limb("body-rod", BO, [(.034, .0080, .0034, .0034, 3, -.0136), (.281, .0080, .0034, .0034, 3, -.0136)], MU, SILVER, on(BO, -.0170, .0115), role="texture")
    pipe(f, "foot-tube", FO, [(0, .0108), (.118, .0104), (.118, .0124), (.137, .0124)], [(.137, .0088), (0, .0088)])
    for i, u in enumerate([.036, .080]):
        oval(f, f"foot-cup-{i + 1}", FO, u, 0, .0145, .0130, .0090, .0170, CR, SILVER, 14)

    f.turned("picc-body-tube", PB, [(.002, 0), (.002, .0062), (.158, .0070), (.160, .0082), (.185, .0082), (.185, 0)], MU, SILVER, on(PB, -.0082, .0082))
    for i, u in enumerate([.046, .086, .126]):
        oval(f, f"picc-cup-{i + 1}", PB, u, 0, .0125, .0082, .0048, .0104, CR, SILVER, 12)
    f.turned("picc-head-tube", PH, [(-.015, 0), (-.015, .0060), (0, .0074), (.120, .0070), (.122, .0084), (.135, .0070), (.135, 0)], MU, SILVER, on(PH, -.0084, .0084))
    oval(f, "picc-lip-plate", PH, .094, 0, .0185, .0100, .0050, .0110, CR, WORN, 12)
    n = len(f.body)
    drawn = decisions(
        ("The poster, 14 mm high: teal desk, orange ledge and orange feet on a tapered mast with a mustard hub; at its side the orange box with a teal bed and the teal box with an orange bed, each holding mustard bars with cream dots.", "Das Plakat, 14 mm hoch: petrolfarbenes Pult, orange Ablage und orange Füsse an einem verjüngten Mast mit senfgelber Nabe; daneben die orange Kiste mit petrolfarbenem Bett und die petrolfarbene mit orangem Bett, darin senfgelbe Stäbe mit cremefarbenen Punkten."),
        ("Envelope kept. Thickened towards the inside: lower tube 28 to 23 mm (true 19 mm), upper tube 22 to 19 mm (true 13 mm), legs 24 to 20 mm (true 12 mm), feet 32 mm, desk 18 mm instead of 1 mm, ledge 20 mm thick and moved under the lower edge of the sheet; case walls 8 and 7 mm (true 4 and 3 mm); flute 21 mm (true 20 mm), piccolo 13 to 16 mm (true 10 to 14 mm); cups 28 x 25 mm and 25 x 16 mm, lip plates 62 x 34 mm and 37 x 20 mm; pen 0.13 mm.", "Hüllmass gehalten. Nach innen verstärkt: unteres Rohr 28 bis 23 mm (wahr 19 mm), oberes Rohr 22 bis 19 mm (wahr 13 mm), Beine 24 bis 20 mm (wahr 12 mm), Füsse 32 mm, Pult 18 mm statt 1 mm, Ablage 20 mm stark und unter die Unterkante des Blechs gerückt; Kofferwände 8 und 7 mm (wahr 4 und 3 mm); Flöte 21 mm (wahr 20 mm), Piccolo 13 bis 16 mm (wahr 10 bis 14 mm); Deckel 28 x 25 mm und 25 x 16 mm, Mundlochplatten 62 x 34 mm und 37 x 20 mm; Stift 0,13 mm."),
        ("Merged against 1:50: ledge and lip, crowns and sockets into the tubes except the orange barrel, the right-hand keys onto the middle joint. Counted down: keys of the middle joint ten to six, foot three to two, piccolo six to three, desk beads two to one, rust three to one, scuffs four to one. Traces kept: rust almond, worn desk patch, tarnish on the head, worn lip plates, scuffed corner, label.", "Gegenüber 1:50 vereint: Ablage und Lippe, Kronen und Hülsen in die Rohre bis auf die orange Hülse, die Klappen der rechten Hand auf das Mittelstück. Heruntergezählt: Klappen des Mittelstücks von zehn auf sechs, Fuss von drei auf zwei, Piccolo von sechs auf drei, Pultrippen von zwei auf eine, Rost von drei auf eine, Schürfungen von vier auf eine. Behaltene Spuren: Rostmandel, blanke Stelle am Pult, Anlauf auf dem Kopf, durchgeriebene Mundlochplatten, abgestossene Ecke, Etikett."),
        ("Struts and collar, wing screw, tilt block, hinges, embouchure holes, thumb key, levers and touches, tarnish of middle and foot, number on the label.", "Streben und Muffe, Flügelschraube, Neigeblock, Scharniere, Mundlöcher, Daumenklappe, Hebel und Drücker, Anlauf an Mittelstück und Fuss, Nummer auf dem Etikett."))
    modelled = decisions(
        (f"{n} unlit solids, one per drawn part, on the same bones as the drawing.", f"{n} unbeleuchtete Volumen, eines je gezeichnetem Teil, an denselben Knochen wie die Zeichnung."),
        ("Trays and lids are hollow boxes with walls of 8 and 7 mm; the three flute joints are hollow lathe work, the piccolo joints are solid.", "Wannen und Deckel sind hohle Kästen mit Wänden von 8 und 7 mm; die drei Flötenstücke sind hohle Drechselarbeit, die Piccolostücke sind voll."),
        ("Cups and lip plates are oval plates 6 to 8 mm thick, feet are rounded square wedges.", "Deckel und Mundlochplatten sind ovale Platten von 6 bis 8 mm Stärke, Füsse sind gerundete quadratische Keile."),
        ("The parts omitted from the drawing have no solid.", "Die in der Zeichnung weggelassenen Teile haben kein Volumen."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.1)
    f.turned("stand-lower-tube", ST, [(.080, 0), (.080, .0190), (.300, .0200), (.720, .0165), (.720, 0)], TE, STEEL, rank(.190, .320, .72))
    f.turned("stand-upper-tube", ST, [(.700, 0), (.700, .0165), (1.125, .0140), (1.125, 0)], BB, STEEL, rank(.1935, .3165, 1.125))
    f.turned("stand-hub", ST, [(.262, 0), (.262, .0240), (.286, .0320), (.310, .0320), (.334, .0240), (.334, 0)], MU, STEEL, rank(.178, .332, .334))
    for i, (x0, z0, x1, z1, near) in enumerate([(.314, .210, .5450, .210, .192), (.2930, .2221, .1770, .4230, .211), (.2930, .1979, .1770, -.0030, -.018)]):
        f.path(f"stand-leg-{i + 1}", ST, [(x0, .296, z0, .0190), (x1, .0110, z1, .0170)], BB, STEEL, rank(near, x1, .30))
    f.board("desk-sheet", DE, [(-.094, -.2165), (.180, -.240), (.220, -.206), (.220, .206), (.180, .240), (-.094, .2165)], -.022, .008, TE, STEEL, rank(-.030, .300, 1.369))
    f.board("desk-hem", DE, [(-.112, -.215), (-.094, -.2165), (-.094, .2165), (-.112, .215)], -.022, .008, TE, STEEL, rank(-.030, .288, 1.069))
    f.board("desk-ledge", DE, [(-.148, -.214), (-.112, -.214), (-.112, .214), (-.148, .214)], -.022, .053, OR, STEEL, rank(-.004, .250, 1.066))
    f.board("desk-wear", DE, [(.116, .116), (.180, .104), (.202, .150), (.192, .210), (.132, .216), (.104, .166)], -.0270, -.022, OR, STEEL, rank(.314, .372, 1.35), role="texture")

    tray(f, "flute", .400, .055, .030, .013, .006, .010, .012, OR, TE)
    for i, u in enumerate([.066, .284]):
        f.slab(f"flute-latch-{i + 1}", FC, [(u, .003), (u + .050, .003), (u + .050, .030), (u, .030)], -.273, -.265, MU, NICKEL, rank(-.273, u - .5, .0301), world=False)
    lid(f, "flute", .400, .110, .026, .013, .012, .008, 3.10, .138, OR, TE)
    box(f, "flute-label", FL, .142, .258, -.086, -.034, .003, .008, CR, PAPER, (3.12, -.28, .1305), role="texture")
    tray(f, "picc", .200, .0375, .024, .010, .005, .009, .010, TE, OR)
    lid(f, "picc", .200, .075, .022, .010, .010, .007, 3.317, .098, TE, OR)

    f.turned("head-rod", HE, [(-.023, 0), (-.023, .0110), (0, .0125), (.160, .0115), (.195, .0125), (.195, 0)], MU, SILVER, on(HE, -.0125, .0125))
    oval(f, "head-lip-plate", HE, .140, 0, .0380, .0180, .0070, .0170, OR, WORN, 12)
    f.turned("body-rod", BO, [(-.008, 0), (-.008, .0110), (.004, .0125), (.300, .0125), (.306, .0145), (.338, .0145), (.338, 0)], MU, SILVER, on(BO, -.0145, .0145))
    f.board("body-keys", BO, [(.034, -.0100), (.281, -.0100), (.281, .0100), (.034, .0100)], .0090, .0180, CR, SILVER, on(BO, -.0100, .0180), role="texture")
    f.turned("foot-rod", FO, [(.004, 0), (.004, .0120), (.112, .0125), (.118, .0145), (.137, .0145), (.137, 0)], MU, SILVER, on(FO, -.0145, .0145))
    f.board("foot-keys", FO, [(.022, -.0100), (.100, -.0100), (.100, .0100), (.022, .0100)], .0090, .0180, CR, SILVER, on(FO, -.0100, .0180), role="texture")
    f.turned("picc-body-rod", PB, [(.003, 0), (.003, .0075), (.155, .0085), (.160, .0100), (.181, .0100), (.181, 0)], MU, SILVER, on(PB, -.0100, .0100))
    f.board("picc-keys", PB, [(.034, -.0070), (.142, -.0070), (.142, .0070), (.034, .0070)], .0050, .0125, CR, SILVER, on(PB, -.0070, .0125), role="texture")
    f.turned("picc-head-rod", PH, [(-.015, 0), (-.015, .0075), (.110, .0085), (.135, .0095), (.135, 0)], MU, SILVER, on(PH, -.0095, .0095))
    n = len(f.body)
    drawn = decisions(
        ("The stencil, 6.8 mm high: a teal board with an orange foot line on a black and teal mast, three black legs from a mustard hub, and two open boxes that swap teal and orange, with mustard bars striped in cream.", "Die Schablone, 6,8 mm hoch: eine petrolfarbene Tafel mit oranger Fusslinie auf einem schwarz-petrolfarbenen Mast, drei schwarze Beine aus einer senfgelben Nabe und zwei offene Kisten, die Petrol und Orange tauschen, mit senfgelben, creme gestreiften Stäben."),
        ("Envelope kept. Widened: lower tube 40 to 33 mm (true 19 mm), upper tube 33 to 28 mm (true 13 mm), legs 38 to 34 mm (true 12 mm), hub 64 mm, desk 30 mm as in the realistic asset, ledge 36 mm thick and moved under the lower edge of the sheet; case walls 13 and 10 mm (true 4 and 3 mm), lids 26 and 22 mm high (true 20 and 16 mm); flute 25 to 29 mm (true 20 to 22 mm), piccolo 15 to 20 mm (true 10 to 14 mm), key strips 20 and 14 mm, lip plate 76 x 36 mm; pen 0.1 mm.", "Hüllmass gehalten. Verbreitert: unteres Rohr 40 bis 33 mm (wahr 19 mm), oberes Rohr 33 bis 28 mm (wahr 13 mm), Beine 38 bis 34 mm (wahr 12 mm), Nabe 64 mm, Pult 30 mm wie im realistischen Objekt, Ablage 36 mm stark und unter die Unterkante des Blechs gerückt; Kofferwände 13 und 10 mm (wahr 4 und 3 mm), Deckel 26 und 22 mm hoch (wahr 20 und 16 mm); Flöte 25 bis 29 mm (wahr 20 bis 22 mm), Piccolo 15 bis 20 mm (wahr 10 bis 14 mm), Klappenstreifen 20 und 14 mm, Mundlochplatte 76 x 36 mm; Stift 0,1 mm."),
        ("Merged against 1:100: all cups into one cream strip per joint, barrel and sockets into the rods, feet into the legs. Traces kept: the worn patch of the desk, the worn lip plate of the flute, the label.", "Gegenüber 1:100 vereint: alle Deckel zu einem cremefarbenen Streifen je Stück, Hülsen in die Stäbe, Füsse in die Beine. Behaltene Spuren: die blanke Stelle am Pult, die durchgeriebene Mundlochplatte der Flöte, das Etikett."),
        ("Clamp, desk bead, handle, piccolo latch and lip plate, key rod, rust, tarnish, scuffed corner.", "Klemme, Pultrippe, Griff, Schloss und Mundlochplatte des Piccolos, Klappenstange, Rost, Anlauf, abgestossene Ecke."))
    modelled = decisions(
        (f"{n} unlit solids, one per drawn part; cases, lids and all five joints keep their own bones.", f"{n} unbeleuchtete Volumen, eines je gezeichnetem Teil; Koffer, Deckel und alle fünf Stücke behalten ihre eigenen Knochen."),
        ("Trays and lids stay hollow boxes with a plush floor; the joints are solid lathe work.", "Wannen und Deckel bleiben hohle Kästen mit Plüschboden; die Stücke sind volle Drechselarbeit."),
        ("Key strips sink into the rods and stand 3 to 6 mm proud; the ends of the piccolo touch the walls of its case.", "Die Klappenstreifen sinken in die Stäbe und stehen 3 bis 6 mm vor; die Enden des Piccolos berühren die Wände seines Koffers."),
        ("The parts omitted from the drawing have no solid.", "Die in der Zeichnung weggelassenen Teile haben kein Volumen."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.07)
    f.turned("stand-mast", ST, [(.060, 0), (.060, .0360), (.300, .0400), (1.080, .0300), (1.080, 0)], BB, STEEL, rank(.170, .340, 1.08))
    for i, (x0, z0, x1, z1, near) in enumerate([(.316, .210, .5310, .210, .176), (.2920, .2239, .1845, .4100, .211), (.2920, .1961, .1845, .0100, -.024)]):
        f.path(f"stand-leg-{i + 1}", ST, [(x0, .290, z0, .0360), (x1, .0240, z1, .0365)], BB, STEEL, rank(near, x1, .30))
    f.board("desk-sheet", DE, [(-.070, -.220), (.160, -.240), (.220, -.200), (.220, .200), (.160, .240), (-.070, .220)], -.067, .008, TE, STEEL, rank(-.030, .345, 1.369))
    f.board("desk-hem", DE, [(-.104, -.217), (-.070, -.220), (-.070, .220), (-.104, .217)], -.067, .008, TE, STEEL, rank(-.030, .339, 1.368))
    f.board("desk-ledge", DE, [(-.174, -.216), (-.104, -.216), (-.104, .216), (-.174, .216)], -.067, .053, OR, STEEL, rank(-.006, .250, 1.10))

    f.slab("flute-tray", FC, [(0, .012), (.012, 0), (.388, 0), (.400, .012), (.400, .034), (0, .034)], -.265, -.155, OR, SKIN, rank(-.265, -.15, .034), world=False)
    box(f, "flute-bed", FC, .022, .378, -.045, .045, .034, .037, TE, PLUSH, rank(-.255, -.172, .037), role="texture")
    box(f, "flute-lid-block", FL, 0, .400, -.110, 0, 0, .055, OR, SKIN, (3.10, -.151, .138))
    box(f, "flute-lining", FL, .030, .370, -.092, -.024, -.004, 0, TE, PLUSH, (3.13, -.18, .1295), role="texture")
    f.slab("picc-tray", PC, [(0, .010), (.010, 0), (.190, 0), (.200, .010), (.200, .028), (0, .028)], -.4475, -.3725, TE, SKIN, rank(-.4475, -.30, .028), world=False)
    box(f, "picc-bed", PC, .016, .184, -.031, .031, .028, .031, OR, PLUSH, rank(-.441, -.316, .031), role="texture")
    box(f, "picc-lid-block", PL, 0, .200, -.075, 0, .004, .048, TE, SKIN, (3.317, -.301, .098))

    f.limb("head-rod", HE, [(-.022, .017, .0160, .0160, 4), (.195, .017, .0160, .0160, 4)], MU, SILVER, on(HE, -.0160, .0330))
    f.limb("body-rod", BO, [(-.004, .017, .0170, .0170, 4), (.338, .017, .0170, .0170, 4)], MU, SILVER, on(BO, -.0170, .0340))
    f.limb("foot-rod", FO, [(.012, .017, .0160, .0160, 4), (.134, .017, .0160, .0160, 4)], MU, SILVER, on(FO, -.0160, .0330))
    f.limb("picc-body-rod", PB, [(.008, .016, .0110, .0110, 4), (.176, .016, .0110, .0110, 4)], MU, SILVER, on(PB, -.0110, .0270))
    f.limb("picc-head-rod", PH, [(-.015, .016, .0110, .0110, 4), (.135, .016, .0110, .0110, 4)], MU, SILVER, on(PH, -.0110, .0270))
    n = len(f.body)
    drawn = decisions(
        ("The pictogram, 2.7 mm high: a teal board with an orange foot on a black three-legged mast, beside it an orange and a teal box standing open, with mustard strokes inside.", "Das Piktogramm, 2,7 mm hoch: eine petrolfarbene Tafel mit orangem Fuss auf einem schwarzen dreibeinigen Mast, daneben eine orange und eine petrolfarbene Kiste, offen, mit senfgelben Strichen darin."),
        ("Envelope kept. Widened: mast 80 to 60 mm (true 19 to 13 mm), legs 72 mm (true 12 mm), desk 75 mm thick as in the realistic asset, ledge 70 mm thick and moved under the lower edge of the sheet; trays 34 and 28 mm high (true 30 and 24 mm), lids 55 and 44 mm thick (true 20 and 16 mm); flute joints 32 to 34 mm (true 20 mm), piccolo joints 22 mm (true 10 to 14 mm), lifted 16 to 17 mm so that they show above the trays; pen 0.07 mm.", "Hüllmass gehalten. Verbreitert: Mast 80 bis 60 mm (wahr 19 bis 13 mm), Beine 72 mm (wahr 12 mm), Pult 75 mm stark wie im realistischen Objekt, Ablage 70 mm stark und unter die Unterkante des Blechs gerückt; Wannen 34 und 28 mm hoch (wahr 30 und 24 mm), Deckel 55 und 44 mm stark (wahr 20 und 16 mm); Flötenstücke 32 bis 34 mm (wahr 20 mm), Piccolostücke 22 mm (wahr 10 bis 14 mm), um 16 bis 17 mm angehoben, damit sie über den Wannen erscheinen; Stift 0,07 mm."),
        ("Merged against 1:200: both tubes and the hub into one mast, the walls of tray and lid into blocks with an inlay of plush, keys and lip plate into the rods. The lids stay as own blocks, so that the open cases still read and close when carried.", "Gegenüber 1:200 vereint: beide Rohre und die Nabe zu einem Mast, die Wände von Wanne und Deckel zu Blöcken mit einer Plüscheinlage, Klappen und Mundlochplatte in die Stäbe. Die Deckel bleiben eigene Blöcke, damit die offenen Koffer lesbar sind und sich beim Tragen schliessen."),
        ("Latches, label, key strips, lip plate, the hollow of the cases and every trace of use.", "Schlösser, Etikett, Klappenstreifen, Mundlochplatte, die Höhlung der Koffer und alle Gebrauchsspuren."))
    modelled = decisions(
        (f"{n} unlit solids: mast, three legs, desk with its hem and ledge, two trays with lids, five rods on their own bones.", f"{n} unbeleuchtete Volumen: Mast, drei Beine, Pult mit Saum und Ablage, zwei Wannen mit Deckeln, fünf Stäbe an ihren eigenen Knochen."),
        ("The rods are lofts with a rounded square section, half sunk into the plush; the legs taper into the mast.", "Die Stäbe sind Lofts mit gerundetem quadratischem Querschnitt, halb in den Plüsch versenkt; die Beine laufen in den Mast."),
        ("Closed, each lid block covers its rods.", "Geschlossen deckt jeder Deckelblock seine Stäbe."),
        ("The parts omitted from the drawing have no solid.", "Die in der Zeichnung weggelassenen Teile haben kein Volumen."))
    f.write(drawn, modelled)


for scale in (s50, s100, s200, s500):
    scale()
