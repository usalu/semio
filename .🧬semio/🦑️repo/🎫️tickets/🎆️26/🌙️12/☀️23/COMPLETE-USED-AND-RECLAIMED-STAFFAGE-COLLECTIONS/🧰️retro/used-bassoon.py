"""🎶️ Retro: used bassoon in four joints with bocal and seat strap in its open case, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/used-bassoon.md
"""
import math
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, arc, cross, decisions, pts, unit
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-24"

SLUG, FOLDER = "used-bassoon", "🪑️objects/used-bassoon"
C, LID, HI, HA, BO, BK, WI, LO, LK, BE, CR_, ST, SE = "case", "lid", "hinge", "handle", "boot", "boot-key", "wing", "long", "long-key", "bell", "bocal", "strap", "strap-end"
MAPLE, WORN, NS, RING, SHELL, SCUFF, PLUSH, LEATHER, STEEL, TAPE, PAPER = "maple-varnished", "maple-worn", "nickel-silver-tarnished", "plastic-ring-yellowed", "leathercloth-plywood", "leathercloth-scuffed", "plush-lining", "leather-worn", "nickel-steel", "cloth-tape", "paper-label"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
SEAT = {BO: (.0445, .005, .125), BK: (.0735, .005, .125), WI: (.044, .072, .180), LO: (.0395, .130, .285), LK: (.0655, .130, .285), BE: (.049, -.075, .005), CR_: (.0235, -.150, .335), ST: (.018, -.139, -.050), SE: (.020, -.139, -.050)}
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used bassoon: a teal case with a cream bed cut into black troughs and a burnt-orange lid lining, four lathe-turned joints whose inks alternate between burnt orange and mustard, keys in the ink of the neighbouring joint, a mustard crook, a teal seat strap and the pale ring of the bell.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig des gebrauchten Fagotts gezeichnet: ein petrolfarbener Koffer mit cremefarbenem Bett, in das schwarze Mulden geschnitten sind, und gebranntorangem Deckelfutter, vier gedrechselte Teile, deren Farben zwischen Gebranntorange und Senf wechseln, Klappen in der Farbe des Nachbarteils, ein senfgelber S-Bogen, ein petrolfarbener Sitzgurt und der helle Ring des Schallstücks."}


def rank(near, ahead, top):
    """🧭️ Paint order of a case part: elevation by its near (lowest lateral) face, front by its forward face, plan by its top."""
    return (3 - near, ahead, top)


def on(bone, near, top, over=0.0):
    """🧭️ Paint order of an instrument part from its near side (lateral) and its top (thumb side) in the frame of its bone; `over` lifts a part of the finger side above its body in the elevation."""
    y, z, x = SEAT[bone]
    return (3 - z - near + over, x + .05 * abs(top) + over * .1, y + top)


def rect(x0, x1, z0, z1):
    return [(x0, z0), (x1, z0), (x1, z1), (x0, z1)]


def leaf(f, id, points, y0, y1, ink, material, z):
    """🧳️ A level plate of the case: world plan outline between two heights."""
    f.board(id, C, [(x + .35, w) for x, w in points], y0, y1, ink, material, z)


def bed(f, outline, holes, y0, y1, z):
    """🛏️ The plush bed: a level plate with troughs cut right through it."""
    ring, cuts = [(x + .35, w) for x, w in outline], [[(x + .35, w) for x, w in h] for h in holes]
    d = " ".join("M" + " L".join(f"{u:.4f} {w:.4f}" for u, w in loop) + " Z" for loop in [ring] + [h[::-1] for h in cuts])
    f.shape(kit.VIEWS, {**f.base("bed", C, CR, z), "kind": "path", "d": d, "solid": {"kind": "extruded", "sweep": "v", "z0": y0, "z1": y1}})
    f.solid("bed", "extrude", C, CR, PLUSH, "body", {"profile": pts([(w, u) for u, w in ring]), "plane": "zx", "from": y0, "to": y1, "holes": [pts([(w, u) for u, w in h]) for h in cuts]})


def lathe(f, id, bone, outer, inner, ink, material, over=0.0, role="body"):
    """🏺️ A hollow turned part: outer half profile, inner half profile back to the start; the drawing takes the outer one."""
    r = max(r for _, r in outer) + over
    f.turned(id, bone, [(outer[0][0], 0)] + outer + [(outer[-1][0], 0)], ink, material, on(bone, -r, r), role, d3=False)
    f.turned(id, bone, outer + inner, ink, material, 0, views=())


def solid(f, id, bone, profile, ink, material, over=0.0, role="body"):
    """🪵️ A full turned part or a ring over it."""
    r = max(r for _, r in profile) + over
    f.turned(id, bone, [(profile[0][0], 0)] + profile + [(profile[-1][0], 0)], ink, material, on(bone, -r, r), role)


def key(f, id, bone, outline, v0, v1, ink, material=NS, role="body"):
    """🔘️ A key, a cup or a worn spot as a plate on the thumb side (v above 0) or the finger side (v below 0)."""
    near = min(w for _, w in outline)
    f.board(id, bone, outline, v0, v1, ink, material, on(bone, near, v1, .09) if v1 < 0 else on(bone, near, v1), role)


def spoon(u0, w0, r0, u1, w1, r1, h):
    """🥄️ Outline of a key: a cup of radius r0, a lever of half width h and a touch of radius r1."""
    a, b = math.degrees(math.asin(h / r0)), math.degrees(math.asin(h / r1))
    return arc(u0, w0, r0, r0, a, 360 - a, 10) + arc(u1, w1, r1, r1, 180 + b, 540 - b, 10)


def crook(f, id, bone, origin, stations, ink, material, z, **kw):
    """🪝️ A bent tube lying level: (ahead, left, radius) from `origin`, every section upright and mitred so that no bend pinches."""
    runs = [unit((b[0] - a[0], 0, b[1] - a[1])) for a, b in zip(stations, stations[1:])]
    sections = []
    for (x, w, r), before, after in zip(stations, runs[:1] + runs, runs + runs[-1:]):
        along = unit([p + q for p, q in zip(before, after)])
        sections.append(f.section(bone, (origin[0] + x, origin[1], origin[2] + w), r, r / max(.7, sum(p * q for p, q in zip(along, after))), 2, (0, 1, 0), cross(along, (0, 1, 0))))
    f._loft(id, bone, sections, ink, material, z, "body", kit.VIEWS, True, kw)


def mouth(f, r, depth):
    """📣️ The dark bore behind the pale ring: a disc over the mouth in the drawing, a plug deep in the hollow bell in the body."""
    f.turned("bell-bore", BE, [(.3401, 0), (.3401, r), (.3405, r), (.3405, 0)], BB, MAPLE, (3.105, .008, .0805), d3=False)
    f.turned("bell-bore", BE, [(depth, 0), (depth, r), (depth + .004, r), (depth + .004, 0)], BB, MAPLE, 0, views=())


def s50():
    f = Fig(SLUG, FOLDER, 50, pen=.13)
    leaf(f, "bottom", [(-.35, -.160), (-.340, -.170), (.340, -.170), (.35, -.160), (.35, .160), (.340, .170), (-.340, .170), (-.35, .160)], 0, .008, TE, SHELL, rank(-.170, .35, .008))
    for tag, z0, z1 in [("front", -.170, -.162), ("back", .162, .170)]:
        f.slab(f"wall-{tag}", C, [(-.35, .018), (-.340, .008), (.340, .008), (.35, .018), (.35, .090), (-.35, .090)], z0, z1, TE, SHELL, rank(z0, .35, .090))
    for tag, x0, x1 in [("left-end", -.35, -.342), ("right-end", .342, .35)]:
        leaf(f, f"wall-{tag}", rect(x0, x1, -.162, .162), .008, .090, TE, SHELL, rank(-.162, x1, .090))
    leaf(f, "trough", rect(-.342, .342, -.162, .162), .008, .0165, BB, PLUSH, rank(-.162, .342, .0165))
    bed(f, [(-.342, -.162), (-.335, -.162), (-.335, -.1160), (-.322, -.1130), (-.180, -.1130), (-.170, -.1160), (-.030, -.1160), (-.030, -.162), (.342, -.162), (.342, .162), (-.342, .162)], [
        [(-.339, -.103), (-.332, -.108), (.006, -.108), (.013, -.102), (.013, -.048), (.006, -.042), (-.332, -.042), (-.339, -.047)],
        [(-.327, -.026), (-.318, -.031), (.123, -.031), (.132, -.025), (.132, .035), (.123, .041), (-.318, .041), (-.327, .036)],
        [(-.339, .058), (-.300, .053), (-.140, .050), (-.120, .049), (.080, .049), (.100, .052), (.178, .053), (.186, .058), (.186, .086), (.178, .091), (.100, .092), (.080, .094), (-.120, .094), (-.140, .093), (-.300, .091), (-.339, .086)],
        [(-.339, .112), (-.300, .107), (.255, .104), (.262, .111), (.290, .111), (.290, .149), (.262, .149), (.255, .157), (-.300, .153), (-.339, .148)],
        [(.158, -.150), (.166, -.158), (.262, -.158), (.312, -.138), (.337, -.090), (.337, -.045), (.316, .000), (.276, .032), (.236, .046), (.212, .040), (.212, .015), (.244, .000), (.284, -.034), (.300, -.070), (.290, -.108), (.258, -.134), (.166, -.138), (.158, -.142)]], .0165, .034, rank(-.162, .342, .034))
    for i, x in enumerate([-.200, .200]):
        f.slab(f"latch-{i + 1}", C, [(x - .013, .056), (x + .013, .056), (x + .020, .090), (x - .020, .090)], -.177, -.170, MU, STEEL, rank(-.177, x + .020, .0901))
        f.path(f"hinge-{i + 1}", HI, [(x - .032, .090, .170, .006), (x + .032, .090, .170, .006)], MU, STEEL, rank(.164, x + .032, .096))
        f.board(f"hasp-{i + 1}", LID, [(.340, x - .020), (.347, x - .020), (.347, x + .020), (.340, x + .020)], 0, .022, MU, STEEL, (2.857, x + .020, .432))
    for i, x in enumerate([-.066, .050]):
        f.slab(f"handle-post-{i + 1}", HA, rect(x, x + .016, .057, .073), -.193, -.170, MU, STEEL, rank(-.193, x + .016, .073))
    f.path("handle-grip", HA, [(-.064, .065, -.1905, .0058), (-.044, .065, -.1905, .0078), (0, .065, -.1905, .0084), (.044, .065, -.1905, .0078), (.064, .065, -.1905, .0058)], BB, LEATHER, rank(-.199, .064, .0734))
    f.path("handle-tape", HA, [(-.032, .065, -.1905, .0092), (-.010, .065, -.1905, .0095), (.014, .065, -.1905, .0092)], OR, TAPE, rank(-.200, .014, .0745))
    f.slab("scuffed-corner-1", C, [(-.349, .0175), (-.340, .0085), (-.270, .0085), (-.282, .017), (-.305, .020), (-.318, .034), (-.336, .040), (-.349, .052)], -.1715, -.170, MU, SCUFF, rank(-.1715, -.270, .052))
    f.slab("scuffed-corner-2", C, [(.349, .0175), (.340, .0085), (.292, .0085), (.300, .018), (.322, .022), (.332, .036), (.349, .040)], -.1715, -.170, MU, SCUFF, rank(-.1715, .349, .040))
    leaf(f, "scuffed-end", rect(.35, .3512, -.156, -.096), .010, .040, MU, SCUFF, rank(-.156, .3512, .040))
    f.slab("sticker-ghost", C, [(-.150, .030), (-.096, .025), (-.091, .066), (-.145, .071)], -.1714, -.170, OR, SCUFF, rank(-.1714, -.091, .071))
    f.slab("depot-sticker", C, [(.076, .025), (.158, .028), (.156, .066), (.143, .073), (.074, .070)], -.1716, -.170, CR, PAPER, rank(-.1716, .158, .073))
    f.slab("depot-number", C, [(.087, .052), (.140, .054), (.1395, .063), (.0865, .061)], -.1728, -.1716, BB, PAPER, rank(-.1728, .140, .063))
    f.slab("depot-stripe", C, [(.088, .034), (.148, .036), (.1475, .044), (.0875, .042)], -.1728, -.1716, OR, PAPER, rank(-.1728, .148, .044))

    f.board("lid-top", LID, [(0, -.35), (.332, -.35), (.340, -.342), (.340, .342), (.332, .35), (0, .35)], .042, .050, TE, SHELL, (2.80, .35, .416))
    f.board("lid-rim-front", LID, rect(.332, .340, -.35, .35), 0, .042, TE, SHELL, (2.855, .35, .426))
    f.board("lid-rim-back", LID, rect(0, .008, -.35, .35), 0, .042, TE, SHELL, (2.855, .35, .098))
    for tag, a, b in [("left-end", -.35, -.342), ("right-end", .342, .35)]:
        f.board(f"lid-rim-{tag}", LID, rect(.008, .332, a, b), 0, .042, TE, SHELL, (2.855, b, .422))
    f.board("lid-lining", LID, rect(.008, .332, -.342, .342), .030, .042, OR, PLUSH, (2.82, .342, .4205))
    f.board("pressed-long", LID, [(.044, -.290), (.052, -.302), (.064, -.302), (.084, -.250), (.088, .230), (.074, .262), (.052, .262), (.044, .248)], .0285, .030, MU, PLUSH, (2.83, .262, .4206))
    f.board("pressed-boot", LID, [(.152, -.300), (.164, -.316), (.198, -.316), (.212, -.302), (.216, .096), (.204, .112), (.166, .112), (.154, .098)], .0285, .030, MU, PLUSH, (2.83, .112, .4207))
    for i, (a, b) in enumerate([(-.349, -.292), (.284, .349)]):
        f.board(f"lid-scuff-{i + 1}", LID, [(.340, a), (.3412, a), (.3412, b), (.340, b)], .002, .040, MU, SCUFF, (2.8551, b, .4265))

    f.limb("boot-body", BO, [(.036, 0, .0228, .0318, 2.3), (.090, 0, .0216, .0304, 2.3), (.230, 0, .0208, .0294, 2.3), (.360, 0, .0218, .0306, 2.3), (.428, 0, .0230, .0320, 2.3)], OR, MAPLE, on(BO, -.032, .0230))
    f.limb("boot-cap", BO, [(0, 0, .0170, .0250, 2.3), (.008, 0, .0245, .0335, 2.3), (.030, 0, .0245, .0335, 2.3), (.040, 0, .0232, .0322, 2.3)], MU, NS, on(BO, -.0335, .0245))
    f.limb("boot-band", BO, [(.420, 0, .0234, .0324, 2.3), (.428, 0, .0245, .0335, 2.3), (.445, 0, .0245, .0335, 2.3)], MU, NS, on(BO, -.0335, .0245))
    for tag, w, r in [("wing", .0145, .0125), ("long", -.0145, .0135)]:
        f.limb(f"boot-socket-{tag}", BO, [(.440, 0, r, r, 2, w), (.4458, 0, r, r, 2, w)], BB, MAPLE, on(BO, w - r, .0100))
    f.board("boot-eye", BO, [(-.012, -.006), (-.007, -.009), (.004, -.009), (.004, .009), (-.007, .009), (-.012, .006)], -.0035, .0035, MU, NS, on(BO, -.009, .0035))
    key(f, "worn-thumb-wood", BO, [(.140, -.016), (.148, -.020), (.182, -.018), (.188, -.006), (.182, .010), (.148, .011), (.139, .004)], .0170, .0232, CR, WORN)
    key(f, "boot-key-b-flat", BO, spoon(.204, -.012, .0095, .236, -.004, .0060, .0032), .0170, .0262, MU)
    key(f, "boot-key-f-sharp", BO, spoon(.262, .004, .0065, .296, -.010, .0100, .0032), .0170, .0264, MU)
    f.limb("boot-rod-thumb", BO, [(.066, .0225, .0034, .0034, 2, .0200), (.336, .0225, .0034, .0034, 2, .0200)], MU, NS, on(BO, .0166, .0259), slender=True)
    key(f, "worn-finger-wood", BO, [(.146, -.010), (.158, -.017), (.262, -.018), (.276, -.008), (.272, .012), (.258, .019), (.160, .017), (.147, .009)], -.0232, -.0170, CR, WORN)
    key(f, "boot-key-f", BO, spoon(.084, .004, .0135, .124, -.012, .0095, .0034), -.0275, -.0170, MU)
    key(f, "boot-key-g", BO, spoon(.292, .009, .0070, .318, .005, .0120, .0034), -.0275, -.0170, MU)
    f.limb("boot-rod-finger", BO, [(.066, -.0220, .0034, .0034, 2, -.0222), (.336, -.0220, .0034, .0034, 2, -.0222)], MU, NS, on(BO, -.0256, -.0186, .09), slender=True)
    key(f, "pancake-saddle", BO, rect(.127, .143, -.008, .008), .0180, .0285, MU)
    key(f, "pancake-key", BK, spoon(-.035, 0, .0165, .003, 0, .0065, .0040), -.0020, .0036, MU)

    solid(f, "wing-body", WI, [(0, .0175), (.012, .0175), (.024, .0160), (.150, .0162), (.400, .0148), (.448, .0136), (.456, .0136)], MU, MAPLE)
    solid(f, "wing-tenon", WI, [(-.035, .0125), (0, .0125)], CR, WORN, role="detail")
    f.limb("wing-flare", WI, [(.160, -.0040, .0095, .0115, 2), (.210, -.0110, .0145, .0170, 2), (.265, -.0118, .0142, .0175, 2), (.335, -.0110, .0145, .0170, 2), (.405, -.0040, .0095, .0115, 2)], MU, MAPLE, on(WI, -.0174, .0161, .002))
    solid(f, "wing-ring", WI, [(.454, .0145), (.458, .0162), (.476, .0162), (.480, .0150)], OR, NS, .0004)
    for i, (u, w) in enumerate([(.232, -.004), (.279, 0), (.326, .004)]):
        key(f, f"wing-hole-{i + 1}", WI, arc(u, w, .0062, .0062, n=12), -.0268, -.0225, BB, WORN)
    key(f, "worn-wing-wood", WI, [(.046, -.010), (.056, -.012), (.150, -.0105), (.158, 0), (.150, .0105), (.056, .012), (.046, .010)], .0100, .0171, CR, WORN)
    key(f, "wing-key-a", WI, spoon(.074, -.005, .0085, .104, .001, .0055, .0028), .0120, .0212, OR)
    key(f, "wing-key-d", WI, arc(.134, .003, .0085, .0085, n=12), .0120, .0212, OR)
    f.limb("wing-rod", WI, [(.142, .0190, .0032, .0032, 2, .0060), (.462, .0180, .0032, .0032, 2, .0060)], OR, NS, on(WI, .0028, .0222), slender=True)
    key(f, "wing-key-whisper", WI, arc(.460, .004, .0080, .0080, n=12), .0140, .0224, BB)

    solid(f, "long-body", LO, [(0, .0188), (.012, .0188), (.026, .0172), (.260, .0184), (.520, .0200), (.540, .0215), (.555, .0215)], OR, MAPLE)
    solid(f, "long-tenon-1", LO, [(-.035, .0145), (0, .0145)], CR, WORN, role="detail")
    solid(f, "long-tenon-2", LO, [(.555, .0155), (.585, .0155)], CR, WORN, role="detail")
    key(f, "long-key-b", LO, spoon(.062, -.005, .0095, .100, .004, .0070, .0030), .0120, .0232, MU)
    key(f, "long-key-c", LO, arc(.128, .003, .0095, .0095, n=12), .0120, .0232, MU)
    key(f, "long-cup-c", LO, arc(.400, .001, .0135, .0135, n=14), .0130, .0248, MU)
    key(f, "long-cup-b", LO, arc(.490, -.001, .0150, .0150, n=14), .0130, .0256, MU)
    f.limb("long-rod-1", LO, [(.070, .0205, .0033, .0033, 2, -.0142), (.490, .0225, .0033, .0033, 2, -.0142)], MU, NS, on(LO, -.0175, .0258), slender=True)
    f.limb("long-rod-2", LO, [(.128, .0205, .0033, .0033, 2, .0146), (.400, .0215, .0033, .0033, 2, .0146)], MU, NS, on(LO, .0113, .0248), slender=True)
    key(f, "worn-palm-wood", LO, [(.142, -.006), (.154, -.013), (.246, -.013), (.258, -.004), (.246, .006), (.154, .006)], -.0194, -.0120, CR, WORN)
    key(f, "low-d-saddle", LO, rect(.292, .308, -.008, .008), .0140, .0255, MU)
    key(f, "low-d-key", LK, spoon(-.140, 0, .0110, -.050, 0, .0130, .0036), -.0030, .0036, MU)
    key(f, "low-d-arm", LK, rect(-.040, .004, -.0036, .0036), -.0030, .0038, MU)

    lathe(f, "bell-body", BE, [(0, .0238), (.006, .0252), (.022, .0252), (.030, .0232), (.120, .0226), (.240, .0252), (.316, .0288)], [(.316, .0195), (0, .0155)], MU, MAPLE)
    lathe(f, "bell-ring", BE, [(.314, .0298), (.319, .0310), (.334, .0310), (.340, .0298)], [(.340, .0210), (.314, .0200)], CR, RING, .0004, "detail")
    mouth(f, .0208, .322)
    key(f, "bell-key-b-flat", BE, spoon(.012, 0, .0070, .105, 0, .0165, .0036), .0205, .0296, OR)
    crook(f, "bocal", CR_, (.19, .0235, -.15), [(-.020, 0, .0068), (.045, .001, .0066), (.082, .009, .0062), (.112, .027, .0058), (.131, .055, .0055), (.137, .086, .0052), (.127, .118, .0049), (.105, .144, .0046), (.075, .166, .0043), (.040, .183, .0042)], MU, NS, on(CR_, 0, .0068))
    f.board("strap", ST, rect(0, .250, -.0212, .0212), 0, .002, TE, LEATHER, (2.790, -.050, .020))
    f.board("strap-end", SE, [(0, -.0212), (.236, -.0212), (.250, -.008), (.250, .008), (.236, .0212), (0, .0212)], -.0030, 0, TE, LEATHER, (2.792, -.049, .023))
    f.board("strap-shine", SE, [(.026, -.004), (.036, -.013), (.124, -.013), (.136, -.004), (.136, .004), (.124, .013), (.036, .013), (.026, .004)], -.0042, -.0030, MU, SCUFF, (2.794, -.048, .0242))
    crook(f, "strap-hook", SE, (-.05, .0215, -.139), [(-.240, 0, .0032), (-.264, 0, .0032), (-.275, .004, .0032), (-.276, .012, .0032), (-.266, .016, .0032)], MU, STEEL, (2.796, -.047, .0247))
    n = len(f.body)
    drawn = decisions(
        ("An open teal case 14 mm long on paper, its cream bed cut into black troughs like a stencil. In them lie four turned joints in alternating inks: burnt-orange boot and long joint, mustard wing and bell, each with keys in the ink of its neighbour, beside them the mustard question mark of the bocal and the teal strap. Lifted out and assembled it is one long two-coloured pipe with a pale ring.", "Ein offener petrolfarbener Koffer, auf dem Papier 14 mm lang, dessen cremefarbenes Bett wie eine Schablone in schwarze Mulden geschnitten ist. Darin liegen vier gedrechselte Teile in wechselnden Farben: Stiefel und Bassröhre in Gebranntorange, Flügel und Schallstück in Senf, jeweils mit Klappen in der Farbe des Nachbarn, daneben das senfgelbe Fragezeichen des S-Bogens und der petrolfarbene Gurt. Herausgehoben und zusammengesetzt ist es ein langes zweifarbiges Rohr mit hellem Ring."),
        ("Envelope 0.70 x 0.43 x 0.48 m, case panels 8 mm, lower corners cut by 10 mm. Joints keep their length and largest diameter; waists are turned inwards by 2 to 5 mm (boot 62 to 67 mm across, long joint 34 to 43 mm, bell 45 to 62 mm). Enlarged: rods 6.4 to 6.8 mm (true 4), cups 15 to 33 mm (true 12 to 28), finger holes 12 mm (true 8), bocal 13.6 to 8.4 mm (true 11 to 6), pen 0.13 mm.", "Hüllmass 0,70 x 0,43 x 0,48 m, Kofferplatten 8 mm, untere Ecken um 10 mm geschnitten. Die Teile behalten Länge und grössten Durchmesser; Taillen sind um 2 bis 5 mm nach innen gedreht (Stiefel 62 bis 67 mm breit, Bassröhre 34 bis 43 mm, Schallstück 45 bis 62 mm). Vergrössert: Stangen 6,4 bis 6,8 mm (wahr 4), Deckel 15 bis 33 mm (wahr 12 bis 28), Grifflöcher 12 mm (wahr 8), S-Bogen 13,6 bis 8,4 mm (wahr 11 bis 6), Stift 0,13 mm."),
        ("Six partitions become one bed plate with five troughs and a notch for the strap, lowered from 58 to 34 mm above the ground so that the black troughs stay visible from the side; cup, lever and touch of a key are one spoon-shaped plate. Traces kept: varnish worn to cream wood on boot, wing and long joint, scuffed corners in mustard, the torn depot sticker beside the ghost of an older one, tape round the handle, the strap polished where it was sat on, two pressed marks of the joints in the lid lining.", "Sechs Trennstege werden zu einer Bettplatte mit fünf Mulden und einer Kerbe für den Gurt, von 58 auf 34 mm über dem Boden abgesenkt, damit die schwarzen Mulden auch von der Seite sichtbar bleiben; Deckel, Hebel und Drücker einer Klappe sind eine löffelförmige Platte. Behaltene Spuren: bis aufs cremefarbene Holz abgegriffener Lack an Stiefel, Flügel und Bassröhre, senfgelb abgestossene Ecken, der angerissene Lageraufkleber neben dem Schatten eines älteren, Band um den Griff, der blank gesessene Gurt, zwei Druckspuren der Teile im Deckelfutter."),
        ("Posts, springs, pads and screws, the A flat key of the boot, one thumb plate of the wing, the scuffs on the back wall, seams of the leathercloth, the reed.", "Säulchen, Federn, Polster und Schrauben, die As-Klappe des Stiefels, ein Daumenteller des Flügels, die Schürfungen der Rückwand, Nähte des Kunstleders, das Rohr."))
    modelled = decisions(
        (f"The same cut-out in the round: {n} unlit solids, one per drawn part, on case, lid, handle, the four joints, bocal, two strap halves and the two moving keys.", f"Derselbe Scherenschnitt als Körper: {n} unbeleuchtete Volumen, eines je gezeichnetem Teil, an Koffer, Deckel, Griff, den vier Teilen, S-Bogen, zwei Gurthälften und den zwei beweglichen Klappen."),
        ("Case and lid are hollow boxes of 8 mm panels, the bed is a 17.5 mm plate with troughs cut through to the black pad. The boot is an oval loft of 49 x 67 mm, wing and long joint are lathe work, the bell is hollow with a wall of 8 to 10 mm.", "Koffer und Deckel sind hohle Kästen aus 8-mm-Platten, das Bett ist eine 17,5-mm-Platte mit bis auf die schwarze Auflage durchgeschnittenen Mulden. Der Stiefel ist ein ovaler Loft von 49 x 67 mm, Flügel und Bassröhre sind Drechselarbeit, das Schallstück ist hohl mit 8 bis 10 mm Wand."),
        ("Keys are extruded plates that sink into the wood and stand 3 to 6 mm proud; a dark plug 18 mm behind the pale ring closes the bore; stickers, scuffs and pressed marks are plates 1.2 to 2.8 mm proud.", "Klappen sind extrudierte Platten, die ins Holz sinken und 3 bis 6 mm vorstehen; ein dunkler Pfropfen 18 mm hinter dem hellen Ring schliesst die Bohrung; Aufkleber, Schürfungen und Druckspuren sind Platten, die 1,2 bis 2,8 mm vorstehen."),
        ("The parts omitted from the drawing have no solid.", "Die in der Zeichnung weggelassenen Teile haben kein Volumen."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100, pen=.1)
    leaf(f, "bottom", rect(-.35, .35, -.170, .170), 0, .008, TE, SHELL, rank(-.170, .35, .008))
    for tag, z0, z1 in [("front", -.170, -.158), ("back", .158, .170)]:
        f.slab(f"wall-{tag}", C, rect(-.35, .35, .008, .090), z0, z1, TE, SHELL, rank(z0, .35, .090))
    for tag, x0, x1 in [("left-end", -.35, -.338), ("right-end", .338, .35)]:
        leaf(f, f"wall-{tag}", rect(x0, x1, -.158, .158), .008, .090, TE, SHELL, rank(-.158, x1, .090))
    leaf(f, "trough", rect(-.338, .338, -.158, .158), .008, .0165, BB, PLUSH, rank(-.158, .338, .0165))
    bed(f, [(.338, -.158), (.338, .158), (.294, .158), (.294, .100), (.190, .100), (.190, .0535), (-.338, .0535), (-.338, .0395), (.136, .0395), (.136, -.0295), (-.338, -.0295), (-.338, -.0435), (.014, -.0435), (.014, -.112), (-.030, -.112), (-.030, -.158)], [
        [(.154, -.1565), (.246, -.1565), (.306, -.138), (.335, -.080), (.324, -.020), (.282, .022), (.234, .046), (.216, .040), (.224, .014), (.262, -.004), (.296, -.032), (.308, -.074), (.286, -.112), (.240, -.130), (.154, -.132)]], .0165, .036, rank(-.158, .338, .036))
    for i, x in enumerate([-.200, .200]):
        f.slab(f"latch-{i + 1}", C, [(x - .018, .050), (x + .018, .050), (x + .025, .090), (x - .025, .090)], -.178, -.170, MU, STEEL, rank(-.178, x + .025, .0901))
        f.path(f"hinge-{i + 1}", HI, [(x - .034, .090, .170, .008), (x + .034, .090, .170, .008)], MU, STEEL, rank(.162, x + .034, .098))
    f.slab("handle-posts", HA, [(-.070, .055), (-.048, .055), (-.048, .061), (.048, .061), (.048, .055), (.070, .055), (.070, .075), (-.070, .075)], -.190, -.170, MU, STEEL, rank(-.186, .070, .0733))
    f.path("handle-grip", HA, [(-.064, .065, -.1900, .0080), (0, .065, -.1900, .0095), (.064, .065, -.1900, .0080)], BB, LEATHER, rank(-.199, .064, .0745))
    f.path("handle-tape", HA, [(-.036, .065, -.1895, .0105), (.012, .065, -.1895, .0105)], OR, TAPE, rank(-.200, .012, .0755))
    f.slab("scuffed-corner", C, [(-.350, .002), (-.262, .002), (-.284, .020), (-.312, .024), (-.326, .048), (-.350, .056)], -.1725, -.170, MU, SCUFF, rank(-.1725, -.262, .056))
    f.slab("depot-sticker", C, [(.074, .020), (.160, .024), (.157, .074), (.072, .070)], -.1725, -.170, CR, PAPER, rank(-.1725, .160, .074))
    f.slab("depot-number", C, [(.088, .038), (.146, .041), (.145, .058), (.087, .055)], -.1740, -.1725, BB, PAPER, rank(-.1740, .146, .058))

    f.board("lid-top", LID, rect(0, .340, -.35, .35), .038, .050, TE, SHELL, (2.80, .35, .416))
    f.board("lid-rim-front", LID, rect(.328, .340, -.35, .35), 0, .038, TE, SHELL, (2.855, .35, .426))
    f.board("lid-rim-back", LID, rect(0, .012, -.35, .35), 0, .038, TE, SHELL, (2.855, .35, .099))
    for tag, a, b in [("left-end", -.35, -.338), ("right-end", .338, .35)]:
        f.board(f"lid-rim-{tag}", LID, rect(.012, .328, a, b), 0, .038, TE, SHELL, (2.855, b, .422))
    f.board("lid-lining", LID, rect(.012, .328, -.338, .338), .026, .038, OR, PLUSH, (2.82, .338, .4205))
    f.board("pressed-boot", LID, [(.110, -.262), (.128, -.282), (.176, -.282), (.194, -.262), (.194, .142), (.176, .162), (.128, .162), (.110, .142)], .023, .026, MU, PLUSH, (2.83, .162, .4207))

    f.limb("boot-body", BO, [(.040, 0, .0230, .0320, 2.3), (.225, 0, .0210, .0295, 2.3), (.420, 0, .0232, .0322, 2.3)], OR, MAPLE, on(BO, -.0322, .0232))
    f.limb("boot-cap", BO, [(0, 0, .0185, .0270, 2.3), (.010, 0, .0245, .0335, 2.3), (.044, 0, .0245, .0335, 2.3)], MU, NS, on(BO, -.0335, .0245))
    f.limb("boot-band", BO, [(.415, 0, .0245, .0335, 2.3), (.445, 0, .0245, .0335, 2.3)], MU, NS, on(BO, -.0335, .0245))
    key(f, "worn-finger-wood", BO, [(.140, -.012), (.160, -.020), (.264, -.020), (.282, -.010), (.282, .010), (.264, .020), (.160, .020), (.140, .012)], -.0245, -.0140, CR, WORN)
    key(f, "boot-key-thumb", BO, spoon(.190, -.004, .0120, .310, -.004, .0145, .0060), .0140, .0275, MU)
    key(f, "pancake-key", BK, spoon(-.035, 0, .0180, .012, 0, .0090, .0060), -.0100, .0040, MU)
    solid(f, "wing-body", WI, [(0, .0175), (.150, .0158), (.215, .0178), (.335, .0178), (.400, .0148), (.450, .0140)], MU, MAPLE)
    f.limb("wing-flare", WI, [(.165, -.0040, .0100, .0120, 2), (.275, -.0115, .0145, .0172, 2), (.400, -.0040, .0100, .0120, 2)], MU, MAPLE, on(WI, -.0177, .0177, .002))
    solid(f, "wing-tenon", WI, [(-.035, .0125), (0, .0125)], CR, WORN, role="detail")
    solid(f, "wing-ring", WI, [(.446, .0165), (.480, .0165)], OR, NS, .0004)
    key(f, "wing-keys", WI, spoon(.088, 0, .0125, .330, 0, .0100, .0050), .0110, .0222, OR)
    solid(f, "long-body", LO, [(0, .0188), (.028, .0174), (.520, .0202), (.535, .0215), (.555, .0215)], OR, MAPLE)
    solid(f, "long-tenon-1", LO, [(-.035, .0145), (0, .0145)], CR, WORN, role="detail")
    solid(f, "long-tenon-2", LO, [(.555, .0155), (.585, .0155)], CR, WORN, role="detail")
    key(f, "long-key-thumb", LO, spoon(.060, 0, .0115, .112, 0, .0125, .0050), .0120, .0240, MU)
    key(f, "long-cups", LO, spoon(.392, 0, .0140, .488, 0, .0160, .0060), .0120, .0258, MU)
    key(f, "low-d-key", LK, spoon(-.140, 0, .0120, -.048, 0, .0145, .0055), -.0100, .0038, MU)
    lathe(f, "bell-body", BE, [(0, .0252), (.024, .0252), (.034, .0230), (.130, .0228), (.312, .0286)], [(.312, .0195), (0, .0155)], MU, MAPLE)
    lathe(f, "bell-ring", BE, [(.308, .0310), (.340, .0310)], [(.340, .0212), (.308, .0200)], CR, RING, .0004, "detail")
    mouth(f, .0208, .318)
    key(f, "bell-key-b-flat", BE, spoon(.018, 0, .0095, .108, 0, .0185, .0055), .0190, .0305, OR)
    crook(f, "bocal", CR_, (.19, .0235, -.15), [(-.020, .003, .0088), (.052, .005, .0084), (.106, .026, .0078), (.134, .074, .0072), (.120, .124, .0066), (.082, .160, .0060), (.040, .180, .0056)], MU, NS, on(CR_, 0, .0088))
    f.board("strap", ST, rect(0, .250, -.0186, .0212), 0, .002, TE, LEATHER, (2.790, -.050, .020))
    f.board("strap-end", SE, rect(0, .250, -.0186, .0212), -.0040, 0, TE, LEATHER, (2.792, -.049, .024))
    n = len(f.body)
    drawn = decisions(
        ("The case as a poster of 7 mm: teal frame, a cream bed whose two fingers part the orange boot from the mustard bell and wing, the orange long joint behind in one black bay with the wing, the mustard crook alone in its black hook of a trough; the lid shows burnt orange with one pressed mark.", "Der Koffer als Plakat von 7 mm: petrolfarbener Rahmen, ein cremefarbenes Bett, dessen zwei Finger den orangen Stiefel vom senfgelben Schallstück und Flügel trennen, dahinter die orange Bassröhre in einer schwarzen Bucht mit dem Flügel, der senfgelbe S-Bogen allein in seiner schwarzen Hakenmulde; der Deckel zeigt Gebranntorange mit einer Druckspur."),
        ("Envelope kept. Thickened towards the inside: case and lid panels from 8 to 12 mm. Ribs 14 mm (true 8 mm), key plates with cups of 20 to 37 mm (true 14 to 28 mm) and levers of 10 to 12 mm (true 4 to 6 mm), bocal 17.6 to 11.2 mm (true 11 to 6 mm), handle 19 mm (true 14 mm), bell ring 32 mm long (true 25 mm); pen 0.1 mm.", "Hüllmass gehalten. Nach innen verstärkt: Koffer- und Deckelplatten von 8 auf 12 mm. Rippen 14 mm (wahr 8 mm), Klappenplatten mit Deckeln von 20 bis 37 mm (wahr 14 bis 28 mm) und Hebeln von 10 bis 12 mm (wahr 4 bis 6 mm), S-Bogen 17,6 bis 11,2 mm (wahr 11 bis 6 mm), Griff 19 mm (wahr 14 mm), Ring des Schallstücks 32 mm lang (wahr 25 mm); Stift 0,1 mm."),
        ("Merged against 1:50: the five troughs of the bed into three bays open to the end wall and one hook for the crook, the keys of a joint into one or two double spoons, the handle posts into one bracket. Counted down: worn wood three to one, scuffs five to one large corner, pressed marks two to one. Traces kept: finger-worn wood, corner, sticker, tape, pressed mark.", "Gegenüber 1:50 vereint: die fünf Mulden des Betts zu drei zur Stirnwand offenen Buchten und einem Haken für den S-Bogen, die Klappen eines Teils zu ein oder zwei Doppellöffeln, die Griffstege zu einem Bügel. Heruntergezählt: abgegriffenes Holz von drei auf eine Stelle, Schürfungen von fünf auf eine grosse Ecke, Druckspuren von zwei auf eine. Behaltene Spuren: abgegriffenes Holz, Ecke, Aufkleber, Band, Druckspur."),
        ("Rods, finger holes, sockets and eye of the boot, whisper key, finger-side cups, sticker ghost, shine and hook of the strap, hasps.", "Stangen, Grifflöcher, Zapfenlöcher und Öse des Stiefels, Flüsterklappe, Deckel der Fingerseite, Schatten des Aufklebers, Glanz und Haken des Gurts, Überfallen."))
    modelled = decisions(
        (f"{n} unlit solids, one per drawn part, on the same bones as the drawing.", f"{n} unbeleuchtete Volumen, eines je gezeichnetem Teil, an denselben Knochen wie die Zeichnung."),
        ("Case and lid are hollow boxes of 12 mm panels, the bed is a 19.5 mm plate with two fingers and the crook's trough cut through to the black pad; the boot is an oval loft, wing and long joint are lathe work with tenons, the bell is hollow.", "Koffer und Deckel sind hohle Kästen aus 12-mm-Platten, das Bett ist eine 19,5-mm-Platte mit zwei Fingern und der bis auf die schwarze Auflage durchgeschnittenen Mulde des S-Bogens; der Stiefel ist ein ovaler Loft, Flügel und Bassröhre sind Drechselarbeit mit Zapfen, das Schallstück ist hohl."),
        ("Key plates sink into the wood and stand 4 to 6 mm proud; a dark plug 18 mm behind the ring closes the bore; sticker, corner and pressed mark are plates 1.5 to 3 mm proud.", "Klappenplatten sinken ins Holz und stehen 4 bis 6 mm vor; ein dunkler Pfropfen 18 mm hinter dem Ring schliesst die Bohrung; Aufkleber, Ecke und Druckspur sind Platten, die 1,5 bis 3 mm vorstehen."),
        ("The parts omitted from the drawing have no solid.", "Die in der Zeichnung weggelassenen Teile haben kein Volumen."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.1)
    leaf(f, "bottom", rect(-.35, .35, -.170, .170), 0, .008, TE, SHELL, rank(-.170, .35, .008))
    for tag, z0, z1 in [("front", -.170, -.154), ("back", .154, .170)]:
        f.slab(f"wall-{tag}", C, rect(-.35, .35, .008, .090), z0, z1, TE, SHELL, rank(z0, .35, .090))
    for tag, x0, x1 in [("left-end", -.35, -.334), ("right-end", .334, .35)]:
        leaf(f, f"wall-{tag}", rect(x0, x1, -.154, .154), .008, .090, TE, SHELL, rank(-.154, x1, .090))
    leaf(f, "trough", rect(-.334, .334, -.154, .154), .008, .014, BB, PLUSH, rank(-.154, .334, .014))
    bed(f, [(.334, -.154), (.334, .154), (.312, .154), (.312, .1015), (.208, .1015), (.208, .044), (.134, .044), (.134, -.036), (.014, -.036), (.014, -.113), (-.040, -.113), (-.040, -.154)], [], .014, .020, rank(-.154, .334, .020))
    f.slab("latch", C, rect(-.226, -.174, .042, .090), -.178, -.170, MU, STEEL, rank(-.178, -.174, .0901))
    f.slab("handle-lug", HA, rect(-.060, .060, .048, .080), -.200, -.170, BB, LEATHER, rank(-.200, .060, .080))
    f.slab("depot-sticker", C, rect(.110, .200, .022, .076), -.176, -.170, CR, PAPER, rank(-.176, .200, .076))

    f.board("lid-top", LID, rect(0, .340, -.35, .35), .034, .050, TE, SHELL, (2.80, .35, .418))
    f.board("lid-rim-front", LID, rect(.324, .340, -.35, .35), 0, .034, TE, SHELL, (2.855, .35, .426))
    f.board("lid-rim-back", LID, rect(0, .016, -.35, .35), 0, .034, TE, SHELL, (2.855, .35, .103))
    for tag, a, b in [("left-end", -.35, -.334), ("right-end", .334, .35)]:
        f.board(f"lid-rim-{tag}", LID, rect(.016, .324, a, b), 0, .034, TE, SHELL, (2.855, b, .422))
    f.board("lid-lining", LID, rect(.016, .324, -.334, .334), .022, .034, OR, PLUSH, (2.82, .334, .4205))

    f.limb("boot-body", BO, [(.040, 0, .0225, .0315, 2.4), (.445, 0, .0245, .0335, 2.4)], OR, MAPLE, on(BO, -.0335, .0245))
    f.limb("boot-cap", BO, [(0, 0, .0200, .0290, 2.4), (.012, 0, .0245, .0335, 2.4), (.058, 0, .0245, .0335, 2.4)], MU, NS, on(BO, -.0336, .0246))
    key(f, "boot-keys", BO, rect(.110, .330, -.0130, .0130), .0120, .0290, MU)
    solid(f, "wing-body", WI, [(-.020, .0165), (.150, .0170), (.215, .0225), (.335, .0225), (.400, .0165), (.480, .0165)], MU, MAPLE)
    key(f, "wing-keys", WI, rect(.070, .200, -.0110, .0110), .0100, .0245, OR)
    solid(f, "long-body", LO, [(-.020, .0180), (.030, .0178), (.555, .0215), (.585, .0200)], OR, MAPLE)
    key(f, "long-keys", LO, [(.070, -.0100), (.300, -.0100), (.300, -.0060), (.390, -.0060), (.390, -.0125), (.500, -.0125), (.500, .0125), (.390, .0125), (.390, .0060), (.300, .0060), (.300, .0100), (.070, .0100)], .0110, .0270, MU)
    lathe(f, "bell-body", BE, [(0, .0250), (.120, .0230), (.296, .0290)], [(.296, .0190), (0, .0150)], MU, MAPLE)
    lathe(f, "bell-ring", BE, [(.290, .0310), (.340, .0310)], [(.340, .0200), (.290, .0190)], CR, RING, .0004, "detail")
    mouth(f, .0196, .316)
    key(f, "bell-key", BE, arc(.112, 0, .0250, .0185, n=12), .0180, .0310, OR)
    crook(f, "bocal", CR_, (.19, .0235, -.15), [(-.020, .006, .0125), (.062, .010, .0120), (.128, .062, .0110), (.112, .134, .0100), (.044, .174, .0090)], MU, NS, on(CR_, 0, .0125))
    f.board("strap", ST, rect(0, .250, -.0150, .0190), -.0040, .002, TE, LEATHER, (2.790, -.050, .020))
    f.board("strap-end", SE, rect(0, .250, -.0150, .0190), -.0060, 0, TE, LEATHER, (2.792, -.049, .026))
    n = len(f.body)
    drawn = decisions(
        ("3.5 mm of case: a teal frame round four bars of staggered length, orange and mustard by turns, the short one with a pale end, in one black stepped trough; the cream bed fills the rest and carries the mustard hook, an orange field in the lid.", "3,5 mm Koffer: ein petrolfarbener Rahmen um vier verschieden lange Balken, abwechselnd orange und senfgelb, der kurze mit hellem Ende, in einer schwarzen gestuften Mulde; das cremefarbene Bett füllt den Rest und trägt den senfgelben Haken, ein oranges Feld im Deckel."),
        ("Envelope kept. Widened: case and lid panels from 8 to 16 mm (inwards), key blocks 22 to 37 mm across the wood, boot cap 58 mm long (true 40 mm), bell ring 50 mm long (true 25 mm), bocal 25 to 18 mm (true 11 to 6 mm), sticker 90 x 54 mm (true 80 x 44 mm), latch 52 mm (true 36 mm), handle a lug of 30 mm as in the realistic asset; pen 0.1 mm.", "Hüllmass gehalten. Verbreitert: Koffer- und Deckelplatten von 8 auf 16 mm (nach innen), Klappenblöcke 22 bis 37 mm quer über dem Holz, Stiefelkappe 58 mm lang (wahr 40 mm), Ring des Schallstücks 50 mm lang (wahr 25 mm), S-Bogen 25 bis 18 mm (wahr 11 bis 6 mm), Aufkleber 90 x 54 mm (wahr 80 x 44 mm), Schloss 52 mm (wahr 36 mm), der Griff eine Lasche von 30 mm wie im realistischen Objekt; Stift 0,1 mm."),
        ("Merged against 1:100: the bays of the bed into one stepped trough, the keys of each joint into one block, tenons and wing swelling into the turned bodies, grip, bracket and tape into the lug, two latches into one. The last trace of use is the depot sticker.", "Gegenüber 1:100 vereint: die Buchten des Betts zu einer gestuften Mulde, die Klappen jedes Teils zu einem Block, Zapfen und Flügelschwellung in die gedrehten Körper, Griff, Bügel und Band zur Lasche, zwei Schlösser zu einem. Die letzte Gebrauchsspur ist der Lageraufkleber."),
        ("Fingers of the bed, trough of the crook, boot band, wing ring, moving keys as own figures, worn wood, scuffs, pressed mark, sticker number, hinges.", "Finger des Betts, Mulde des S-Bogens, Band des Stiefels, Ring des Flügels, bewegliche Klappen als eigene Figuren, abgegriffenes Holz, Schürfungen, Druckspur, Aufklebernummer, Scharniere."))
    modelled = decisions(
        (f"{n} unlit solids: an open case, an open lid, four joints with one key block each, crook and strap.", f"{n} unbeleuchtete Volumen: ein offener Koffer, ein offener Deckel, vier Teile mit je einem Klappenblock, S-Bogen und Gurt."),
        ("Case and lid are hollow boxes of 16 mm panels, the bed is a stepped plate of 6 mm on the black pad into which the crook presses; the boot is an oval loft of 49 x 67 mm, the bell is hollow with a wall of 10 to 11 mm.", "Koffer und Deckel sind hohle Kästen aus 16-mm-Platten, das Bett ist eine gestufte Platte von 6 mm auf der schwarzen Auflage, in die sich der S-Bogen drückt; der Stiefel ist ein ovaler Loft von 49 x 67 mm, das Schallstück ist hohl mit 10 bis 11 mm Wand."),
        ("Key blocks sink into the wood and stand 5 to 9 mm proud; the strap is two plates of 6 mm.", "Die Klappenblöcke sinken ins Holz und stehen 5 bis 9 mm vor; der Gurt besteht aus zwei Platten von 6 mm."),
        ("The parts omitted from the drawing have no solid.", "Die in der Zeichnung weggelassenen Teile haben kein Volumen."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.1)
    leaf(f, "floor", rect(-.35, .35, -.170, .170), 0, .008, TE, SHELL, rank(-.170, .35, .008))
    leaf(f, "trough", rect(-.326, .326, -.148, .148), .008, .014, BB, PLUSH, rank(-.148, .326, .014))
    bed(f, [(.326, -.148), (.326, .074), (.222, .074), (.222, 0), (.132, 0), (.132, -.074), (.004, -.074), (.004, -.148)], [], .014, .020, rank(-.148, .326, .020))
    for tag, z0, z1 in [("front", -.170, -.148), ("back", .148, .170)]:
        f.slab(f"wall-{tag}", C, rect(-.35, .35, .008, .090), z0, z1, TE, SHELL, rank(z0, .35, .090))
    for tag, x0, x1 in [("left-end", -.35, -.326), ("right-end", .326, .35)]:
        leaf(f, f"wall-{tag}", rect(x0, x1, -.148, .148), .008, .090, TE, SHELL, rank(-.148, x1, .090))
    f.slab("handle-lug", HA, rect(-.060, .060, .025, .090), -.200, -.170, BB, LEATHER, rank(-.200, .060, .0901))
    f.board("lid-slab", LID, rect(0, .340, -.35, .35), -.025, .050, TE, SHELL, (2.80, .35, .429))
    f.board("lid-lining", LID, rect(.045, .295, -.305, .305), -.029, -.025, OR, PLUSH, (2.82, .305, .4295))
    f.limb("boot-body", BO, [(0, .0010, .0350, .0350, 5, -.0425), (.445, .0010, .0375, .0375, 5, -.0425)], OR, MAPLE, (3.075, .125, .083))
    f.limb("wing-body", WI, [(-.035, .0015, .0350, .0340, 5, -.0345), (.250, .0015, .0375, .0375, 5, -.0345), (.480, .0015, .0320, .0320, 5, -.0345)], MU, MAPLE, (3.0, .180, .0831))
    f.limb("long-body", LO, [(-.026, .0060, .0350, .0340, 5, -.0175), (.585, .0060, .0375, .0375, 5, -.0175)], OR, MAPLE, (2.925, .285, .0829))
    f.limb("bell-body", BE, [(.010, -.0035, .0340, .0340, 5, -.0350), (.270, -.0035, .0365, .0365, 5, -.0350)], MU, MAPLE, (3.148, -.065, .0828))
    f.limb("bell-ring", BE, [(.262, -.0035, .0375, .0375, 5, -.0350), (.340, -.0035, .0375, .0375, 5, -.0350)], CR, RING, (3.149, .005, .0832))
    crook(f, "bocal", CR_, (.19, .0300, -.15), [(-.020, .022, .0160), (.060, .022, .0160), (.112, .062, .0155), (.100, .124, .0150), (.040, .158, .0140)], MU, NS, on(CR_, 0, .0225))
    n = len(f.body)
    drawn = decisions(
        ("1.4 mm of case: a teal frame filled with four steps of colour, orange and mustard by turns, a pale dot on the shortest, a mustard hook on the cream rest of the bed; lifted out, the bars leave a black stepped trough; the teal lid carries one orange field.", "1,4 mm Koffer: ein petrolfarbener Rahmen, gefüllt mit vier Farbstufen, abwechselnd orange und senfgelb, ein heller Punkt auf der kürzesten, ein senfgelber Haken auf dem cremefarbenen Rest des Betts; herausgehoben hinterlassen die Balken eine schwarze gestufte Mulde; der petrolfarbene Deckel trägt ein oranges Feld."),
        ("Widened exactly as the realistic asset states it: every joint 75 mm across (35 to 67), the lid 75 mm thick (50), the handle a lug of 120 x 65 x 30 mm. Case walls 22 to 24 mm (true 8 mm), bell ring 78 mm long (true 25 mm), bocal 32 to 28 mm (true 11 to 6 mm); pen 0.1 mm.", "Verbreitert genau wie im realistischen Objekt angegeben: jedes Teil 75 mm quer (35 bis 67), der Deckel 75 mm stark (50), der Griff eine Lasche von 120 x 65 x 30 mm. Kofferwände 22 bis 24 mm (wahr 8 mm), Ring des Schallstücks 78 mm lang (wahr 25 mm), S-Bogen 32 bis 28 mm (wahr 11 bis 6 mm); Stift 0,1 mm."),
        ("Merged against 1:200: the four steps of the bed into three, lid top, rims and lining into a slab with one inlay, every joint into one slightly tapered bar without keys or cap.", "Gegenüber 1:200 vereint: die vier Stufen des Betts zu drei, Deckelplatte, Ränder und Futter zu einer Platte mit einer Einlage, jedes Teil zu einem leicht verjüngten Balken ohne Klappen und Kappe."),
        ("Keys, boot cap, latch, seat strap, bore of the bell, the hollow of the lid and every trace of use.", "Klappen, Stiefelkappe, Schloss, Sitzgurt, Bohrung des Schallstücks, die Höhlung des Deckels und alle Gebrauchsspuren."))
    modelled = decisions(
        (f"{n} unlit solids: an open case, a lid slab, four rounded bars that move on their own bones and the crook.", f"{n} unbeleuchtete Volumen: ein offener Koffer, eine Deckelplatte, vier gerundete Balken, die sich an ihren eigenen Knochen bewegen, und der S-Bogen."),
        ("The case stays open with 82 mm of depth, lined with a stepped cream bed of 6 mm; the joints are lofts with a rounded square section of 64 to 75 mm.", "Der Koffer bleibt offen mit 82 mm Tiefe, ausgelegt mit einem gestuften cremefarbenen Bett von 6 mm; die Teile sind Lofts mit gerundetem quadratischem Querschnitt von 64 bis 75 mm."),
        ("Neighbouring bars touch along their length; bell and long joint graze the case walls by 2 mm because of their widening.", "Benachbarte Balken berühren sich der Länge nach; Schallstück und Bassröhre streifen wegen ihrer Verbreiterung die Kofferwände um 2 mm."),
        ("The parts omitted from the drawing have no solid.", "Die in der Zeichnung weggelassenen Teile haben kein Volumen."))
    f.write(drawn, modelled)


for scale in (s50, s100, s200, s500):
    scale()
