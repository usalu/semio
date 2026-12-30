"""🎷 Goofy used alto saxophone: every number placed by hand (rest-pose metres: ahead, up, left; the saxophone leans in its folding stand, the strap hangs down its back, the contoured case lies closed behind it).

Usage: python3 used-saxophone.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/used-saxophone.md
"""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from c_kit import LIMB, cross, n, unit
from objects_board import Board, text

SLUG = "🪑️objects/used-saxophone"
BRASS, WORN, NICKEL, PEARL, EBONITE, CORK, NYLON, NEOPRENE = "brass-lacquer", "brass-worn", "nickel-plate", "pearl", "ebonite", "cork", "nylon-strap", "neoprene-pad"
STEEL, FOAM, TOLEX, SCUFFED, PLUSH, HARDWARE, GRIP = "steel-black", "foam-rubber", "case-ply-tolex", "tolex-worn", "foam-plush", "nickel-steel", "handle-pvc"
Z0 = -0.217


def wall(k, id, bone, sw, mat, outline, up, half, tall, sides=None):
    """🧱 A closed wall round the case through the hand-typed corners (ahead, left), at centre height `up` with half thickness `half` and half height `tall`. With `sides` (the corner runs of the straight handle side and of the straight hinge side) the views draw it as two hoops that lap over each other, the hinge hoop `id-back` without the handle side under the handle hoop `id` without the hinge side: the case carried on edge then hides what lies in it under the hoop that is on top, and no view shows a joint."""
    count = len(outline)

    def sections(corners, closed):
        rows = []
        for place, i in enumerate(corners):
            a, b, c = outline[(i - 1) % count], outline[i % count], outline[(i + 1) % count]
            before, after = unit((b[0] - a[0], 0.0, b[1] - a[1])), unit((c[0] - b[0], 0.0, c[1] - b[1]))
            before, after = (after if place == 0 and not closed else before), (before if place == len(corners) - 1 and not closed else after)
            along = unit(tuple(before[j] + after[j] for j in range(3)))
            mitre = sum(before[j] * along[j] for j in range(3))
            rows.append({"at": k.point(bone, (b[0], up, b[1])), "rx": n(half / mitre), "ry": n(tall), "exponent": 7, "rotation": k.rotation(bone, (along[2], 0.0, -along[0]), (0.0, 1.0, 0.0))})
        return rows

    middle = tuple(sum(p[j] for p in outline) / count for j in range(2))
    centre = (middle[0], up, middle[1])
    ring = sections(range(count + 1), True)
    if sides is None:
        return k._both(id, bone, sw, mat, "body", ring, centre, None)
    k.solid(id, "loft", bone, sw, mat, "body", {"sections": ring, "capStart": True, "capEnd": True})
    for part, (first, last) in ((id + "-back", sides[0]), (id, sides[1])):
        hoop = sections([(last + i) % count for i in range((first - last) % count + 1)], False)
        for view in "efp":
            k._flat(view, {"id": part, "bone": bone, "kind": "loft", "sections": hoop}, sw, "body")
        k.centre[part], k.near[part] = centre, {}


def tube(k, id, bone, sw, mat, points, normal=(0.0, 0.0, 1.0)):
    """🪈 A hose along hand-typed points of (along, normal, lateral, radius) in the frame of its bone, every section square to the path in the plane with the given normal of that frame."""
    _, u, v, w = k.frame(bone)
    flat = tuple(u[j] * normal[0] + v[j] * normal[1] + w[j] * normal[2] for j in range(3))
    path = [k.world(bone, p[:3]) for p in points]
    sections = []
    for i, p in enumerate(path):
        a, c = path[max(i - 1, 0)], path[min(i + 1, len(path) - 1)]
        t = unit(tuple(c[j] - a[j] for j in range(3)))
        sections.append({"at": k.point(bone, p), "rx": n(points[i][3]), "ry": n(points[i][3]), "rotation": k.rotation(bone, cross(flat, t), flat)})
    k._both(id, bone, sw, mat, "body", sections, tuple(sum(p[j] for p in path) / len(path) for j in range(3)), None)


def turned(k, id, bone, sw, mat, profile, drawn):
    """🏺 A turned shell about the axis of its bone: `profile` of (along, radius) is the solid, `drawn` rows of (along, radius) are the outline the three views show of it."""
    origin, axis, _, _ = k.frame(bone)
    k.lathe(id, bone, sw, mat, origin, axis, profile)
    sections = [{"at": [n(d), 0.0, 0.0], "rx": n(r), "ry": n(r), "rotation": LIMB} for d, r in drawn]
    k._both(id, bone, sw, mat, "body", sections, k.world(bone, (sum(d for d, _ in drawn) / len(drawn), 0.0, 0.0)), None, solid=False)


def horn(k, id, bone, sw, mat, skin, lining):
    """📯 The hollow bell: down the skin and back up the lining."""
    turned(k, id, bone, sw, mat, [(skin[0][0], 0.0), *skin, *lining, (lining[-1][0], 0.0)], skin)


def at(k, bone, p):
    """📍 A point of the frame of the body tube (along, normal, lateral) in the frame of a key."""
    return tuple(k.point(bone, k.world("sax", p)))


def character(k):
    k.pen = 0.07
    outline = [(-0.413, 0.230), (-0.413, 0.128), (-0.403, 0.103), (-0.380, 0.093), (-0.080, 0.093), (0.203, 0.093), (0.228, 0.099), (0.246, 0.115), (0.253, 0.142), (0.253, 0.280), (0.247, 0.312), (0.230, 0.339), (0.200, 0.359), (0.165, 0.366), (-0.080, 0.366), (-0.372, 0.366), (-0.402, 0.354), (-0.413, 0.325)]
    k.egg("case-floor", "case", "shade", TOLEX, "z", [(0.085, -0.0875, 0.290, 0.010), (0.097, -0.083, 0.325, 0.010), (0.125, -0.080, 0.341, 0.010), (0.290, -0.080, 0.341, 0.010), (0.330, -0.087, 0.330, 0.010), (0.360, -0.095, 0.308, 0.010), (0.374, -0.1025, 0.272, 0.010)], exponent=7, cz=0.010)
    wall(k, "case-wall", "case", "shade", TOLEX, outline, 0.052, 0.010, 0.043)
    wall(k, "closure-band", "case", "ink", TOLEX, outline, 0.095, 0.011, 0.007, sides=((3, 5), (13, 15)))
    k.egg("case-pad", "case", "cherry", PLUSH, "z", [(0.105, -0.083, 0.315, 0.006), (0.130, -0.080, 0.325, 0.006), (0.290, -0.080, 0.325, 0.006), (0.330, -0.087, 0.312, 0.006), (0.354, -0.095, 0.290, 0.006)], exponent=7, cz=0.026)
    k.box("bed-block", "case", "cherry", PLUSH, 0.182, 0.045, 0.197, 0.050, 0.016, 0.075)
    k.box("bed-saddle", "case", "cherry", PLUSH, -0.342, 0.050, 0.145, 0.019, 0.022, 0.030)
    for tag, x in (("1", -0.270), ("2", 0.110)):
        k.box("latch-" + tag, "case", "cream", HARDWARE, x, 0.090, 0.079, 0.022, 0.022, 0.006)
        k.box("hinge-" + tag, "case", "cream", HARDWARE, x, 0.093, 0.3765, 0.026, 0.014, 0.0035)
    k.bend("handle", "case", "ink", GRIP, [(-0.140, 0.078, 0.086, 0.010), (-0.130, 0.076, 0.066, 0.011), (-0.105, 0.072, 0.057, 0.012), (-0.080, 0.070, 0.055, 0.012), (-0.055, 0.072, 0.057, 0.012), (-0.030, 0.076, 0.066, 0.011), (-0.020, 0.078, 0.086, 0.010)], sagittal=False)
    k.bead("scuff-edge", "case", "cream", SCUFFED, (0.103, 0.020, 0.0815), (0.075, 0.014, 0.004))
    wall(k, "lid-wall", "lid", "shade", TOLEX, outline, 0.122, 0.010, 0.027, sides=((3, 5), (13, 15)))
    k.egg("lid-pad", "lid", "cherry", PLUSH, "z", [(0.105, -0.083, 0.315, 0.006), (0.130, -0.080, 0.325, 0.006), (0.290, -0.080, 0.325, 0.006), (0.330, -0.087, 0.312, 0.006), (0.354, -0.095, 0.290, 0.006)], exponent=7, cz=0.136)
    k.egg("lid-top", "lid", "shade", TOLEX, "z", [(0.085, -0.0875, 0.290, 0.009), (0.097, -0.083, 0.325, 0.009), (0.125, -0.080, 0.341, 0.009), (0.290, -0.080, 0.341, 0.009), (0.330, -0.087, 0.330, 0.009), (0.360, -0.095, 0.308, 0.009), (0.374, -0.1025, 0.272, 0.009)], exponent=7, cz=0.150)
    k.box("sticker-ghost", "lid", "cream", SCUFFED, -0.095, 0.1595, 0.222, 0.060, 0.003, 0.042)
    k.bar("column", "stand", "ink", STEEL, (0.0, 0.100, Z0), (0.0, 0.402, Z0), 0.012)
    k.bead("hub", "stand", "ink", STEEL, (0.0, 0.100, Z0), (0.024, 0.022, 0.024))
    for tag, x, z in (("back-left", -0.262, -0.071), ("back-right", -0.262, -0.363), ("front", 0.142, Z0)):
        k.bar("leg-" + tag, "stand", "ink", STEEL, (0.0, 0.100, Z0), (x, 0.018, z), 0.010)
        k.bead("foot-" + tag, "stand", "cherry", FOAM, (x * 1.016, 0.0165, z), (0.0165, 0.0165, 0.0165))
    k.bar("cradle-arm", "stand", "ink", STEEL, (-0.212, 0.100, Z0), (-0.020, 0.100, Z0), 0.010)
    k.box("cradle-pad", "stand", "cherry", FOAM, -0.200, 0.107, Z0, 0.034, 0.013, 0.030)
    k.bar("yoke-bar", "stand", "ink", STEEL, (0.0, 0.408, -0.285), (0.0, 0.408, -0.149), 0.010)
    k.bead("yoke-pad", "stand", "cherry", FOAM, (-0.016, 0.408, Z0), (0.012, 0.015, 0.032))
    for tag, z in (("left", -0.149), ("right", -0.285)):
        k.bar("yoke-prong-" + tag, "stand", "ink", STEEL, (0.0, 0.408, z), (-0.060, 0.408, z), 0.008)
        k.bar("yoke-sleeve-" + tag, "stand", "cherry", FOAM, (-0.050, 0.408, z), (-0.105, 0.408, z), 0.013)
    k.own_bead("strap-hook", "strap", "cream", NICKEL, (0.018, 0.0, 0.0), (0.022, 0.011, 0.011))
    k.own_bead("strap-slider", "strap", "ink", NYLON, (0.060, 0.0, 0.0), (0.014, 0.010, 0.018))
    k.own_rope("strap-cord-left", "strap", "ink", NYLON, (0.060, 0.0, 0.006), (0.400, 0.0, 0.058), 0.006)
    k.own_rope("strap-cord-right", "strap", "ink", NYLON, (0.060, 0.0, -0.006), (0.400, 0.0, -0.058), 0.006)
    tube(k, "strap-pad", "strap", "shade", NEOPRENE, [(0.395, 0.0, -0.060, 0.013), (0.425, 0.0, -0.054, 0.014), (0.448, 0.0, -0.034, 0.014), (0.458, 0.0, 0.0, 0.014), (0.448, 0.0, 0.034, 0.014), (0.425, 0.0, 0.054, 0.014), (0.395, 0.0, 0.060, 0.013)], normal=(0.0, 1.0, 0.0))
    tube(k, "body-tube", "sax", "sunflower", BRASS, [(0.520, 0.0, 0.0, 0.019), (0.500, 0.0, 0.0, 0.0185), (0.380, 0.0, 0.0, 0.023), (0.250, 0.0, 0.0, 0.0275), (0.120, 0.0, 0.0, 0.032), (0.0, 0.0, 0.0, 0.036), (-0.037, -0.015, 0.0, 0.037), (-0.052, -0.052, 0.0, 0.038), (-0.037, -0.089, 0.0, 0.0385), (0.0, -0.104, 0.0, 0.039), (0.012, -0.1057, 0.0, 0.039)])
    k.rope("wear-thumb", "sax", "shade", WORN, k.world("sax", (0.185, 0.0, 0.0)), k.world("sax", (0.230, 0.0, 0.0)), 0.032, 0.0305)
    k.own_rope("thumb-hook", "sax", "sunflower", BRASS, (0.200, 0.030, 0.0), (0.200, 0.058, 0.0), 0.011)
    k.own_bead("strap-ring", "sax", "sunflower", BRASS, (0.266, 0.036, 0.0), (0.013, 0.013, 0.008))
    k.own_bead("thumb-rest", "sax", "sky", PEARL, (0.405, 0.026, 0.0), (0.012, 0.007, 0.012))
    k.bead("wear-bow", "sax", "shade", WORN, (-0.2065, 0.131, Z0), (0.042, 0.011, 0.030))
    k.own_rope("bell-brace", "sax", "sunflower", BRASS, (0.200, -0.024, 0.0), (0.200, -0.092, 0.0), 0.011)
    k.own_bead("side-keys", "sax", "cream", NICKEL, (0.280, 0.004, -0.034), (0.040, 0.012, 0.006))
    k.own_bead("palm-keys", "sax", "cream", NICKEL, (0.440, 0.004, 0.028), (0.040, 0.012, 0.006))
    k.own_bead("table-keys", "sax", "cream", NICKEL, (0.308, -0.036, 0.026), (0.024, 0.006, 0.018))
    k.own_bead("pinky-keys", "sax", "cream", NICKEL, (0.085, -0.047, -0.030), (0.022, 0.006, 0.019))
    k.own_bead("key-c", "sax", "cream", NICKEL, (0.470, -0.027, 0.0), (0.012, 0.007, 0.012))
    k.own_bead("key-low-e-flat", "sax", "cream", NICKEL, (0.088, -0.045, 0.012), (0.017, 0.007, 0.017))
    k.own_bead("guard-low-c", "sax", "sunflower", BRASS, (-0.040, -0.085, -0.045), (0.031, 0.031, 0.005))
    k.own_bead("key-low-c", "sax", "cream", NICKEL, (-0.040, -0.085, -0.052), (0.019, 0.019, 0.006))
    for tag, u, v, r in (("b", 0.435, -0.033, 0.016), ("a", 0.400, -0.034, 0.017), ("g", 0.355, -0.036, 0.019), ("f", 0.235, -0.040, 0.021), ("e", 0.190, -0.0415, 0.022), ("d", 0.140, -0.043, 0.024)):
        k.own_rope("key-" + tag + "-tube", "key-" + tag, "cream", NICKEL, (-0.013, 0.0, 0.0), (0.013, 0.0, 0.0), 0.011)
        k.own_bead("key-" + tag + "-cup", "key-" + tag, "cream", NICKEL, at(k, "key-" + tag, (u, v, 0.0)), (r, 0.008, r))
        k.own_bead("key-" + tag + "-pearl", "key-" + tag, "sky", PEARL, at(k, "key-" + tag, (u, v - 0.009, 0.0)), (0.011, 0.005, 0.011))
    turned(k, "bell-inside", "bell", "shade", WORN, [(0.085, 0.0), (0.085, 0.035), (0.160, 0.037), (0.220, 0.041), (0.265, 0.047), (0.300, 0.056), (0.326, 0.063), (0.322, 0.058), (0.298, 0.051), (0.263, 0.042), (0.220, 0.036), (0.160, 0.032), (0.090, 0.030), (0.090, 0.0)], [(0.321, 0.059), (0.324, 0.062), (0.327, 0.063)])
    horn(k, "bell", "bell", "sunflower", BRASS, [(0.0, 0.039), (0.080, 0.040), (0.160, 0.042), (0.220, 0.046), (0.265, 0.053), (0.295, 0.062), (0.315, 0.070), (0.326, 0.074), (0.331, 0.072)], [(0.326, 0.062), (0.300, 0.055), (0.265, 0.046), (0.220, 0.040), (0.160, 0.036), (0.080, 0.034)])
    turned(k, "wear-bell", "bell", "shade", WORN, [(0.268, 0.056), (0.288, 0.062), (0.305, 0.068), (0.305, 0.056), (0.268, 0.046), (0.268, 0.056)], [(0.268, 0.056), (0.288, 0.062), (0.305, 0.068)])
    k.own("guard-bell", "bell", "sunflower", BRASS, [(0.082, 0.0, 0.024, 0.004), (0.092, 0.0, 0.035, 0.005), (0.212, 0.0, 0.037, 0.005), (0.222, 0.0, 0.026, 0.004)], w=-0.056, exponent=7)
    k.own_bead("key-low-b", "bell", "cream", NICKEL, (0.122, 0.0, -0.063), (0.019, 0.019, 0.005))
    k.own_bead("key-low-b-flat", "bell", "cream", NICKEL, (0.183, 0.0, -0.063), (0.021, 0.021, 0.005))
    tube(k, "neck-tube", "neck", "sunflower", BRASS, [(-0.004, 0.0, 0.0, 0.017), (0.022, 0.0005, 0.0, 0.0165), (0.042, 0.0067, 0.0, 0.016), (0.059, 0.0195, 0.0, 0.0155), (0.071, 0.037, 0.0, 0.015), (0.076, 0.058, 0.0, 0.0145), (0.080, 0.079, 0.0, 0.014), (0.082, 0.088, 0.0, 0.0135)])
    k.own_rope("octave-lever", "octave-key", "cream", NICKEL, (-0.032, -0.019, 0.0), (0.031, 0.022, 0.0), 0.009)
    k.own_rope("neck-cork", "mouthpiece", "shade", CORK, (-0.012, 0.0, 0.0), (0.0, 0.0, 0.0), 0.011)
    k.own("mouthpiece", "mouthpiece", "ink", EBONITE, [(0.000, 0.0, 0.015, 0.015), (0.012, 0.0, 0.019, 0.019), (0.045, 0.0, 0.019, 0.019), (0.065, 0.001, 0.015, 0.017), (0.082, 0.003, 0.009, 0.015), (0.094, 0.004, 0.004, 0.012)])
    k.own("ligature", "mouthpiece", "cream", NICKEL, [(0.030, 0.0, 0.022, 0.022), (0.040, 0.0, 0.0235, 0.0235), (0.052, 0.0, 0.022, 0.022)])
    k.front = {"case-wall": dict(e=0.15, f=0.5), "closure-band-back": dict(e=0.151, f=0.501), "closure-band": dict(e=0.151, f=0.501), "lid-wall-back": dict(e=0.15, f=0.5), "lid-wall": dict(e=0.15, f=0.5), "lid-top": dict(e=-0.01), "sticker-ghost": dict(e=-0.02), "scuff-edge": dict(e=0.02, f=0.6), "latch-1": dict(e=0.03, f=0.6), "latch-2": dict(e=0.03, f=0.6), "handle": dict(e=0.02, f=0.7), "bell-inside": dict(e=-0.05), "wear-bell": dict(e=0.01, f=0.01, p=-0.5), "wear-thumb": dict(e=0.01, f=0.01, p=0.01), "wear-bow": dict(e=0.01, p=-0.3), "ligature": dict(e=0.01, f=0.01, p=0.01)}
    return (
        text("The character: a fat golden J leans in a black fork on cherry boots, its wide flared bell gaping dark beside the slim cone; a row of cream buttons with sky-blue pearls runs down the front, a plate with two cream buttons sits on the right of the bell, the neck swings back to a black beak, the strap dangles behind and the cocoa case with its one big round corner lies beside it.", "Die Figur: ein dickes goldenes J lehnt in einer schwarzen Gabel auf kirschroten Stiefeln, der weit ausladende Becher klafft dunkel neben dem schlanken Kegel; eine Reihe cremeweißer Knöpfe mit himmelblauen Perlen läuft die Vorderseite hinab, rechts am Becher sitzt eine Platte mit zwei cremeweißen Knöpfen, der Bogen schwingt zurück zum schwarzen Schnabel, der Gurt baumelt dahinter, daneben liegt der kakaobraune Koffer mit seiner einen großen runden Ecke."),
        text("Bell mouth 148 mm instead of 127 mm, as wide as the closed case allows, body cone 37 to 72 mm instead of 25 to 60 mm, bow 76 mm, neck 27 to 34 mm, mouthpiece 38 mm with a 47 mm ligature, cups 32 to 48 mm with pearls of 22 mm, hinge tubes 22 mm, stand tubes 20 to 24 mm with boots of 33 mm, cords 12 mm, neck pad 28 mm, case walls 20 mm; axes, heights, feet and the case outline stand where the real ones do. Pen 0.07 (0.175 mm contour) so that the thin tubes keep their colour.", "Becherrand 148 mm statt 127 mm, so weit es der geschlossene Koffer erlaubt, Korpuskegel 37 bis 72 mm statt 25 bis 60 mm, Knie 76 mm, S-Bogen 27 bis 34 mm, Mundstück 38 mm mit Blattschraube von 47 mm, Deckel 32 bis 48 mm mit Perlen von 22 mm, Achsröhrchen 22 mm, Ständerrohre 20 bis 24 mm mit Stiefeln von 33 mm, Schnüre 12 mm, Nackenpolster 28 mm, Kofferwände 20 mm; Achsen, Höhen, Füße und der Kofferumriss stehen am wahren Ort. Stift 0,07 (0,175 mm Kontur), damit die dünnen Rohre ihre Farbe behalten."),
        text("Body tube and bow are one hose; the bell is a hollow turned shell with a cocoa inner skin 240 mm deep; each of the six stack keys is one hinge tube, one cup and one pearl on its own bone with a 4 mm gap under the cup; touch plates are single cream beads; the guards are plates with the key cups as buttons on them; the case is a hollow tub and a hollow lid, each a wall ring with a floor and cherry plush, parted by an ink seam. Traces of use: bare cocoa bands round the thumb hook and under the bell rim, the bare underside of the bow, the pale scuff on the bottom edge of the case and the pale ghost of a sticker on the lid.", "Korpusrohr und Knie sind ein Schlauch; der Becher ist eine hohle gedrehte Schale mit kakaobrauner Innenhaut, 240 mm tief; jede der sechs Klappen der Hauptreihe ist ein Achsröhrchen, ein Deckel und eine Perle auf eigenem Knochen mit 4 mm Luft unter dem Deckel; Drücker sind einzelne cremeweiße Linsen; die Schutzkörbe sind Platten, auf denen die Klappendeckel als Knöpfe sitzen; der Koffer ist eine hohle Wanne und ein hohler Deckel, je ein Wandring mit Boden und kirschrotem Plüsch, getrennt durch eine Tuschefuge. Gebrauchsspuren: blanke kakaobraune Bänder um den Daumenhaken und unter dem Becherrand, die blanke Unterseite des Knies, die helle Schramme an der Unterkante des Koffers und der helle Schatten eines Aufklebers auf dem Deckel."),
        text("Posts, rods, tone-hole chimneys, G sharp key, ribs, octave post, tenon and ferrules, handle posts, chips on the stand and rust on the latches.", "Säulchen, Achsen, Tonlochkamine, Gis-Klappe, Rippen, Oktavsäulchen, Zapfen und Zwingen, Griffböckchen, Abplatzer am Ständer und Rost an den Verschlüssen."),
    )


def toy(k):
    k.pen = 0.05
    outline = [(-0.411, 0.230), (-0.411, 0.130), (-0.400, 0.104), (-0.376, 0.095), (0.200, 0.095), (0.230, 0.103), (0.246, 0.122), (0.251, 0.150), (0.251, 0.275), (0.243, 0.315), (0.222, 0.345), (0.190, 0.362), (0.155, 0.364), (-0.370, 0.364), (-0.400, 0.354), (-0.411, 0.325)]
    k.egg("case-floor", "case", "shade", TOLEX, "z", [(0.085, -0.087, 0.288, 0.012), (0.100, -0.082, 0.328, 0.012), (0.128, -0.080, 0.341, 0.012), (0.285, -0.080, 0.341, 0.012), (0.335, -0.088, 0.328, 0.012), (0.362, -0.097, 0.302, 0.012), (0.374, -0.104, 0.268, 0.012)], exponent=7, cz=0.012)
    wall(k, "case-wall", "case", "shade", TOLEX, outline, 0.054, 0.012, 0.041)
    wall(k, "closure-band", "case", "ink", TOLEX, outline, 0.095, 0.013, 0.008, sides=((3, 4), (12, 13)))
    k.egg("case-pad", "case", "cherry", PLUSH, "z", [(0.108, -0.083, 0.312, 0.007), (0.135, -0.080, 0.322, 0.007), (0.285, -0.080, 0.322, 0.007), (0.335, -0.088, 0.306, 0.007), (0.352, -0.096, 0.286, 0.007)], exponent=7, cz=0.030)
    k.box("bed-block", "case", "cherry", PLUSH, 0.182, 0.050, 0.197, 0.052, 0.018, 0.078)
    for tag, x in (("1", -0.270), ("2", 0.110)):
        k.box("latch-" + tag, "case", "cream", HARDWARE, x, 0.090, 0.078, 0.024, 0.024, 0.007)
    k.bar("handle", "case", "ink", GRIP, (-0.135, 0.072, 0.070), (-0.025, 0.072, 0.070), 0.013)
    k.bead("scuff-edge", "case", "cream", SCUFFED, (0.105, 0.022, 0.081), (0.085, 0.016, 0.004))
    wall(k, "lid-wall", "lid", "shade", TOLEX, outline, 0.121, 0.012, 0.026, sides=((3, 4), (12, 13)))
    k.egg("lid-pad", "lid", "cherry", PLUSH, "z", [(0.108, -0.083, 0.312, 0.006), (0.135, -0.080, 0.322, 0.006), (0.285, -0.080, 0.322, 0.006), (0.335, -0.088, 0.306, 0.006), (0.352, -0.096, 0.286, 0.006)], exponent=7, cz=0.134)
    k.egg("lid-top", "lid", "shade", TOLEX, "z", [(0.085, -0.087, 0.288, 0.010), (0.100, -0.082, 0.328, 0.010), (0.128, -0.080, 0.341, 0.010), (0.285, -0.080, 0.341, 0.010), (0.335, -0.088, 0.328, 0.010), (0.362, -0.097, 0.302, 0.010), (0.374, -0.104, 0.268, 0.010)], exponent=7, cz=0.149)
    k.box("sticker-ghost", "lid", "cream", SCUFFED, -0.095, 0.160, 0.222, 0.066, 0.003, 0.046)
    k.bar("column", "stand", "ink", STEEL, (0.0, 0.098, Z0), (0.0, 0.402, Z0), 0.013)
    k.bead("hub", "stand", "ink", STEEL, (0.0, 0.098, Z0), (0.026, 0.024, 0.026))
    for tag, x, z in (("back-left", -0.258, -0.0725), ("back-right", -0.258, -0.3615), ("front", 0.140, Z0)):
        k.bar("leg-" + tag, "stand", "ink", STEEL, (0.0, 0.098, Z0), (x, 0.020, z), 0.011)
        k.bead("foot-" + tag, "stand", "cherry", FOAM, (x * 1.025, 0.018, z), (0.018, 0.018, 0.018))
    k.bar("cradle-arm", "stand", "ink", STEEL, (-0.212, 0.098, Z0), (-0.020, 0.098, Z0), 0.011)
    k.box("cradle-pad", "stand", "cherry", FOAM, -0.200, 0.103, Z0, 0.036, 0.013, 0.032)
    k.bar("yoke-bar", "stand", "ink", STEEL, (0.0, 0.408, -0.287), (0.0, 0.408, -0.147), 0.011)
    for tag, z in (("left", -0.147), ("right", -0.287)):
        k.bar("yoke-sleeve-" + tag, "stand", "cherry", FOAM, (-0.012, 0.408, z), (-0.100, 0.408, z), 0.014)
    k.own_rope("strap-cord-left", "strap", "ink", NYLON, (0.045, 0.0, 0.006), (0.400, 0.0, 0.058), 0.008)
    k.own_rope("strap-cord-right", "strap", "ink", NYLON, (0.045, 0.0, -0.006), (0.400, 0.0, -0.058), 0.008)
    tube(k, "strap-pad", "strap", "shade", NEOPRENE, [(0.392, 0.0, -0.060, 0.015), (0.425, 0.0, -0.054, 0.016), (0.449, 0.0, -0.034, 0.016), (0.459, 0.0, 0.0, 0.016), (0.449, 0.0, 0.034, 0.016), (0.425, 0.0, 0.054, 0.016), (0.392, 0.0, 0.060, 0.015)], normal=(0.0, 1.0, 0.0))
    tube(k, "body-tube", "sax", "sunflower", BRASS, [(0.520, 0.0, 0.0, 0.020), (0.380, 0.0, 0.0, 0.024), (0.250, 0.0, 0.0, 0.029), (0.120, 0.0, 0.0, 0.034), (0.0, 0.0, 0.0, 0.038), (-0.039, -0.016, 0.0, 0.039), (-0.054, -0.052, 0.0, 0.040), (-0.039, -0.088, 0.0, 0.040), (0.0, -0.104, 0.0, 0.040), (0.012, -0.1057, 0.0, 0.040)])
    k.rope("wear-thumb", "sax", "shade", WORN, k.world("sax", (0.185, 0.0, 0.0)), k.world("sax", (0.232, 0.0, 0.0)), 0.0335, 0.032)
    k.bead("wear-bow", "sax", "shade", WORN, (-0.207, 0.128, Z0), (0.044, 0.012, 0.032))
    k.own_rope("bell-brace", "sax", "sunflower", BRASS, (0.200, -0.026, 0.0), (0.200, -0.090, 0.0), 0.015)
    k.own_bead("side-keys", "sax", "cream", NICKEL, (0.280, 0.004, -0.036), (0.045, 0.015, 0.007))
    k.own_bead("palm-keys", "sax", "cream", NICKEL, (0.440, 0.004, 0.030), (0.042, 0.015, 0.007))
    k.own_bead("pinky-keys", "sax", "cream", NICKEL, (0.085, -0.050, -0.030), (0.024, 0.007, 0.021))
    k.own_bead("key-low-c", "sax", "cream", NICKEL, (-0.042, -0.085, -0.049), (0.024, 0.024, 0.007))
    for tag, u, v, r in (("b", 0.440, -0.036, 0.018), ("a", 0.400, -0.037, 0.019), ("g", 0.355, -0.039, 0.021), ("f", 0.238, -0.043, 0.023), ("e", 0.190, -0.045, 0.024), ("d", 0.138, -0.047, 0.026)):
        k.own_bead("key-" + tag + "-cup", "key-" + tag, "cream", NICKEL, at(k, "key-" + tag, (u, v - 0.002, 0.0)), (r, 0.012, r))
    turned(k, "bell-inside", "bell", "shade", WORN, [(0.105, 0.0), (0.105, 0.035), (0.210, 0.039), (0.265, 0.046), (0.300, 0.055), (0.326, 0.063), (0.322, 0.057), (0.298, 0.050), (0.263, 0.041), (0.210, 0.034), (0.110, 0.030), (0.110, 0.0)], [(0.320, 0.059), (0.324, 0.062), (0.328, 0.063)])
    horn(k, "bell", "bell", "sunflower", BRASS, [(0.0, 0.040), (0.120, 0.042), (0.210, 0.046), (0.270, 0.055), (0.305, 0.067), (0.326, 0.075), (0.332, 0.073)], [(0.326, 0.062), (0.300, 0.054), (0.265, 0.045), (0.210, 0.038), (0.100, 0.034)])
    turned(k, "wear-bell", "bell", "shade", WORN, [(0.262, 0.056), (0.285, 0.0625), (0.306, 0.070), (0.306, 0.057), (0.262, 0.045), (0.262, 0.056)], [(0.262, 0.056), (0.285, 0.0625), (0.306, 0.070)])
    k.own("guard-bell", "bell", "sunflower", BRASS, [(0.080, 0.0, 0.026, 0.005), (0.094, 0.0, 0.038, 0.006), (0.214, 0.0, 0.040, 0.006), (0.228, 0.0, 0.028, 0.005)], w=-0.058, exponent=7)
    k.own_bead("key-low-b", "bell", "cream", NICKEL, (0.122, 0.0, -0.0655), (0.021, 0.021, 0.004))
    k.own_bead("key-low-b-flat", "bell", "cream", NICKEL, (0.186, 0.0, -0.0655), (0.023, 0.023, 0.004))
    tube(k, "neck-tube", "neck", "sunflower", BRASS, [(-0.004, 0.0, 0.0, 0.018), (0.024, 0.001, 0.0, 0.0175), (0.046, 0.009, 0.0, 0.017), (0.064, 0.025, 0.0, 0.0165), (0.074, 0.046, 0.0, 0.016), (0.079, 0.068, 0.0, 0.0155), (0.082, 0.088, 0.0, 0.015)])
    k.own("mouthpiece", "mouthpiece", "ink", EBONITE, [(0.000, 0.0, 0.016, 0.016), (0.014, 0.0, 0.021, 0.021), (0.048, 0.0, 0.021, 0.021), (0.070, 0.002, 0.015, 0.018), (0.094, 0.005, 0.005, 0.013)])
    k.own("ligature", "mouthpiece", "cream", NICKEL, [(0.028, 0.0, 0.024, 0.024), (0.040, 0.0, 0.0255, 0.0255), (0.054, 0.0, 0.024, 0.024)])
    k.front = {"case-wall": dict(e=0.15, f=0.5), "closure-band-back": dict(e=0.151, f=0.501), "closure-band": dict(e=0.151, f=0.501), "lid-wall-back": dict(e=0.15, f=0.5), "lid-wall": dict(e=0.15, f=0.5), "lid-top": dict(e=-0.01), "sticker-ghost": dict(e=-0.02), "scuff-edge": dict(e=0.02, f=0.6), "latch-1": dict(e=0.03, f=0.6), "latch-2": dict(e=0.03, f=0.6), "handle": dict(e=0.02, f=0.7), "bell-inside": dict(e=-0.05), "wear-bell": dict(e=0.01, f=0.01, p=-0.5), "wear-thumb": dict(e=0.01, f=0.01, p=0.01), "wear-bow": dict(e=0.01, p=-0.3), "ligature": dict(e=0.01, f=0.01, p=0.01)}
    return (
        text("The toy: the golden J with its gaping bell in the black fork on cherry boots, six cream buttons down the front, the plate with two buttons on the bell, the black beak on the swung neck, the strap as a V with a cocoa loop and the cocoa case with one big round corner.", "Das Spielzeug: das goldene J mit klaffendem Becher in der schwarzen Gabel auf kirschroten Stiefeln, sechs cremeweiße Knöpfe die Vorderseite hinab, die Platte mit zwei Knöpfen am Becher, der schwarze Schnabel am geschwungenen Bogen, der Gurt als V mit kakaobrauner Schlaufe und der kakaobraune Koffer mit einer großen runden Ecke."),
        text("Bell mouth 150 mm, body cone 40 to 76 mm, bow 80 mm, neck 30 to 36 mm, mouthpiece 42 mm, cups 36 to 52 mm, stand tubes 22 to 26 mm with boots of 36 mm, cords 16 mm, neck pad 32 mm, walls 24 mm; the outer box is the true one. Pen 0.05 (0.125 mm contour).", "Becherrand 150 mm, Korpuskegel 40 bis 76 mm, Knie 80 mm, S-Bogen 30 bis 36 mm, Mundstück 42 mm, Deckel 36 bis 52 mm, Ständerrohre 22 bis 26 mm mit Stiefeln von 36 mm, Schnüre 16 mm, Nackenpolster 32 mm, Wände 24 mm; die Hüllmaße sind die wahren. Stift 0,05 (0,125 mm Kontur)."),
        text("The six stack keys are bare cups on their own bones; the guard of the low C merges into its cup, the prongs of the yoke into their cherry sleeves; bell, tub and lid stay hollow. Traces of use: the cocoa bands at the thumb and under the bell rim, the bare bow, the scuffed case edge and the sticker ghost.", "Die sechs Klappen der Hauptreihe sind bloße Deckel auf eigenen Knochen; der Schutzkorb des tiefen C geht in seinem Deckel auf, die Zinken der Gabel in ihren kirschroten Hülsen; Becher, Wanne und Deckel bleiben hohl. Gebrauchsspuren: die kakaobraunen Bänder am Daumen und unter dem Becherrand, das blanke Knie, die verschrammte Kofferkante und der Aufkleberschatten."),
        text("Pearls, hinge tubes, thumb hook, strap ring, thumb rest, table keys, small fixed cups, octave lever, cork, strap hook and slider, yoke pad, hinges, neck saddle and everything omitted at 1:50.", "Perlen, Achsröhrchen, Daumenhaken, Gurtring, Daumenauflage, Tischklappen, kleine feste Deckel, Oktavhebel, Kork, Gurthaken und Schieber, Gabelpolster, Scharniere, Bogensattel und alles bei 1:50 Weggelassene."),
    )


def pictogram(k):
    k.pen = 0.04
    outline = [(-0.408, 0.230), (-0.408, 0.135), (-0.394, 0.106), (-0.365, 0.098), (0.195, 0.098), (0.228, 0.108), (0.245, 0.130), (0.248, 0.160), (0.248, 0.270), (0.238, 0.315), (0.212, 0.348), (0.170, 0.361), (-0.360, 0.361), (-0.394, 0.350), (-0.408, 0.320)]
    k.egg("case-floor", "case", "shade", TOLEX, "z", [(0.085, -0.088, 0.285, 0.014), (0.104, -0.082, 0.330, 0.014), (0.135, -0.080, 0.341, 0.014), (0.280, -0.080, 0.341, 0.014), (0.335, -0.089, 0.326, 0.014), (0.374, -0.106, 0.262, 0.014)], exponent=7, cz=0.014)
    wall(k, "case-wall", "case", "shade", TOLEX, outline, 0.056, 0.015, 0.039)
    wall(k, "closure-band", "case", "ink", TOLEX, outline, 0.095, 0.016, 0.011, sides=((3, 4), (11, 12)))
    k.egg("case-pad", "case", "cherry", PLUSH, "z", [(0.112, -0.083, 0.308, 0.008), (0.140, -0.080, 0.318, 0.008), (0.280, -0.080, 0.318, 0.008), (0.335, -0.089, 0.300, 0.008), (0.350, -0.097, 0.280, 0.008)], exponent=7, cz=0.036)
    for tag, x in (("1", -0.270), ("2", 0.110)):
        k.box("latch-" + tag, "case", "cream", HARDWARE, x, 0.092, 0.076, 0.030, 0.028, 0.008)
    k.bar("handle", "case", "ink", GRIP, (-0.135, 0.068, 0.066), (-0.025, 0.068, 0.066), 0.016)
    wall(k, "lid-wall", "lid", "shade", TOLEX, outline, 0.120, 0.015, 0.025, sides=((3, 4), (11, 12)))
    k.egg("lid-pad", "lid", "cherry", PLUSH, "z", [(0.112, -0.083, 0.308, 0.006), (0.140, -0.080, 0.318, 0.006), (0.280, -0.080, 0.318, 0.006), (0.335, -0.089, 0.300, 0.006), (0.350, -0.097, 0.280, 0.006)], exponent=7, cz=0.130)
    k.egg("lid-top", "lid", "shade", TOLEX, "z", [(0.085, -0.088, 0.285, 0.012), (0.104, -0.082, 0.330, 0.012), (0.135, -0.080, 0.341, 0.012), (0.280, -0.080, 0.341, 0.012), (0.335, -0.089, 0.326, 0.012), (0.374, -0.106, 0.262, 0.012)], exponent=7, cz=0.147)
    k.box("sticker-ghost", "lid", "cream", SCUFFED, -0.095, 0.1605, 0.222, 0.085, 0.003, 0.058)
    k.bar("column", "stand", "ink", STEEL, (0.0, 0.100, Z0), (0.0, 0.400, Z0), 0.013)
    for tag, x, z in (("back-left", -0.262, -0.074), ("back-right", -0.262, -0.366), ("front", 0.140, Z0)):
        k.bar("leg-" + tag, "stand", "ink", STEEL, (0.0, 0.100, Z0), (x, 0.013, z), 0.011)
    k.bar("cradle-arm", "stand", "ink", STEEL, (-0.210, 0.094, Z0), (-0.020, 0.094, Z0), 0.011)
    k.box("cradle-pad", "stand", "cherry", FOAM, -0.200, 0.094, Z0, 0.044, 0.022, 0.036)
    k.bar("yoke-bar", "stand", "ink", STEEL, (0.0, 0.408, -0.290), (0.0, 0.408, -0.144), 0.011)
    for tag, z in (("left", -0.144), ("right", -0.290)):
        k.bar("yoke-prong-" + tag, "stand", "ink", STEEL, (0.0, 0.408, z), (-0.095, 0.408, z), 0.011)
    k.own_rope("strap-cord-left", "strap", "ink", NYLON, (0.030, 0.0, 0.010), (0.395, 0.0, 0.058), 0.010)
    k.own_rope("strap-cord-right", "strap", "ink", NYLON, (0.030, 0.0, -0.010), (0.395, 0.0, -0.058), 0.010)
    tube(k, "strap-pad", "strap", "shade", NEOPRENE, [(0.385, 0.0, -0.060, 0.024), (0.425, 0.0, -0.052, 0.025), (0.452, 0.0, -0.030, 0.025), (0.460, 0.0, 0.0, 0.025), (0.452, 0.0, 0.030, 0.025), (0.425, 0.0, 0.052, 0.025), (0.385, 0.0, 0.060, 0.024)], normal=(0.0, 1.0, 0.0))
    tube(k, "body-tube", "sax", "sunflower", BRASS, [(0.520, 0.0, 0.0, 0.024), (0.300, 0.0, 0.0, 0.031), (0.0, 0.0, 0.0, 0.042), (-0.040, -0.016, 0.0, 0.043), (-0.056, -0.052, 0.0, 0.044), (-0.040, -0.088, 0.0, 0.044), (0.0, -0.104, 0.0, 0.044), (0.012, -0.1057, 0.0, 0.044)])
    k.own_bead("side-keys", "sax", "cream", NICKEL, (0.280, 0.004, -0.042), (0.060, 0.026, 0.008))
    k.own_bead("key-low-c", "sax", "cream", NICKEL, (-0.044, -0.085, -0.054), (0.030, 0.030, 0.008))
    k.own_bead("key-a-cup", "key-a", "cream", NICKEL, at(k, "key-a", (0.400, -0.050, 0.0)), (0.026, 0.018, 0.026))
    k.own_bead("key-e-cup", "key-e", "cream", NICKEL, at(k, "key-e", (0.190, -0.057, 0.0)), (0.030, 0.018, 0.030))
    turned(k, "bell-inside", "bell", "shade", WORN, [(0.135, 0.0), (0.135, 0.037), (0.240, 0.043), (0.295, 0.053), (0.325, 0.061), (0.320, 0.055), (0.292, 0.047), (0.240, 0.037), (0.140, 0.031), (0.140, 0.0)], [(0.318, 0.057), (0.323, 0.060), (0.328, 0.061)])
    horn(k, "bell", "bell", "sunflower", BRASS, [(0.0, 0.044), (0.140, 0.046), (0.240, 0.053), (0.295, 0.066), (0.325, 0.076), (0.332, 0.074)], [(0.325, 0.060), (0.295, 0.052), (0.240, 0.042), (0.130, 0.036)])
    turned(k, "wear-bell", "bell", "shade", WORN, [(0.250, 0.058), (0.280, 0.065), (0.302, 0.071), (0.302, 0.058), (0.250, 0.046), (0.250, 0.058)], [(0.250, 0.058), (0.280, 0.065), (0.302, 0.071)])
    k.own_bead("key-low-b", "bell", "cream", NICKEL, (0.150, 0.0, -0.061), (0.030, 0.030, 0.008))
    tube(k, "neck-tube", "neck", "sunflower", BRASS, [(-0.004, 0.0, 0.0, 0.024), (0.030, 0.002, 0.0, 0.023), (0.058, 0.016, 0.0, 0.0225), (0.076, 0.044, 0.0, 0.022), (0.082, 0.088, 0.0, 0.021)])
    k.own("mouthpiece", "mouthpiece", "ink", EBONITE, [(0.000, 0.0, 0.020, 0.020), (0.018, 0.0, 0.026, 0.026), (0.050, 0.0, 0.026, 0.026), (0.075, 0.004, 0.016, 0.020), (0.094, 0.008, 0.006, 0.014)])
    k.front = {"case-wall": dict(e=0.15, f=0.5), "closure-band-back": dict(e=0.151, f=0.501), "closure-band": dict(e=0.151, f=0.501), "lid-wall-back": dict(e=0.15, f=0.5), "lid-wall": dict(e=0.15, f=0.5), "lid-top": dict(e=-0.01), "sticker-ghost": dict(e=-0.02), "latch-1": dict(e=0.03, f=0.6), "latch-2": dict(e=0.03, f=0.6), "handle": dict(e=0.02, f=0.7), "bell-inside": dict(e=-0.05), "wear-bell": dict(e=0.01, f=0.01, p=-0.5), "cradle-pad": dict(e=0.01, f=0.01)}
    return (
        text("The pictogram: a golden J with a gaping bell and a black beak in a black fork, two fat cream buttons down the front and one on the bell, a V of a strap with a cocoa loop, a cocoa case with one big round corner.", "Das Piktogramm: ein goldenes J mit klaffendem Becher und schwarzem Schnabel in einer schwarzen Gabel, zwei dicke cremeweiße Knöpfe vorn und einer am Becher, ein V von Gurt mit kakaobrauner Schlaufe, ein kakaobrauner Koffer mit einer großen runden Ecke."),
        text("Bell mouth 152 mm, body cone 48 to 84 mm, bow 88 mm, neck 42 to 48 mm, mouthpiece 52 mm, cups 52 to 60 mm, stand tubes 22 to 26 mm, cords 20 mm, neck pad 50 mm, walls 30 mm, latches 60 mm; the outer box is the true one. Pen 0.04, the thinnest contour that prints (0.1 mm).", "Becherrand 152 mm, Korpuskegel 48 bis 84 mm, Knie 88 mm, S-Bogen 42 bis 48 mm, Mundstück 52 mm, Deckel 52 bis 60 mm, Ständerrohre 22 bis 26 mm, Schnüre 20 mm, Nackenpolster 50 mm, Wände 30 mm, Verschlüsse 60 mm; die Hüllmaße sind die wahren. Stift 0,04, die dünnste druckbare Kontur (0,1 mm)."),
        text("One cup stands for each stack, one button for the bell keys and one plate for the side keys; hub and feet merge into the legs, the yoke is three black bars; bell, tub and lid stay hollow. Traces of use: the cocoa band under the bell rim and the sticker ghost.", "Je ein Deckel steht für eine Klappenreihe, ein Knopf für die Becherklappen und eine Platte für die Seitenklappen; Nabe und Füße gehen in den Beinen auf, die Gabel besteht aus drei schwarzen Stäben; Becher, Wanne und Deckel bleiben hohl. Gebrauchsspuren: das kakaobraune Band unter dem Becherrand und der Aufkleberschatten."),
        text("Four of six cups, guards, palm and pinky keys, brace, ligature, bed block, scuff, bare thumb band and bow, and everything omitted at 1:100.", "Vier von sechs Deckeln, Schutzkörbe, Palm- und Kleinfingerklappen, Steg, Blattschraube, Bettklotz, Schramme, blankes Daumenband und Knie sowie alles bei 1:100 Weggelassene."),
    )


def confetti(k):
    k.pen = 0.04
    k.egg("case-tub", "case", "shade", TOLEX, "z", [(0.085, -0.088, 0.285, 0.0475), (0.110, -0.082, 0.332, 0.0475), (0.140, -0.080, 0.341, 0.0475), (0.275, -0.080, 0.341, 0.0475), (0.335, -0.090, 0.322, 0.0475), (0.374, -0.108, 0.256, 0.0475)], exponent=7, cz=0.0475)
    k.egg("case-pad", "case", "cherry", PLUSH, "z", [(0.115, -0.083, 0.300, 0.010), (0.145, -0.080, 0.312, 0.010), (0.275, -0.080, 0.312, 0.010), (0.330, -0.090, 0.292, 0.010), (0.350, -0.098, 0.270, 0.010)], exponent=7, cz=0.090)
    k.bar("handle", "case", "ink", GRIP, (-0.130, 0.072, 0.070), (-0.030, 0.072, 0.070), 0.018)
    k.egg("lid-top", "lid", "shade", TOLEX, "z", [(0.085, -0.089, 0.283, 0.0325), (0.110, -0.082, 0.332, 0.0325), (0.140, -0.080, 0.341, 0.0325), (0.275, -0.080, 0.341, 0.0325), (0.335, -0.090, 0.322, 0.0325), (0.374, -0.108, 0.256, 0.0325)], exponent=7, cz=0.1275)
    k.box("sticker-ghost", "lid", "cream", SCUFFED, -0.150, 0.161, 0.222, 0.090, 0.004, 0.060)
    k.bar("column", "stand", "ink", STEEL, (0.0, 0.110, Z0), (0.0, 0.396, Z0), 0.016)
    for tag, x, z in (("back-left", -0.262, -0.070), ("back-right", -0.262, -0.364), ("front", 0.145, Z0)):
        k.bar("leg-" + tag, "stand", "ink", STEEL, (0.0, 0.110, Z0), (x, 0.016, z), 0.014)
    k.bead("cradle-pad", "stand", "cherry", FOAM, (-0.195, 0.075, Z0), (0.075, 0.045, 0.060))
    k.bar("yoke-bar", "stand", "ink", STEEL, (0.0, 0.404, -0.290), (0.0, 0.404, -0.144), 0.014)
    k.own_rope("strap-cord-left", "strap", "ink", NYLON, (0.030, 0.0, 0.0), (0.430, 0.0, 0.0), 0.014)
    tube(k, "body-tube", "sax", "sunflower", BRASS, [(0.520, 0.0, 0.0, 0.040), (0.260, 0.0, 0.0, 0.042), (0.0, 0.0, 0.0, 0.044), (-0.036, -0.018, 0.0, 0.044), (-0.052, -0.052, 0.0, 0.044), (-0.036, -0.086, 0.0, 0.044), (0.0, -0.104, 0.0, 0.044), (0.012, -0.1057, 0.0, 0.044)])
    k.own_bead("key-low-c", "sax", "cream", NICKEL, (-0.046, -0.085, -0.054), (0.050, 0.050, 0.010))
    k.own("bell", "bell", "sunflower", BRASS, [(0.0, 0.0, 0.044, 0.044), (0.170, 0.0, 0.050, 0.050), (0.260, 0.0, 0.064, 0.064), (0.315, 0.0, 0.078, 0.078), (0.332, 0.0, 0.075, 0.075)])
    k.own_bead("bell-inside", "bell", "shade", WORN, (0.333, 0.0, 0.0), (0.005, 0.056, 0.056))
    tube(k, "neck-tube", "neck", "sunflower", BRASS, [(-0.004, 0.0, 0.0, 0.040), (0.034, 0.004, 0.0, 0.039), (0.064, 0.022, 0.0, 0.038), (0.078, 0.050, 0.0, 0.037), (0.082, 0.085, 0.0, 0.036)])
    k.own_bead("mouthpiece", "mouthpiece", "ink", EBONITE, (0.046, 0.004, 0.0), (0.050, 0.032, 0.032))
    k.front = {"case-pad": dict(e=-0.2, f=-0.5), "lid-top": dict(e=0.01, f=0.01), "sticker-ghost": dict(e=-0.02), "handle": dict(e=0.02, f=0.3), "bell-inside": dict(e=-0.05), "cradle-pad": dict(e=-0.01)}
    return (
        text("The confetti: a golden hook with a fat dark-mouthed bell and a black dot of a beak on a black tripod with a cherry blob, one cream button on the bow, a black tail of a strap and a cocoa bean of a case with a small pale square.", "Das Konfetti: ein goldener Haken mit dickem, dunkel gemündetem Becher und einem schwarzen Schnabelpunkt auf schwarzem Dreibein mit kirschrotem Klecks, ein cremeweißer Knopf am Knie, ein schwarzer Schwanz von Gurt und eine kakaobraune Bohne von Koffer mit einem kleinen hellen Viereck."),
        text("Golden hose 80 to 88 mm, bell mouth 156 mm, neck 72 to 80 mm, beak 64 mm, column 32 mm, legs, yoke and strap 28 mm, handle 36 mm, button 100 mm, sticker 180 by 120 mm; the outer box is the true one. Pen 0.04, the thinnest contour that prints (0.1 mm).", "Goldschlauch 80 bis 88 mm, Becherrand 156 mm, S-Bogen 72 bis 80 mm, Schnabel 64 mm, Säule 32 mm, Beine, Gabel und Gurt 28 mm, Griff 36 mm, Knopf 100 mm, Aufkleber 180 mal 120 mm; die Hüllmaße sind die wahren. Stift 0,04, die dünnste druckbare Kontur (0,1 mm)."),
        text("The bell is filled and carries its dark mouth as a disc; the strap is one tail; cradle and arm are one cherry blob, the yoke one bar; tub and lid are two solid beans with a plush field between them. Trace of use: the sticker ghost.", "Der Becher ist gefüllt und trägt seine dunkle Mündung als Scheibe; der Gurt ist ein einziger Schwanz; Auflage und Arm sind ein kirschroter Klecks, die Gabel ein Stab; Wanne und Deckel sind zwei volle Bohnen mit einem Plüschfeld dazwischen. Gebrauchsspur: der Aufkleberschatten."),
        text("All stack keys, side keys, bell button, latches, bare band under the rim, ink seam of the case and everything omitted at 1:200.", "Alle Klappen der Hauptreihe, Seitenklappen, Becherknopf, Verschlüsse, blankes Band unter dem Rand, Tuschefuge des Koffers und alles bei 1:200 Weggelassene."),
    )


def build(scale):
    k = Board(SLUG, scale)
    essence, proportions, simplified, omitted = {50: character, 100: toy, 200: pictogram, 500: confetti}[scale](k)
    k.carried()
    for id, views in k.front.items():
        k.near[id].update(views)
    k.finish()
    decisions = dict(essence=essence, proportions=proportions, simplified=simplified, omitted=omitted)
    k.write(decisions, decisions, essence, created="2026-12-24")
    print(scale, len(k.solids), "solids")


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
