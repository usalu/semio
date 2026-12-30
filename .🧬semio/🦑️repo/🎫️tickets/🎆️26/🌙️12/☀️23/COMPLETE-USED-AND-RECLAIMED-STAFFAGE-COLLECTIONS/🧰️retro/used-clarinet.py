"""🎶️ Retro: used B flat clarinet in five pieces in its open double case, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/used-clarinet.md
"""
import math
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, arc, decisions, pts
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-24"

SLUG, FOLDER = "used-clarinet", "🪑️objects/used-clarinet"
C, L, G, MP, BR, UP, LO, BE, RK, AK = "case", "lid", "cork-grease", "mouthpiece", "barrel", "upper-joint", "lower-joint", "bell", "register-key", "a-key"
SHELL, SCUFF, PLUSH, STEEL, LEATHER, TAPE = "case-ply-leatherette", "leatherette-scuffed", "plush-lining", "nickel-hardware", "handle-leather", "cloth-tape"
WOOD, POLISHED, SILVER, BARE, CORK, EBONITE, CANE = "grenadilla", "grenadilla-polished", "silver-plate-worn", "nickel-silver-bare", "cork-greased", "ebonite", "cane-reed"
TUBE, SWAB, PAPER = "pp-tube", "cotton-swab", "paper-label"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
SEAT = {G: (.0218, .024), MP: (.0268, -.026), BR: (.0298, -.026), UP: (.02625, -.026), LO: (.0292, -.104), BE: (.052, -.091), RK: (.009, -.026), AK: (.0435, -.026)}
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used clarinet: a teal double case with a burnt-orange bed and lid lining, cream recesses of which half are empty, five brown-black lathe-turned parts with mustard keys, corks in burnt orange and a flared bell with a burnt-orange mouth.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig der gebrauchten Klarinette gezeichnet: ein petrolfarbenes Doppeletui mit gebranntorangem Bett und Deckelfutter, cremefarbene Mulden, von denen die Hälfte leer ist, fünf braunschwarze gedrechselte Teile mit senfgelben Klappen, Korke in Gebranntorange und ein ausgestellter Becher mit gebranntoranger Mündung."}


def rank(near, ahead, top):
    """🧭️ Paint order of a case part: elevation by its near (lowest lateral) face, front by its forward face, plan by its top."""
    return (3 - near, ahead, top)


def on(bone, near, top):
    """🧭️ Paint order of a clarinet part from its near side (lateral) and its top (key side) in the frame of its bone; the key side faces the listener."""
    y, z = SEAT[bone]
    return (3 - z - near, .05 + y + top, y + top)


def tray(points):
    """📐️ A plan outline in world rest metres (ahead, left) in the frame of the case bone."""
    return [(x + .2125, z + .167) for x, z in points]


def leaf(f, id, points, y0, y1, ink, material, z):
    """🧳️ A level plate of the case: world plan outline between two heights."""
    f.board(id, C, tray(points), y0 - .034, y1 - .034, ink, material, z)


def bed(f, outline, holes, y0, y1, z):
    """🛏️ The plush bed: a level plate with recesses cut right through it."""
    ring, cuts = tray(outline), [tray(h) for h in holes]
    d = " ".join("M" + " L".join(f"{u:.4f} {w:.4f}" for u, w in loop) + " Z" for loop in [ring] + [h[::-1] for h in cuts])
    f.shape(kit.VIEWS, {**f.base("bed", C, OR, z), "kind": "path", "d": d, "solid": {"kind": "extruded", "sweep": "v", "z0": round(y0 - .034, 5), "z1": round(y1 - .034, 5)}})
    f.solid("bed", "extrude", C, OR, PLUSH, "body", {"profile": pts([(w, u) for u, w in ring]), "plane": "zx", "from": round(y0 - .034, 5), "to": round(y1 - .034, 5), "holes": [pts([(w, u) for u, w in h]) for h in cuts]})


def rect(x0, x1, z0, z1):
    return [(x0, z0), (x1, z0), (x1, z1), (x0, z1)]


def lathe(f, id, bone, outer, inner, ink, material, z=None):
    """🏺️ A hollow turned part: outer half profile, inner half profile back to the start; the drawing takes the outer one."""
    r = max(r for _, r in outer)
    f.turned(id, bone, [(outer[0][0], 0)] + outer + [(outer[-1][0], 0)], ink, material, z or on(bone, -r, r), d3=False)
    f.turned(id, bone, outer + inner, ink, material, 0, views=())


def band(f, id, bone, profile, ink, material, over=.0002):
    """💍️ A ring, ligature or cork round a turned part, painted over it."""
    r = max(r for _, r in profile) + over
    f.turned(id, bone, [(profile[0][0], 0)] + profile + [(profile[-1][0], 0)], ink, material, on(bone, -r, r))


def disc(f, id, bone, u, w, r, v0, v1, ink, material):
    """🔘️ A key cup, a ring or the mouth of a tone hole as a flat disc on the key side or the thumb side."""
    f.board(id, bone, arc(u, w, r, r, n=14), v0, v1, ink, material, on(bone, w - r, v1))


def spoon(u0, w0, r0, u1, w1, r1, h):
    """🥄️ Outline of a key: a cup of radius r0, a lever of half width h and a touch of radius r1."""
    a, b = math.degrees(math.asin(h / r0)), math.degrees(math.asin(h / r1))
    return arc(u0, w0, r0, r0, a, 360 - a, 9) + arc(u1, w1, r1, r1, 180 + b, 540 - b, 9)


def mouth(f, skin, disc2d, throat=None):
    """📣️ The hollow of the bell: a burnt-orange inner skin, drawn as the disc of the mouth, and the dark throat of the bore."""
    y, z = SEAT[BE]
    f.turned("bell-lining", BE, disc2d, OR, POLISHED, (3 - z, .2, y), d3=False)
    f.turned("bell-lining", BE, skin, OR, POLISHED, 0, views=())
    if throat:
        u, r = throat
        f.turned("bell-throat", BE, [(.1016, 0), (.1016, r), (.1020, r), (.1020, 0)], BB, WOOD, (2.99 - z, .205, y - .01), d3=False)
        f.turned("bell-throat", BE, [(u, 0), (u, r), (u + .002, r), (u + .002, 0)], BB, WOOD, 0, views=())


def s50():
    f = Fig(SLUG, FOLDER, 50, pen=.13)
    leaf(f, "bottom", [(-.2125, -.137), (-.2045, -.145), (.2045, -.145), (.2125, -.137), (.2125, .137), (.2045, .145), (-.2045, .145), (-.2125, .137)], 0, .007, TE, SHELL, rank(-.145, .2125, .007))
    for tag, z0, z1 in [("front", -.145, -.138), ("back", .138, .145)]:
        f.slab(f"wall-{tag}", C, [(-.2125, .015), (-.2045, .007), (.2045, .007), (.2125, .015), (.2125, .062), (-.2125, .062)], z0, z1, TE, SHELL, rank(z0, .2125, .062))
    for tag, x0, x1 in [("left-end", -.2125, -.2055), ("right-end", .2055, .2125)]:
        leaf(f, f"wall-{tag}", rect(x0, x1, -.138, .138), .007, .062, TE, SHELL, rank(-.138, x1, .062))
    leaf(f, "pad", rect(-.2055, .2055, -.138, .138), .007, .012, CR, PLUSH, rank(-.138, .2055, .012))
    bed(f, rect(-.2055, .2055, -.138, .138), [
        [(-.201, -.121), (-.194, -.128), (.060, -.128), (.068, -.121), (.068, -.087), (.060, -.079), (-.194, -.079), (-.201, -.086)],
        [(.088, -.113), (.112, -.113), (.158, -.133), (.200, -.133), (.200, -.0505), (.158, -.0505), (.112, -.069), (.088, -.069)],
        [(-.200, -.040), (-.193, -.048), (.019, -.048), (.027, -.039), (.034, -.039), (.041, -.0445), (.120, -.0445), (.127, -.039), (.133, -.039), (.139, -.0455), (.194, -.0455), (.201, -.039), (.201, -.012), (.194, -.005), (.139, -.005), (.133, -.013), (.127, -.013), (.120, -.007), (.041, -.007), (.034, -.013), (.027, -.013), (.019, -.005), (-.193, -.005), (-.200, -.012)],
        [(-.2025, .013), (-.195, .007), (-.130, .007), (-.123, .015), (-.118, .015), (-.111, .007), (-.058, .007), (-.050, .015), (-.044, .015), (-.036, .006), (.194, .006), (.201, .013), (.201, .041), (.194, .048), (-.036, .048), (-.044, .037), (-.050, .037), (-.058, .046), (-.111, .046), (-.118, .037), (-.123, .037), (-.130, .044), (-.195, .044), (-.2025, .038)],
        [(-.200, .058), (-.160, .058), (-.112, .072), (-.092, .072), (-.092, .111), (-.112, .111), (-.160, .133), (-.200, .133)],
        [(-.074, .087), (-.067, .080), (.194, .080), (.201, .087), (.201, .122), (.194, .129), (-.067, .129), (-.074, .122)]], .012, .034, rank(-.138, .2055, .034))
    for i, m in enumerate([-1, 1]):
        f.slab(f"latch-{i + 1}", C, [(m * .125 - .011, .034), (m * .125 + .011, .034), (m * .125 + .016, .062), (m * .125 - .016, .062)], -.150, -.145, MU, STEEL, rank(-.150, m * .125 + .016, .0621))
        f.path(f"hinge-{i + 1}", C, [(m * .125 - .025, .062, .148, .004), (m * .125 + .025, .062, .148, .004)], MU, STEEL, rank(.144, m * .125 + .025, .066))
        x = -.062 if m < 0 else .048
        leaf(f, f"handle-post-{i + 1}", rect(x, x + .014, -.167, -.145), .027, .041, MU, STEEL, rank(-.167, x + .014, .041))
    f.path("handle-grip", C, [(-.063, .034, -.167, .0055), (-.045, .034, -.167, .0075), (0, .034, -.167, .008), (.045, .034, -.167, .0075), (.063, .034, -.167, .0055)], BB, LEATHER, rank(-.175, .063, .042))
    f.path("handle-tape", C, [(-.030, .034, -.167, .0092), (-.004, .034, -.167, .0097), (.022, .034, -.167, .0092)], OR, TAPE, rank(-.177, .022, .044))
    f.slab("scuffed-front-edge", C, [(-.2115, .0145), (-.2045, .0075), (.2045, .0075), (.2115, .0145), (.2115, .027), (.202, .025), (.194, .014), (.120, .011), (.02, .013), (-.090, .0105), (-.186, .013), (-.197, .023), (-.2115, .025)], -.1463, -.145, MU, SCUFF, rank(-.1463, .2115, .027))
    leaf(f, "scuffed-end", rect(.2125, .2134, -.128, .120), .008, .017, MU, SCUFF, rank(-.128, .2134, .017))
    f.slab("sticker-ghost", C, [(.1513, .0235), (.1822, .0267), (.1844, .0294), (.1824, .0483), (.1797, .0506), (.1488, .0473), (.1466, .0446), (.1486, .0257)], -.1464, -.145, OR, SCUFF, rank(-.1464, .1844, .0506))
    f.slab("sticker-scrap", C, [(.1466, .0446), (.1475, .0375), (.1525, .0415), (.1590, .0425), (.1655, .0491), (.1488, .0473)], -.1476, -.1464, CR, PAPER, rank(-.1476, .1655, .0491))
    leaf(f, "swab", [(-.190, .064), (-.186, .062), (-.113, .064), (-.110, .070), (-.112, .121), (-.186, .122), (-.190, .118)], .012, .029, TE, SWAB, rank(.062, -.110, .029))
    leaf(f, "swab-fold", [(-.186, .088), (-.115, .085), (-.115, .094), (-.186, .097)], .029, .0302, CR, SWAB, rank(.085, -.115, .0302))
    f.turned("cork-grease-tube", G, [(0, 0), (0, .007), (.004, .0095), (.041, .0095), (.041, 0)], TE, TUBE, on(G, -.0095, .0095))
    f.turned("cork-grease-cap", G, [(.041, 0), (.041, .0098), (.058, .0098), (.062, .008), (.062, 0)], OR, TUBE, on(G, -.0098, .0098))
    f.board("lid-top", L, [(0, -.282), (.008, -.29), (.417, -.29), (.425, -.282), (.425, 0), (0, 0)], .038, .045, TE, SHELL, (2.80, .2125, .332))
    f.board("lid-rim-front", L, [(0, -.29), (.425, -.29), (.425, -.283), (0, -.283)], 0, .038, TE, SHELL, (2.855, .2125, .342))
    f.board("lid-rim-back", L, [(0, -.007), (.425, -.007), (.425, 0), (0, 0)], 0, .038, TE, SHELL, (2.855, .2125, .069))
    for tag, u0, u1 in [("left-end", 0, .007), ("right-end", .418, .425)]:
        f.board(f"lid-rim-{tag}", L, [(u0, -.283), (u1, -.283), (u1, -.007), (u0, -.007)], 0, .038, TE, SHELL, (2.855, u1 - .2125, .338))
    f.board("lid-lining", L, [(.007, -.283), (.418, -.283), (.418, -.007), (.007, -.007)], .033, .038, OR, PLUSH, (2.82, .2055, .3365))
    f.board("inventory-label", L, [(.302, -.206), (.374, -.206), (.383, -.197), (.383, -.154), (.302, -.154)], .0315, .033, CR, PAPER, (2.83, .17, .337))
    f.board("inventory-number", L, [(.311, -.185), (.358, -.185), (.358, -.174), (.311, -.174)], .0303, .0315, BB, PAPER, (2.835, .146, .3375))
    for i, x in enumerate([-.125, .125]):
        f.board(f"hasp-{i + 1}", L, [(x + .2015, -.294), (x + .2235, -.294), (x + .2235, -.29), (x + .2015, -.29)], 0, .016, MU, STEEL, (2.857, x + .011, .346))

    f.limb("mouthpiece-body", MP, [(0, -.0092, .0014, .0062, 3), (.013, -.0056, .0050, .0088, 2), (.031, -.0010, .0102, .0110, 2), (.046, 0, .0126, .0126, 2), (.072, 0, .0142, .0142, 2)], BB, EBONITE, on(MP, -.0142, .0142))
    band(f, "mouthpiece-tenon", MP, [(.072, .0108), (.089, .0108)], BB, EBONITE)
    band(f, "mouthpiece-cork", MP, [(.075, .0116), (.087, .0116)], OR, CORK)
    f.board("reed", MP, [(.0005, -.006), (.058, -.0066), (.058, .0066), (.0005, .006)], -.0146, -.0110, OR, CANE, on(MP, -.0066, -.0110))
    band(f, "ligature", MP, [(.024, .0135), (.046, .0155)], MU, SILVER)
    f.board("ligature-screws", MP, [(.027, -.0045), (.043, -.0045), (.043, .0045), (.027, .0045)], -.0185, -.0140, MU, SILVER, on(MP, -.0045, -.0140))
    f.limb("bite-marks", MP, [(.005, -.0060, .0016, .0045, 3), (.015, -.0006, .0026, .0050, 3)], OR, EBONITE, on(MP, -.0050, .0150))

    lathe(f, "barrel-body", BR, [(0, .0160), (.009, .0160), (.013, .0143), (.022, .0166), (.0325, .0178), (.043, .0166), (.052, .0143), (.056, .0160), (.065, .0160)], [(.065, .011), (.047, .011), (.047, .0073), (.018, .0073), (.018, .011), (0, .011)], BB, WOOD)
    band(f, "barrel-ring-1", BR, [(.001, .0176), (.008, .0176)], MU, SILVER, .0004)
    band(f, "barrel-ring-2", BR, [(.057, .0176), (.064, .0176)], MU, SILVER, .0004)

    lathe(f, "upper-body", UP, [(-.017, .0108), (0, .0108), (0, .0142), (.005, .0142), (.012, .0130), (.090, .0137), (.176, .0142), (.185, .0142), (.185, .0108), (.203, .0108)], [(.203, .0073), (-.017, .0073)], BB, WOOD)
    band(f, "upper-cork-top", UP, [(-.014, .0116), (-.003, .0116)], OR, CORK, .003)
    band(f, "upper-cork-bottom", UP, [(.188, .0116), (.200, .0116)], OR, CORK, .003)
    f.board("throat-a-key", AK, spoon(-.018, 0, .0068, .018, 0, .0058, .0026), -.0035, .0018, MU, SILVER, on(AK, -.0068, .0018))
    f.board("register-key", RK, spoon(-.046, 0, .0052, .035, 0, .0066, .0026), -.0022, .0024, MU, SILVER, on(RK, -.0066, -.003))
    f.board("worn-register-touch", RK, arc(.036, 0, .0046, .0042, n=10), -.0033, -.0022, OR, BARE, on(RK, -.0042, -.004))
    f.board("gsharp-key", UP, spoon(.053, .0088, .0060, .080, .0088, .0042, .0024), .0110, .0165, MU, SILVER, on(UP, .0028, .0165))
    disc(f, "thumb-ring", UP, .118, 0, .0076, -.0172, -.0125, MU, SILVER)
    disc(f, "thumb-hole", UP, .118, 0, .0042, -.0184, -.0172, BB, WOOD)
    for i, u in enumerate([.096, .121]):
        disc(f, f"ring-{i + 1}", UP, u, 0, .0082, .0125, .0170, MU, SILVER)
        disc(f, f"hole-{i + 1}", UP, u, 0, .0042, .0170, .0182, BB, WOOD)
    f.limb("upper-rod", UP, [(.084, .0078, .0028, .0028, 2, .0136), (.133, .0078, .0028, .0028, 2, .0136)], MU, SILVER, on(UP, .0108, .0150))
    f.slab("trill-lever-1", UP, spoon(.048, .0085, .0056, .188, .0072, .0024, .0018), -.0447, -.0400, MU, SILVER, on(UP, -.0187, .0141), world=False)
    f.slab("trill-lever-2", UP, spoon(.079, .0006, .0054, .188, .0008, .0024, .0018), -.0445, -.0400, MU, SILVER, on(UP, -.0185, .0060), world=False)
    f.board("csharp-key", UP, spoon(.150, .0150, .0056, .169, .0050, .0064, .0024), .0100, .0166, MU, SILVER, on(UP, -.0014, .0166))
    f.board("worn-csharp-touch", UP, arc(.1495, .0150, .0042, .0038, n=10), .0166, .0178, OR, BARE, on(UP, .0112, .0178))

    lathe(f, "lower-body", LO, [(0, .0162), (.010, .0162), (.014, .0138), (.120, .0145), (.224, .0150), (.232, .0157), (.237, .0157), (.237, .0108), (.255, .0108)], [(.255, .0073), (.018, .0073), (.018, .011), (0, .011)], BB, WOOD)
    band(f, "lower-ring", LO, [(.0005, .0173), (.0085, .0173)], MU, SILVER)
    band(f, "lower-cork", LO, [(.240, .0116), (.252, .0116)], OR, CORK, .005)
    disc(f, "ring-pad-cup", LO, .029, -.004, .0066, .0125, .0190, MU, SILVER)
    for i, u in enumerate([.051, .076, .101]):
        disc(f, f"ring-{i + 3}", LO, u, 0, .0084, .0130, .0178, MU, SILVER)
        disc(f, f"hole-{i + 3}", LO, u, 0, .0043, .0178, .0190, BB, WOOD)
    f.limb("lower-rod", LO, [(.022, .0082, .0028, .0028, 2, -.0148), (.110, .0082, .0028, .0028, 2, -.0148)], MU, SILVER, on(LO, -.0176, .0165))
    f.board("rh-touches", LO, [(.111, -.0185), (.147, -.0210), (.147, -.0120), (.138, -.0040), (.113, -.0050)], .0060, .0128, MU, SILVER, on(LO, -.0210, .0166))
    f.board("worn-rh-touches", LO, [(.116, -.0165), (.139, -.0180), (.139, -.0105), (.134, -.0070), (.117, -.0075)], .0128, .0140, OR, BARE, on(LO, -.0180, .0168))
    disc(f, "cup-ab", LO, .143, .0060, .0066, .0118, .0180, MU, SILVER)
    for name, u in [("fsharp", .166), ("e", .190), ("f", .214)]:
        disc(f, f"cup-{name}", LO, u, .0010, .0104, .0130, .0200, MU, SILVER)
    f.slab("lh-lever-1", LO, [(-.004, .0042), (.166, .0036), (.166, .0066), (-.004, .0082)], -.0885, -.0845, MU, SILVER, on(LO, .0155, .0082), world=False)
    f.slab("lh-lever-2", LO, [(.004, -.0042), (.192, -.0036), (.192, -.0006), (.004, -.0002)], -.0885, -.0845, MU, SILVER, on(LO, .0155, .0002), world=False)
    f.slab("lh-touches", LO, [(-.008, -.0040), (.012, -.0040), (.019, .0010), (.019, .0092), (-.008, .0092)], -.0845, -.0805, MU, SILVER, on(LO, .0195, .0092), world=False)
    f.board("worn-lh-touches", LO, [(-.006, .0200), (.016, .0200), (.016, .0232), (-.006, .0232)], .0092, .0104, OR, BARE, on(LO, .0200, .0104))
    f.slab("thumb-rest", LO, [(.060, -.0135), (.087, -.0135), (.087, -.0270), (.080, -.0270), (.078, -.0185), (.060, -.0180)], -.1105, -.0975, MU, SILVER, on(LO, -.0065, -.0135), world=False)
    f.board("polished-thumb-wood", LO, [(.032, -.005), (.040, -.008), (.056, -.007), (.059, .001), (.052, .008), (.036, .007)], -.0156, -.0110, OR, POLISHED, on(LO, -.008, -.0140))

    lathe(f, "bell-body", BE, [(0, .0162), (.018, .0162), (.023, .0140), (.050, .0168), (.074, .0236), (.090, .0325), (.098, .0385), (.101, .0400)], [(.101, .0372), (.090, .0290), (.074, .0192), (.050, .0125), (.022, .0110), (0, .0110)], BB, WOOD)
    band(f, "bell-ring", BE, [(.0005, .0178), (.0090, .0178)], MU, SILVER, .023)
    mouth(f, [(.1008, .0376), (.090, .0295), (.074, .0197), (.050, .0130), (.034, .0115), (.034, .0100), (.050, .0115), (.074, .0182), (.090, .0280), (.1008, .0362)], [(.1010, 0), (.1010, .0372), (.1016, .0372), (.1016, 0)], (.034, .0108))
    n = len(f.body)
    drawn = decisions(
        ("The open double case cut from five inks, 8.5 mm long on paper: a teal tray and lid, a burnt-orange bed and lid lining, cream recesses. The front half holds the five brown-black parts with mustard rings, lollipop keys and levers and burnt-orange corks, the back half is empty but for the teal swab and the grease tube; the flared bell stands proud of the rim.", "Das offene Doppeletui als Scherenschnitt aus fünf Farben, 8,5 mm lang auf dem Papier: Wanne und Deckel in Petrol, Bett und Deckelfutter in Gebranntorange, cremefarbene Mulden. In der vorderen Hälfte liegen die fünf braunschwarzen Teile mit senfgelben Ringen, Lutscherklappen und Hebeln und gebranntorangen Korken, die hintere Hälfte ist bis auf das petrolfarbene Wischtuch und die Fetttube leer; der ausgestellte Becher ragt über den Rand."),
        ("Envelope 0.425 x 0.346 x 0.440 m. Shell panels stay 7 mm; the lower corners of the tray and the upper corners of the lid are cut by 8 mm. Barrel and joints get a lathe-turned waist (upper joint 26 to 28 mm, lower joint 28 to 31 mm). Cups and rings are widened to discs of 13 to 21 mm (true 12 to 17 mm), rods to 5.6 mm (true 3.2 mm), the handle is a cigar of 11 to 16 mm; pen 0.13 mm.", "Hüllmass 0,425 x 0,346 x 0,440 m. Die Platten der Schale bleiben 7 mm stark; die unteren Ecken der Wanne und die oberen des Deckels sind um 8 mm geschnitten. Fässchen und Stücke erhalten eine gedrechselte Taille (Oberstück 26 bis 28 mm, Unterstück 28 bis 31 mm). Deckel und Brillen sind zu Scheiben von 13 bis 21 mm verbreitert (wahr 12 bis 17 mm), Stangen auf 5,6 mm (wahr 3,2 mm), der Griff ist eine Zigarre von 11 bis 16 mm; Stift 0,13 mm."),
        ("The row of upper joint, mouthpiece and barrel lies in one necked recess, likewise tube, missing barrel and missing upper joint, so six cut-outs stand for ten; each cup, lever and touch is one spoon-shaped plate; the little-finger touches are one plate per hand. Traces kept: the askew ghost of the sticker with its cream scrap, scuffed front edge, corners and right end in mustard, tape round the handle, dealer's label with a dark number bar, four touches worn to burnt orange, polished wood above the thumb rest, bite marks, greased corks. Silver plate is mustard, because cream keys would vanish on the paper.", "Oberstück, Mundstück und Fässchen liegen in einer eingeschnürten Mulde, ebenso Tube, fehlendes Fässchen und fehlendes Oberstück, so stehen sechs Ausschnitte für zehn; Deckel, Hebel und Drücker sind je eine löffelförmige Platte; die Drücker der kleinen Finger sind eine Platte je Hand. Behaltene Spuren: der schiefe Schatten des Aufklebers mit cremefarbenem Papierrest, abgestossene Vorderkante, Ecken und rechte Stirn in Senf, Band um den Griff, Händleretikett mit dunklem Nummernbalken, vier zu Gebranntorange abgegriffene Drücker, blankes Holz über dem Daumenhalter, Bissspuren, gefettete Korke. Das Silber ist senfgelb, weil cremefarbene Klappen auf dem Papier verschwänden."),
        ("Third tone hole of the upper joint (dark on dark), low rod of the lower joint, glue strokes, seams, lining crease, screws, posts, springs and pads.", "Drittes Tonloch des Oberstücks (dunkel auf dunkel), untere Stange des Unterstücks, Leimstriche, Nähte, Futterfalte, Schrauben, Säulchen, Federn und Polster."))
    modelled = decisions(
        (f"The same cut-out in the round: {n} unlit solids, one per drawn part, on case, lid, grease tube, the five parts and the two moving keys.", f"Derselbe Scherenschnitt als Körper: {n} unbeleuchtete Volumen, eines je gezeichnetem Teil, an Etui, Deckel, Fetttube, den fünf Teilen und den zwei beweglichen Klappen."),
        ("Tray and lid are hollow boxes of 7 mm panels, the bed is a 22 mm plate with six recesses cut through to the pad; barrel, joints and bell are hollow lathe work with sockets, tenons and a bore of 14.6 mm.", "Wanne und Deckel sind hohle Kästen aus 7-mm-Platten, das Bett ist eine 22-mm-Platte mit sechs bis auf die Auflage durchgeschnittenen Mulden; Fässchen, Stücke und Becher sind hohle Drechselarbeit mit Hülsen, Zapfen und einer Bohrung von 14,6 mm."),
        ("Keys are extruded plates 4 to 7 mm thick, tone holes dark discs on their rings; the bell has a burnt-orange inner skin of 1.5 mm that ends at the dark throat; worn spots, label, ghost and scuffs are plates about 1 mm proud.", "Klappen sind extrudierte Platten von 4 bis 7 mm Stärke, Tonlöcher dunkle Scheiben auf ihren Brillen; der Becher hat eine gebranntorange Innenhaut von 1,5 mm, die am dunklen Schlund endet; blanke Stellen, Etikett, Schatten und Schürfungen sind Platten, die etwa 1 mm vorstehen."),
        ("The parts omitted from the drawing have no solid.", "Die in der Zeichnung weggelassenen Teile haben kein Volumen."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100, pen=.1)
    leaf(f, "bottom", rect(-.2125, .2125, -.145, .145), 0, .008, TE, SHELL, rank(-.145, .2125, .008))
    for tag, z0, z1 in [("front", -.145, -.133), ("back", .133, .145)]:
        f.slab(f"wall-{tag}", C, [(-.2125, .008), (.2125, .008), (.2125, .062), (-.2125, .062)], z0, z1, TE, SHELL, rank(z0, .2125, .062))
    for tag, x0, x1 in [("left-end", -.2125, -.2), ("right-end", .2, .2125)]:
        leaf(f, f"wall-{tag}", rect(x0, x1, -.133, .133), .008, .062, TE, SHELL, rank(-.133, x1, .062))
    leaf(f, "pad", rect(-.2, .2, -.133, .133), .008, .012, CR, PLUSH, rank(-.133, .2, .012))
    bed(f, rect(-.2, .2, -.133, .133), [
        [(-.196, -.129), (.196, -.129), (.196, -.008), (-.196, -.008), (-.196, -.046), (.058, -.046), (.074, -.056), (.074, -.070), (.058, -.080), (-.196, -.080)],
        [(-.196, .012), (.196, .012), (.196, .046), (-.074, .046), (-.090, .056), (-.090, .070), (-.074, .080), (.196, .080), (.196, .129), (-.196, .129)]], .012, .034, rank(-.133, .2, .034))
    for i, x in enumerate([-.125, .125]):
        f.slab(f"latch-{i + 1}", C, [(x - .012, .030), (x + .012, .030), (x + .017, .062), (x - .017, .062)], -.151, -.145, MU, STEEL, rank(-.151, x + .017, .0621))
    for i, x in enumerate([-.063, .047]):
        leaf(f, f"handle-post-{i + 1}", rect(x, x + .016, -.167, -.145), .026, .042, MU, STEEL, rank(-.167, x + .016, .042))
    f.path("handle-grip", C, [(-.063, .034, -.167, .007), (0, .034, -.167, .008), (.063, .034, -.167, .007)], BB, LEATHER, rank(-.175, .063, .0421))
    f.path("handle-tape", C, [(-.030, .034, -.167, .0092), (.022, .034, -.167, .0092)], OR, TAPE, rank(-.1762, .022, .0432))
    f.slab("scuffed-corner", C, [(.166, .004), (.2125, .004), (.2125, .036), (.202, .034), (.192, .016)], -.1475, -.145, MU, SCUFF, rank(-.1475, .2125, .036))
    f.slab("sticker-ghost", C, [(.149, .0215), (.187, .0255), (.184, .0555), (.146, .0515)], -.1465, -.145, OR, SCUFF, rank(-.1465, .187, .0555))
    leaf(f, "swab", [(-.190, .062), (-.112, .066), (-.110, .120), (-.190, .122)], .012, .031, TE, SWAB, rank(.062, -.110, .031))
    f.turned("cork-grease-tube", G, [(.004, 0), (.004, .0095), (.062, .0095), (.062, 0)], TE, TUBE, on(G, -.0095, .0095))
    f.board("lid-top", L, [(0, -.29), (.425, -.29), (.425, 0), (0, 0)], .033, .045, TE, SHELL, (2.80, .2125, .333))
    f.board("lid-rim-front", L, [(0, -.29), (.425, -.29), (.425, -.278), (0, -.278)], 0, .033, TE, SHELL, (2.855, .2125, .342))
    f.board("lid-rim-back", L, [(0, -.012), (.425, -.012), (.425, 0), (0, 0)], 0, .033, TE, SHELL, (2.855, .2125, .074))
    for tag, u0, u1 in [("left-end", 0, .0125), ("right-end", .4125, .425)]:
        f.board(f"lid-rim-{tag}", L, [(u0, -.278), (u1, -.278), (u1, -.012), (u0, -.012)], 0, .033, TE, SHELL, (2.855, u1 - .2125, .338))
    f.board("lid-lining", L, [(.0125, -.278), (.4125, -.278), (.4125, -.012), (.0125, -.012)], .027, .033, OR, PLUSH, (2.82, .2, .3365))
    f.board("inventory-label", L, [(.290, -.212), (.386, -.212), (.386, -.150), (.290, -.150)], .024, .027, CR, PAPER, (2.83, .1735, .337))

    f.limb("mouthpiece-body", MP, [(0, -.0080, .0024, .0072, 3), (.033, -.0008, .0106, .0114, 2), (.048, 0, .0136, .0136, 2), (.072, 0, .0142, .0142, 2), (.0735, 0, .0108, .0108, 2), (.089, 0, .0108, .0108, 2)], BB, EBONITE, on(MP, -.0142, .0142))
    f.board("reed", MP, [(.001, -.0070), (.058, -.0075), (.058, .0075), (.001, .0070)], -.0146, -.0106, OR, CANE, on(MP, -.0075, -.0106))
    band(f, "ligature", MP, [(.022, .0142), (.048, .0156)], MU, SILVER)
    lathe(f, "barrel-body", BR, [(0, .0162), (.012, .0146), (.0325, .0178), (.053, .0146), (.065, .0162)], [(.065, .011), (0, .011)], BB, WOOD)
    band(f, "barrel-ring", BR, [(0, .0176), (.011, .0176)], MU, SILVER, .0004)
    lathe(f, "upper-body", UP, [(-.017, .0108), (0, .0108), (0, .0142), (.020, .0132), (.185, .0142), (.185, .0108), (.203, .0108)], [(.203, .0073), (-.017, .0073)], BB, WOOD)
    band(f, "upper-cork", UP, [(.187, .0118), (.201, .0118)], OR, CORK, .003)
    f.board("throat-a-key", AK, spoon(-.018, 0, .0085, .016, 0, .0070, .0040), -.0045, .0018, MU, SILVER, on(AK, -.0085, .0018))
    f.board("register-key", RK, spoon(-.046, 0, .0070, .034, 0, .0080, .0040), -.0030, .0024, MU, SILVER, on(RK, -.0080, -.003))
    for i, u in enumerate([.098, .126]):
        disc(f, f"ring-{i + 1}", UP, u, 0, .0095, .0120, .0185, MU, SILVER)
    f.slab("trill-levers", UP, spoon(.050, .0042, .0085, .184, .0042, .0050, .0036), -.0450, -.0395, MU, SILVER, on(UP, -.0190, .0127), world=False)
    disc(f, "csharp-cup", UP, .162, .0040, .0085, .0115, .0180, MU, SILVER)
    lathe(f, "lower-body", LO, [(0, .0162), (.012, .0162), (.018, .0138), (.237, .0155), (.237, .0108), (.255, .0108)], [(.255, .0073), (.018, .0073), (.018, .011), (0, .011)], BB, WOOD)
    band(f, "lower-ring", LO, [(0, .0172), (.011, .0172)], MU, SILVER)
    band(f, "lower-cork", LO, [(.239, .0118), (.253, .0118)], OR, CORK, .005)
    for i, u in enumerate([.046, .082]):
        disc(f, f"ring-{i + 3}", LO, u, 0, .0105, .0125, .0190, MU, SILVER)
    f.board("rh-touches", LO, [(.104, -.0190), (.136, -.0210), (.136, -.0080), (.126, -.0020), (.106, -.0030)], .0050, .0145, MU, SILVER, on(LO, -.0210, .0170))
    for i, u in enumerate([.153, .183, .213]):
        disc(f, f"cup-{i + 1}", LO, u, 0, .0118, .0130, .0205, MU, SILVER)
    f.slab("lh-levers", LO, [(-.008, -.0045), (.180, -.0035), (.180, .0040), (.030, .0050), (.022, .0095), (-.008, .0095)], -.0890, -.0820, MU, SILVER, on(LO, .0150, .0095), world=False)
    f.slab("thumb-rest", LO, [(.056, -.0130), (.090, -.0130), (.090, -.0265), (.078, -.0265), (.074, -.0190), (.056, -.0190)], -.1120, -.0960, MU, SILVER, on(LO, -.0080, -.0130), world=False)
    lathe(f, "bell-body", BE, [(0, .0160), (.022, .0148), (.052, .0172), (.084, .0290), (.101, .0400)], [(.101, .0368), (.084, .0245), (.052, .0125), (0, .0110)], BB, WOOD)
    band(f, "bell-ring", BE, [(0, .0174), (.012, .0174)], MU, SILVER, .023)
    mouth(f, [(.1005, .0376), (.084, .0255), (.052, .0135), (.040, .0120), (.040, .0095), (.052, .0110), (.084, .0230), (.1005, .0352)], [(.1010, 0), (.1010, .0368), (.1016, .0368), (.1016, 0)], (.040, .0118))
    n = len(f.body)
    drawn = decisions(
        ("The double case as a poster of 4.3 mm: teal frame, burnt-orange bed and lining, two cream recesses hooked round their orange tongues; the front one carries the black clarinet with its mustard discs, the back one only the teal swab and tube.", "Das Doppeletui als Plakat von 4,3 mm: petrolfarbener Rahmen, Bett und Futter in Gebranntorange, zwei cremefarbene Mulden, die sich um ihre orangen Zungen haken; die vordere trägt die schwarze Klarinette mit ihren senfgelben Scheiben, die hintere nur Wischtuch und Tube in Petrol."),
        ("Envelope kept. Thickened towards the inside: tray and lid shell from 7 to 12 mm; rings and cups to discs of 17 to 24 mm (true 12 to 17 mm), levers to 7 to 8 mm (true 4 to 5 mm), latches 34 mm wide (true 30 mm), label 96 x 62 mm (true 80 x 50 mm), sticker ghost 38 x 30 mm (true 36 x 24 mm); pen 0.1 mm.", "Hüllmass gehalten. Nach innen verstärkt: Wannen- und Deckelschale von 7 auf 12 mm; Brillen und Deckel zu Scheiben von 17 bis 24 mm (wahr 12 bis 17 mm), Hebel auf 7 bis 8 mm (wahr 4 bis 5 mm), Schlösser 34 mm breit (wahr 30 mm), Etikett 96 x 62 mm (wahr 80 x 50 mm), Schatten des Aufklebers 38 x 30 mm (wahr 36 x 24 mm); Stift 0,1 mm."),
        ("Merged against 1:50: six recesses into two, the trill levers into one spoon, the little-finger levers and touches of the left hand into one bar, tube and cap, beak and tenon. Counted down: rings of the lower joint three to two, corks four to two, barrel rings two to one, scuffs to one large corner. Traces kept: tape, corner, sticker ghost, label.", "Gegenüber 1:50 vereint: sechs Mulden zu zwei, die Trillerhebel zu einem Löffel, Hebel und Drücker des linken kleinen Fingers zu einem Balken, Tube und Kappe, Schnabel und Zapfen. Heruntergezählt: Brillen des Unterstücks von drei auf zwei, Korke von vier auf zwei, Fässchenringe von zwei auf einen, Schürfungen auf eine grosse Ecke. Behaltene Spuren: Band, Ecke, Schatten des Aufklebers, Etikett."),
        ("Tone holes, rods, G sharp key, worn touches, polished wood, bite marks, paper scrap, label number, swab fold, hinges, hasps, ligature screws.", "Tonlöcher, Stangen, Gis-Klappe, blanke Drücker, blankes Holz, Bissspuren, Papierrest, Etikettnummer, Tuchfalte, Scharniere, Überfallen, Ligaturschrauben."))
    modelled = decisions(
        (f"{n} unlit solids, one per drawn part, on the same bones as the drawing.", f"{n} unbeleuchtete Volumen, eines je gezeichnetem Teil, an denselben Knochen wie die Zeichnung."),
        ("Tray and lid are hollow boxes of 12 mm panels round a bed with two through recesses; barrel, joints and bell are hollow lathe work.", "Wanne und Deckel sind hohle Kästen aus 12-mm-Platten um ein Bett mit zwei durchgehenden Mulden; Fässchen, Stücke und Becher sind hohle Drechselarbeit."),
        ("Keys are extruded plates of 5 to 10 mm; the bell keeps a burnt-orange inner skin of 2.5 mm and a dark throat; label, ghost and scuffed corner are plates 1.5 to 3 mm proud.", "Klappen sind extrudierte Platten von 5 bis 10 mm; der Becher behält eine gebranntorange Innenhaut von 2,5 mm und einen dunklen Schlund; Etikett, Schatten und abgestossene Ecke sind Platten, die 1,5 bis 3 mm vorstehen."),
        ("The parts omitted from the drawing have no solid.", "Die in der Zeichnung weggelassenen Teile haben kein Volumen."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.1)
    leaf(f, "bottom", rect(-.2125, .2125, -.145, .145), 0, .008, TE, SHELL, rank(-.145, .2125, .008))
    for tag, z0, z1 in [("front", -.145, -.127), ("back", .127, .145)]:
        f.slab(f"wall-{tag}", C, [(-.2125, .008), (.2125, .008), (.2125, .062), (-.2125, .062)], z0, z1, TE, SHELL, rank(z0, .2125, .062))
    for tag, x0, x1 in [("left-end", -.2125, -.1945), ("right-end", .1945, .2125)]:
        leaf(f, f"wall-{tag}", rect(x0, x1, -.127, .127), .008, .062, TE, SHELL, rank(-.127, x1, .062))
    leaf(f, "pad", rect(-.1945, .1945, -.127, .127), .008, .012, CR, PLUSH, rank(-.127, .1945, .012))
    leaf(f, "bed-bar", rect(-.1945, .1945, -.004, .036), .012, .036, OR, PLUSH, rank(-.004, .1945, .036))
    for i, x in enumerate([-.125, .125]):
        f.slab(f"latch-{i + 1}", C, [(x - .022, .026), (x + .022, .026), (x + .022, .062), (x - .022, .062)], -.151, -.145, MU, STEEL, rank(-.151, x + .022, .0621))
    f.slab("handle-lug", C, [(-.055, .019), (.055, .019), (.055, .049), (-.055, .049)], -.175, -.145, BB, LEATHER, rank(-.175, .055, .049))
    f.slab("handle-tape", C, [(-.026, .018), (.024, .018), (.024, .050), (-.026, .050)], -.1765, -.147, OR, TAPE, rank(-.1765, .024, .050))
    leaf(f, "swab", rect(-.186, -.098, .054, .114), .012, .034, TE, SWAB, rank(.054, -.098, .034))
    f.board("lid-top", L, [(0, -.29), (.425, -.29), (.425, 0), (0, 0)], .027, .045, TE, SHELL, (2.80, .2125, .335))
    f.board("lid-rim-front", L, [(0, -.29), (.425, -.29), (.425, -.272), (0, -.272)], 0, .027, TE, SHELL, (2.855, .2125, .342))
    f.board("lid-rim-back", L, [(0, -.018), (.425, -.018), (.425, 0), (0, 0)], 0, .027, TE, SHELL, (2.855, .2125, .079))
    for tag, u0, u1 in [("left-end", 0, .018), ("right-end", .407, .425)]:
        f.board(f"lid-rim-{tag}", L, [(u0, -.272), (u1, -.272), (u1, -.018), (u0, -.018)], 0, .027, TE, SHELL, (2.855, u1 - .2125, .338))
    f.board("lid-lining", L, [(.018, -.272), (.407, -.272), (.407, -.018), (.018, -.018)], .017, .027, OR, PLUSH, (2.82, .1945, .3365))
    f.board("inventory-label", L, [(.270, -.222), (.382, -.222), (.382, -.144), (.270, -.144)], .012, .017, CR, PAPER, (2.83, .1695, .337))

    f.limb("mouthpiece-body", MP, [(0, -.0060, .0045, .0085, 3), (.040, 0, .0140, .0140, 2), (.089, 0, .0150, .0150, 2)], BB, EBONITE, on(MP, -.0150, .0150))
    band(f, "ligature", MP, [(.022, .0140), (.058, .0158)], MU, SILVER)
    f.turned("barrel-body", BR, [(0, 0), (0, .0160), (.0325, .0178), (.065, .0160), (.065, 0)], BB, WOOD, on(BR, -.0178, .0178))
    f.turned("upper-body", UP, [(0, 0), (0, .0140), (.185, .0150), (.185, 0)], BB, WOOD, on(UP, -.0150, .0150))
    f.board("upper-keys", UP, [(.036, -.0060), (.100, -.0060), (.100, -.0095), (.170, -.0095), (.170, .0095), (.100, .0095), (.100, .0060), (.036, .0060)], .0090, .0185, MU, SILVER, on(UP, -.0095, .0185))
    f.turned("lower-body", LO, [(0, 0), (0, .0165), (.014, .0145), (.237, .0155), (.237, 0)], BB, WOOD, on(LO, -.0165, .0165))
    f.board("lower-rings", LO, [(.030, -.0085), (.106, -.0085), (.106, .0085), (.030, .0085)], .0090, .0185, MU, SILVER, on(LO, -.0085, .0185))
    f.board("lower-cups", LO, [(.138, -.0125), (.224, -.0125), (.224, .0125), (.138, .0125)], .0080, .0195, MU, SILVER, on(LO, -.0125, .0195))
    lathe(f, "bell-body", BE, [(0, .0160), (.034, .0155), (.076, .0250), (.101, .0400)], [(.101, .0350), (.076, .0190), (.034, .0110), (0, .0110)], BB, WOOD)
    mouth(f, [(.1000, .0365), (.076, .0205), (.050, .0135), (.050, .0085), (.076, .0155), (.1000, .0315)], [(.1010, 0), (.1010, .0350), (.1016, .0350), (.1016, 0)])
    n = len(f.body)
    drawn = decisions(
        ("2.1 mm of case: a teal frame round a cream floor with one burnt-orange bar; before the bar the black pieces with three mustard key blocks and the bell, behind it an empty field with the teal swab; the lid shows its orange lining and the cream label.", "2,1 mm Etui: ein petrolfarbener Rahmen um einen cremefarbenen Boden mit einem gebranntorangen Balken; davor die schwarzen Teile mit drei senfgelben Klappenblöcken und der Becher, dahinter ein leeres Feld mit dem petrolfarbenen Wischtuch; der Deckel zeigt sein oranges Futter und das cremefarbene Etikett."),
        ("Envelope kept. Widened: tray and lid shell from 7 to 18 mm (inwards), label to 112 x 78 mm, latches to 44 mm, key blocks 12 to 25 mm across the wood, handle a lug of 30 mm as in the realistic asset; pen 0.1 mm.", "Hüllmass gehalten. Verbreitert: Wannen- und Deckelschale von 7 auf 18 mm (nach innen), Etikett auf 112 x 78 mm, Schlösser auf 44 mm, Klappenblöcke 12 bis 25 mm quer über dem Holz, der Griff eine Lasche von 30 mm wie im realistischen Objekt; Stift 0,1 mm."),
        ("Merged against 1:100: the bed into one bar between the full and the empty half, all keys into three blocks (upper joint, rings and cups of the lower joint), grip and posts into the lug, tenons into the bodies. Traces kept: tape and label.", "Gegenüber 1:100 vereint: das Bett zu einem Balken zwischen voller und leerer Hälfte, alle Klappen zu drei Blöcken (Oberstück, Brillen und Deckel des Unterstücks), Griff und Stege zur Lasche, Zapfen in die Körper. Behaltene Spuren: Band und Etikett."),
        ("Reed, corks, rings of the parts, register and A key as own figures, levers, thumb rest, dark throat of the bell, sticker ghost, scuffs, grease tube.", "Blatt, Korke, Ringe der Teile, Überblas- und A-Klappe als eigene Figuren, Hebel, Daumenhalter, dunkler Schlund des Bechers, Schatten des Aufklebers, Schürfungen, Fetttube."))
    modelled = decisions(
        (f"{n} unlit solids: an open tray, an open lid and five turned parts, one solid per drawn part.", f"{n} unbeleuchtete Volumen: eine offene Wanne, ein offener Deckel und fünf gedrechselte Teile, ein Volumen je gezeichnetem Teil."),
        ("Tray and lid are hollow boxes of 18 mm panels; the bell is hollow with a wall of 5 mm at the rim, the other parts are solid lathe work of 28 to 36 mm.", "Wanne und Deckel sind hohle Kästen aus 18-mm-Platten; der Becher ist hohl mit 5 mm Wand am Rand, die übrigen Teile sind volle Drechselarbeit von 28 bis 36 mm."),
        ("Key blocks sink into the wood and stand 3.5 to 4 mm proud; the bell keeps a burnt-orange inner skin.", "Die Klappenblöcke sinken ins Holz und stehen 3,5 bis 4 mm vor; der Becher behält eine gebranntorange Innenhaut."),
        ("The parts omitted from the drawing have no solid.", "Die in der Zeichnung weggelassenen Teile haben kein Volumen."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.1)
    leaf(f, "floor", rect(-.2125, .2125, -.145, .145), 0, .010, TE, SHELL, rank(-.145, .2125, .010))
    leaf(f, "pad", rect(-.1825, .1825, -.117, .115), .010, .030, CR, PLUSH, rank(-.117, .1825, .030))
    for tag, z0, z1 in [("front", -.145, -.117), ("back", .115, .145)]:
        f.slab(f"wall-{tag}", C, [(-.2125, .010), (.2125, .010), (.2125, .078), (-.2125, .078)], z0, z1, TE, SHELL, rank(z0, .2125, .078))
    for tag, x0, x1 in [("left-end", -.2125, -.1825), ("right-end", .1825, .2125)]:
        leaf(f, f"wall-{tag}", rect(x0, x1, -.117, .115), .010, .078, TE, SHELL, rank(-.117, x1, .078))
    leaf(f, "handle-lug", rect(-.055, .055, -.177, -.145), 0, .075, BB, LEATHER, rank(-.177, .055, .075))
    f.board("lid-slab", L, [(0, -.29), (.425, -.29), (.425, 0), (0, 0)], -.030, .045, TE, SHELL, (2.80, .2125, .350))
    f.board("lid-lining", L, [(.045, -.255), (.380, -.255), (.380, -.045), (.045, -.045)], -.034, -.030, OR, PLUSH, (2.82, .1675, .351))

    f.limb("mouthpiece-body", MP, [(0, .0127, .0300, .0300, 4), (.050, .0127, .0375, .0375, 4), (.089, .0127, .0375, .0375, 4)], BB, EBONITE, on(MP, -.0375, .0502))
    f.limb("ligature", MP, [(.022, .0127, .0378, .0378, 4), (.058, .0127, .0378, .0378, 4)], MU, SILVER, on(MP, -.0378, .0505))
    f.limb("barrel-body", BR, [(-.005, .0097, .0375, .0375, 4), (.070, .0097, .0375, .0375, 4)], BB, WOOD, on(BR, -.0375, .0472))
    f.limb("upper-body", UP, [(0, .01325, .0375, .0375, 4), (.185, .01325, .0375, .0375, 4)], BB, WOOD, on(UP, -.0375, .05075))
    f.board("upper-keys", UP, [(.040, -.016), (.160, -.016), (.160, .016), (.040, .016)], .040, .0515, MU, SILVER, on(UP, -.016, .0515))
    f.limb("lower-body", LO, [(0, .0103, .0375, .0375, 4), (.237, .0103, .0375, .0375, 4)], BB, WOOD, on(LO, -.0375, .0478))
    f.board("lower-keys", LO, [(.050, .000), (.215, .000), (.215, .030), (.050, .030)], .036, .0485, MU, SILVER, on(LO, 0, .0485))
    f.limb("bell-body", BE, [(0, 0, .0380, .0380, 4), (.050, 0, .0420, .0420, 4), (.0985, 0, .0500, .0500, 4)], BB, WOOD, on(BE, -.050, .050))
    f.limb("bell-mouth", BE, [(.0985, 0, .0420, .0420, 4), (.101, 0, .0420, .0420, 4)], OR, WOOD, (3.05, .2, .06))
    n = len(f.body)
    drawn = decisions(
        ("0.9 mm of case: a teal frame and an open teal lid with an orange field, in the frame black blocks with a mustard band and two mustard strokes before an empty cream strip, the black bell higher than the rim.", "0,9 mm Etui: ein petrolfarbener Rahmen und ein offener petrolfarbener Deckel mit orangem Feld, im Rahmen schwarze Blöcke mit einem senfgelben Band und zwei senfgelben Strichen vor einem leeren cremefarbenen Streifen, der schwarze Becher höher als der Rand."),
        ("Widened exactly as the realistic asset states it: tray 78 mm high (62), lid 75 mm thick (45), every part 75 mm across (29 to 36), barrel 75 mm long (65), bell 100 mm (80). The tray walls are 28 to 30 mm (true 7 mm), the key strokes 30 to 32 mm, the ligature 36 mm long (22); pen 0.1 mm.", "Verbreitert genau wie im realistischen Objekt angegeben: Wanne 78 mm hoch (62), Deckel 75 mm stark (45), jedes Teil 75 mm quer (29 bis 36), Fässchen 75 mm lang (65), Becher 100 mm (80). Die Wannenwände sind 28 bis 30 mm stark (wahr 7 mm), die Klappenstriche 30 bis 32 mm, die Ligatur 36 mm lang (22); Stift 0,1 mm."),
        ("Merged against 1:200: lid top, rims and lining into a slab with one inlay, all keys into one stroke per joint, handle without tape.", "Gegenüber 1:200 vereint: Deckelplatte, Ränder und Futter zu einer Platte mit einer Einlage, alle Klappen zu einem Strich je Stück, Griff ohne Band."),
        ("Bed bar, latches, swab, label, the hollow of lid and bell and every trace of use.", "Bettbalken, Schlösser, Wischtuch, Etikett, die Höhlung von Deckel und Becher und alle Gebrauchsspuren."))
    modelled = decisions(
        (f"{n} unlit solids: an open tray, a lid slab and five rounded blocks that move on their own bones.", f"{n} unbeleuchtete Volumen: eine offene Wanne, eine Deckelplatte und fünf gerundete Blöcke, die sich an ihren eigenen Knochen bewegen."),
        ("The tray stays open with a cream floor 30 mm above the ground; the parts are lofts with a rounded square section, the bell flares from 76 to 100 mm.", "Die Wanne bleibt offen mit einem cremefarbenen Boden 30 mm über dem Grund; die Teile sind Lofts mit gerundetem quadratischem Querschnitt, der Becher weitet sich von 76 auf 100 mm."),
        ("The lower joint reaches 25 mm into the front wall because of its widening; the bell is closed by an orange mouth plate of 2.5 mm.", "Das Unterstück reicht wegen seiner Verbreiterung 25 mm in die Vorderwand; den Becher schliesst eine orange Mündungsplatte von 2,5 mm."),
        ("The parts omitted from the drawing have no solid.", "Die in der Zeichnung weggelassenen Teile haben kein Volumen."))
    f.write(drawn, modelled)


for scale in (s50, s100, s200, s500):
    scale()
