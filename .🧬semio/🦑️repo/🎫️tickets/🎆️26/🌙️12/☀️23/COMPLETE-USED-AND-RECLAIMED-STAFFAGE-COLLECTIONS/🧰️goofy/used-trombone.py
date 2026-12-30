"""🎺 Goofy used tenor trombone: every number placed by hand (rest-pose metres: ahead, up, left; the trombone hangs bell down on its tripod, the coffin case lies closed behind it).

Usage: python3 used-trombone.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/used-trombone.md
"""
import math
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from c_kit import X, cross, n, unit
from objects_board import Board, text

SLUG = "🪑️objects/used-trombone"
STEEL, FELT, TOLEX, TORN, PLUSH, HARDWARE, ALU, GRIP = "steel-black", "rubber-felt", "case-ply-tolex", "tolex-torn", "foam-plush", "nickel-steel", "aluminium-dull", "handle-pvc"
BRASS, WORN, NICKEL, CHROME, SILVER = "brass-lacquer", "brass-worn", "nickel-silver", "chrome-nickel", "silver-plate"


def wall(k, id, bone, sw, mat, outline, up, half, tall):
    """⚰️ A closed wall round the case through the hand-typed corners (ahead, left), at centre height `up` with half thickness `half` and half height `tall`."""
    sections, count = [], len(outline)
    for i in range(count + 1):
        a, b, c = outline[(i - 1) % count], outline[i % count], outline[(i + 1) % count]
        before, after = unit((b[0] - a[0], 0.0, b[1] - a[1])), unit((c[0] - b[0], 0.0, c[1] - b[1]))
        along = unit(tuple(before[j] + after[j] for j in range(3)))
        out = (along[2], 0.0, -along[0])
        mitre = sum(before[j] * along[j] for j in range(3))
        sections.append({"at": k.point(bone, (b[0], up, b[1])), "rx": n(half / mitre), "ry": n(tall), "exponent": 7, "rotation": k.rotation(bone, out, (0.0, 1.0, 0.0))})
    middle = tuple(sum(p[j] for p in outline) / count for j in range(2))
    k._both(id, bone, sw, mat, "body", sections, (middle[0], up, middle[1]), None)


def plate(k, id, bone, sw, mat, up, half, rows):
    """🛏️ A soap-bar plate in the outline of the case: rows of (ahead, half width) round the middle line of the case."""
    k.egg(id, bone, sw, mat, "x", [(x, up, half, w) for x, w in rows], exponent=7, cz=0.31)


def hairpin(k, id, bone, sw, mat, ahead, points, r):
    """🧷 A hose bent in the plane of the slide: points of (up, left) at `ahead` with radius `r`."""
    sections = []
    for i, (y, z) in enumerate(points):
        a, c = points[max(i - 1, 0)], points[min(i + 1, len(points) - 1)]
        t = unit((0.0, c[0] - a[0], c[1] - a[1]))
        sections.append({"at": k.point(bone, (ahead, y, z)), "rx": n(r), "ry": n(r), "rotation": k.rotation(bone, cross(X, t), X)})
    k._both(id, bone, sw, mat, "body", sections, (ahead, sum(p[0] for p in points) / len(points), sum(p[1] for p in points) / len(points)), None)


def horn(k, id, bone, sw, mat, top, axis, skin, lining):
    """📯 A hollow turned funnel from `top` along `axis`: rows of (distance, radius) down the skin and back up the lining; the drawing is the skin."""
    a = unit(axis)
    k.lathe(id, bone, sw, mat, top, a, [(skin[0][0], 0.0), *skin, *lining, (lining[-1][0], 0.0)])
    q = k.rotation(bone, (abs(a[1]), -a[0] * a[1] / abs(a[1]), 0.0), (0.0, 0.0, 1.0))
    sections = [{"at": k.point(bone, tuple(top[j] + a[j] * d for j in range(3))), "rx": n(r), "ry": n(r), "rotation": q} for d, r in skin]
    k._both(id, bone, sw, mat, "body", sections, tuple(top[j] + a[j] * skin[-1][0] / 2 for j in range(3)), None, solid=False)


def mouth(k, id, bone, sw, top, axis, near, far, r):
    """👄 A thin disc across the funnel from `top` along `axis` between the distances `near` and `far`, drawing only: it lies just outside the mouth, so the bell seen head-on shows its inside and seen from the side hides it."""
    a = unit(axis)
    q = k.rotation(bone, (abs(a[1]), -a[0] * a[1] / abs(a[1]), 0.0), (0.0, 0.0, 1.0))
    sections = [{"at": k.point(bone, tuple(top[j] + a[j] * d for j in range(3))), "rx": n(r), "ry": n(r), "rotation": q} for d in (near, far)]
    k._both(id, bone, sw, None, "body", sections, tuple(top[j] + a[j] * near for j in range(3)), None, solid=False)


def character(k):
    k.pen = 0.09
    k.bar("mast", "stand", "ink", STEEL, (0.0, 0.165, -0.22), (0.0, 0.490, -0.22), 0.014)
    k.bead("hub", "stand", "ink", STEEL, (0.0, 0.172, -0.22), (0.028, 0.026, 0.028))
    k.bead("clamp", "stand", "ink", STEEL, (0.0, 0.500, -0.22), (0.024, 0.020, 0.024))
    k.bar("clamp-screw", "stand", "ink", STEEL, (-0.020, 0.500, -0.22), (-0.050, 0.500, -0.22), 0.007, 0.010)
    k.bar("peg", "stand-peg", "ink", STEEL, (0.0, 0.500, -0.22), (0.0, 0.790, -0.22), 0.011)
    k.egg("cone", "stand-peg", "cherry", FELT, "y", [(0.548, 0.0, 0.030, 0.030), (0.560, 0.0, 0.050, 0.050), (0.595, 0.0, 0.048, 0.048), (0.650, 0.0, 0.028, 0.028), (0.720, 0.0, 0.018, 0.018), (0.800, 0.0, 0.012, 0.012)], cz=-0.22)
    for tag in ("1", "2", "3"):
        k.own_rope("leg-" + tag, "leg-" + tag, "ink", STEEL, (0.0, 0.0, 0.0), (0.270, 0.0, 0.0), 0.010)
        k.own_rope("foot-" + tag, "leg-" + tag, "cherry", FELT, (0.250, 0.0, 0.0), (0.288, 0.0, 0.0), 0.015)
    outline = [(-0.350, 0.230), (-0.341, 0.197), (-0.308, 0.183), (-0.050, 0.180), (0.225, 0.183), (0.375, 0.203), (0.512, 0.222), (0.530, 0.240), (0.530, 0.380), (0.512, 0.398), (0.375, 0.417), (0.225, 0.437), (-0.050, 0.440), (-0.308, 0.437), (-0.341, 0.423), (-0.350, 0.390)]
    plate(k, "case-floor", "case", "sky", TOLEX, 0.018, 0.009, [(-0.350, 0.090), (-0.325, 0.125), (-0.050, 0.130), (0.225, 0.126), (0.500, 0.088), (0.530, 0.075)])
    wall(k, "case-wall", "case", "sky", TOLEX, outline, 0.080, 0.010, 0.070)
    wall(k, "closure-band", "case", "shade", ALU, outline, 0.150, 0.012, 0.010)
    plate(k, "case-pad", "case", "cherry", PLUSH, 0.034, 0.007, [(-0.338, 0.080), (-0.315, 0.115), (-0.050, 0.120), (0.225, 0.117), (0.490, 0.081), (0.518, 0.070)])
    k.box("rest-bell", "case", "cherry", PLUSH, -0.105, 0.068, 0.31, 0.020, 0.030, 0.105)
    k.box("rest-slide", "case", "cherry", PLUSH, 0.315, 0.062, 0.31, 0.020, 0.024, 0.088)
    for tag, x in (("1", -0.250), ("2", 0.180)):
        k.box("latch-" + tag, "case", "cream", HARDWARE, x, 0.146, 0.166, 0.026, 0.026, 0.008)
    for tag, x in (("1", -0.230), ("2", 0.140)):
        k.box("hinge-" + tag, "case", "cream", HARDWARE, x, 0.150, 0.446, 0.028, 0.017, 0.007)
    k.bend("handle", "case", "ink", GRIP, [(-0.036, 0.100, 0.172, 0.011), (-0.026, 0.099, 0.157, 0.012), (0.000, 0.094, 0.153, 0.013), (0.030, 0.092, 0.152, 0.013), (0.060, 0.094, 0.153, 0.013), (0.086, 0.099, 0.157, 0.012), (0.096, 0.100, 0.172, 0.011)], sagittal=False)
    k.bead("wall-tear", "case", "cream", TORN, (0.142, 0.062, 0.171), (0.040, 0.030, 0.004))
    k.bead("wall-tear-flap", "case", "cream", TORN, (0.182, 0.042, 0.172), (0.028, 0.015, 0.004))
    k.bead("end-scuff", "case", "cream", TORN, (-0.225, 0.034, 0.170), (0.095, 0.017, 0.004))
    for tag, x, z in (("1", -0.300, 0.215), ("2", -0.300, 0.405), ("3", 0.480, 0.240), ("4", 0.480, 0.380)):
        k.bead("case-foot-" + tag, "case", "ink", FELT, (x, 0.010, z), (0.020, 0.010, 0.018))
    wall(k, "lid-rim", "case-lid", "sky", TOLEX, outline, 0.202, 0.010, 0.040)
    plate(k, "lid-foam", "case-lid", "cherry", PLUSH, 0.224, 0.008, [(-0.338, 0.080), (-0.315, 0.115), (-0.050, 0.120), (0.225, 0.117), (0.490, 0.081), (0.518, 0.070)])
    k.egg("lid-top", "case-lid", "sky", TOLEX, "x", [(-0.359, 0.236, 0.007, 0.085), (-0.340, 0.238, 0.009, 0.118), (-0.305, 0.239, 0.010, 0.136), (-0.050, 0.240, 0.011, 0.1395), (0.225, 0.240, 0.011, 0.136), (0.375, 0.239, 0.010, 0.117), (0.515, 0.238, 0.009, 0.096), (0.539, 0.236, 0.007, 0.078)], exponent=7, cz=0.31)
    k.bead("sticker-ghost", "case-lid", "grass", TORN, (0.025, 0.2515, 0.300), (0.066, 0.003, 0.044))
    k.bead("lid-scuff", "case-lid", "cream", TORN, (0.375, 0.250, 0.270), (0.095, 0.003, 0.030))
    for tag, z in (("a", -0.120), ("b", -0.220)):
        k.bar("inner-" + tag, "slide", "sky", CHROME, (0.125, 0.800, z), (0.125, 0.125, z), 0.0095)
        k.bar("barrel-" + tag, "slide", "cream", NICKEL, (0.125, 0.832, z), (0.125, 0.792, z), 0.0155)
        k.bar("outer-" + tag, "outer-slide", "cream", NICKEL, (0.125, 0.765, z), (0.125, 0.120, z), 0.0125)
        k.bead("ferrule-" + tag, "outer-slide", "cream", NICKEL, (0.125, 0.125, z), (0.018, 0.014, 0.018))
    k.bead("lock-nut", "slide", "cream", NICKEL, (0.125, 0.850, -0.220), (0.019, 0.013, 0.019))
    k.bar("inner-brace", "slide", "cream", NICKEL, (0.125, 0.815, -0.207), (0.125, 0.815, -0.133), 0.0085)
    horn(k, "mouthpiece", "mouthpiece", "cream", SILVER, (0.125, 0.838, -0.120), (0.0, 1.0, 0.0), [(0.0, 0.010), (0.028, 0.011), (0.048, 0.017), (0.067, 0.029), (0.084, 0.034), (0.092, 0.031)], [(0.086, 0.025), (0.070, 0.020), (0.054, 0.010)])
    k.bead("mouthpiece-cup", "mouthpiece", "shade", SILVER, (0.125, 0.908, -0.120), (0.019, 0.003, 0.019))
    hairpin(k, "slide-bow", "outer-slide", "sunflower", BRASS, 0.125, [(0.120, -0.220), (0.098, -0.218), (0.075, -0.208), (0.060, -0.190), (0.055, -0.170), (0.060, -0.150), (0.075, -0.132), (0.098, -0.122), (0.120, -0.120)], 0.0130)
    k.bar("grip-brace", "outer-slide", "cream", NICKEL, (0.125, 0.742, -0.207), (0.125, 0.742, -0.133), 0.0085)
    k.bead("slide-knob", "outer-slide", "sunflower", BRASS, (0.125, 0.036, -0.170), (0.012, 0.012, 0.012))
    k.own_rope("water-key", "water-key", "cream", NICKEL, (-0.022, -0.016, 0.0), (0.022, -0.014, 0.0), 0.0085)
    k.bar("gooseneck", "bell-section", "sunflower", BRASS, (0.125, 0.862, -0.22), (0.125, 1.105, -0.22), 0.0130)
    k.bar("neck-wear", "bell-section", "shade", WORN, (0.125, 0.930, -0.22), (0.125, 0.990, -0.22), 0.0140)
    k.bar("sleeve-neck", "bell-section", "cream", NICKEL, (0.125, 1.050, -0.22), (0.125, 1.095, -0.22), 0.0165)
    k.bar("sleeve-bell", "bell-section", "cream", NICKEL, (0.0, 1.050, -0.22), (0.0, 1.095, -0.22), 0.0185)
    k.bar("brace-front", "bell-section", "cream", NICKEL, (0.113, 0.888, -0.22), (0.018, 0.888, -0.22), 0.0085)
    k.bar("brace-rear", "bell-section", "cream", NICKEL, (0.113, 1.022, -0.22), (0.014, 1.022, -0.22), 0.0085)
    k.bend("tuning-crook", "tuning-slide", "sunflower", BRASS, [(0.125, 1.095, -0.22, 0.0135), (0.125, 1.112, -0.22, 0.0135), (0.118, 1.137, -0.22, 0.014), (0.095, 1.160, -0.22, 0.0145), (0.0625, 1.168, -0.22, 0.015), (0.030, 1.160, -0.22, 0.0145), (0.007, 1.137, -0.22, 0.0145), (0.0, 1.112, -0.22, 0.0145), (0.0, 1.095, -0.22, 0.0145)])
    k.bar("tuning-brace", "tuning-slide", "cream", NICKEL, (0.112, 1.122, -0.22), (0.013, 1.122, -0.22), 0.0070)
    horn(k, "bell", "bell", "sunflower", BRASS, (0.0, 1.060, -0.22), (-0.04, -1.0, 0.0), [(0.0, 0.0145), (0.130, 0.018), (0.240, 0.026), (0.330, 0.038), (0.395, 0.058), (0.438, 0.084), (0.463, 0.109), (0.476, 0.122), (0.482, 0.119)], [(0.470, 0.100), (0.442, 0.071), (0.400, 0.046), (0.330, 0.028), (0.240, 0.015)])
    k.bar("stem-wear", "bell", "shade", WORN, (-0.005, 0.930, -0.22), (-0.008, 0.870, -0.22), 0.0195, 0.0230)
    k.ball("bell-throat", "bell", "shade", WORN, (-0.016, 0.664, -0.22), (0.045, 0.002, 0.045))
    mouth(k, "bell-mouth", "bell", "sunflower", (0.0, 1.060, -0.22), (-0.04, -1.0, 0.0), 0.4822, 0.4834, 0.096)
    mouth(k, "bell-throat", "bell", "shade", (0.0, 1.060, -0.22), (-0.04, -1.0, 0.0), 0.4836, 0.4848, 0.042)
    k.own_bead("dent-bruise", "bell-dent", "shade", WORN, (0.022, 0.035, -0.006), (0.030, 0.009, 0.036))
    k.own_rope("dent-crease", "bell-dent", "ink", WORN, (0.012, 0.043, -0.018), (0.032, 0.043, 0.008), 0.0055)
    k.front = {"peg": dict(e=-0.05, f=-0.05), "cone": dict(e=-0.04, f=-0.04, p=-0.1), "leg-2": dict(f=0.02), "foot-2": dict(f=0.02), "bell-throat": dict(e=-0.06, f=-0.06, p=-0.2), "bell-mouth": dict(e=-0.07, f=-0.07, p=-0.2), "case-wall": dict(e=0.15, f=0.5, p=0.01), "closure-band": dict(e=0.151, f=0.501), "case-foot-1": dict(p=-0.1), "lid-rim": dict(e=0.15, f=0.5), "lid-top": dict(e=-0.01, f=-0.01), "sticker-ghost": dict(e=-0.02), "lid-scuff": dict(e=-0.03), "rest-bell": dict(e=-0.005), "wall-tear": dict(e=0.02, f=0.6), "wall-tear-flap": dict(e=0.021, f=0.6), "end-scuff": dict(e=0.02, f=0.6), "handle": dict(f=0.7), "latch-1": dict(e=0.03, f=0.8, p=0.02), "latch-2": dict(e=0.03, f=0.6, p=0.02), "hinge-1": dict(e=-0.05, f=0.8), "hinge-2": dict(e=-0.05, f=0.6), "barrel-a": dict(e=0.01, f=0.01), "barrel-b": dict(e=0.01, f=0.01), "ferrule-a": dict(e=0.02, f=0.01), "ferrule-b": dict(e=0.02, f=0.01), "lock-nut": dict(e=0.02, f=0.01), "mouthpiece-cup": dict(e=-0.02, f=-0.02, p=0.05), "neck-wear": dict(e=0.01, f=0.01, p=0.01), "sleeve-neck": dict(e=0.02, f=0.02), "sleeve-bell": dict(e=0.02, f=0.03), "stem-wear": dict(e=0.01, f=0.03), "brace-front": dict(e=-0.005), "brace-rear": dict(e=-0.005), "tuning-brace": dict(e=-0.005), "dent-bruise": dict(e=0.02, f=0.0, p=0.2), "dent-crease": dict(e=0.03, f=0.0, p=0.21), "slide-knob": dict(e=-0.005, f=-0.005), "bell": dict(p=-0.05)}
    return (
        text("The character: a gold trombone hangs bell down like a hat on a cherry felt cone, its fat lopsided bell leaning away from the long cream paperclip of the slide, the gold hook of the tuning bow on top; three black legs in cherry boots carry it, and behind it lies a puffy sky-blue coffin of a case.", "Die Figur: eine goldene Posaune hängt mit dem Schallstück nach unten wie ein Hut auf einem kirschroten Filzkegel, das dicke schiefe Schallstück lehnt sich von der langen cremeweißen Büroklammer des Zugs weg, oben der goldene Haken des Stimmbogens; drei schwarze Beine in kirschroten Stiefeln tragen sie, dahinter liegt ein praller himmelblauer Sargkoffer."),
        text("Bell mouth 244 mm instead of 207 mm and 19 mm off the axis, slide tubes 25 mm instead of 14.5 mm, gooseneck 26 mm, bows 26 to 30 mm, braces 17 mm, mouthpiece cup 68 mm instead of 39 mm, felt cone 100 mm wide and peeping out below the bell, legs 20 mm with boots of 30 mm, walls 20 mm, handle a hanging 26 mm smile; tube spacing, heights, case and feet stand where the real ones do. Pen 0.09 (0.23 mm contour) so that the thin tubes keep their colour.", "Schallstückrand 244 mm statt 207 mm und 19 mm aus der Achse, Zugrohre 25 mm statt 14,5 mm, Schwanenhals 26 mm, Bögen 26 bis 30 mm, Stege 17 mm, Mundstückkessel 68 mm statt 39 mm, Filzkegel 100 mm breit und unter dem Schallstück hervorschauend, Beine 20 mm mit Stiefeln von 30 mm, Wände 20 mm, Griff ein hängendes Lächeln von 26 mm; Rohrabstand, Höhen, Koffer und Füße stehen am wahren Ort. Stift 0,09 (0,23 mm Kontur), damit die dünnen Rohre ihre Farbe behalten."),
        text("Bell and mouthpiece are hollow turned shells with an inner skin, a cocoa throat 80 mm inside, drawn on the mouth with an inner ring where the bell is seen head-on; the case is a hollow tub and a hollow lid, each one wall ring with a floor and cherry plush, two foam rests in the tub. The chromed inner tubes are sky blue and show when the slide goes out. Traces of use: the cocoa bruise with an ink crease on the bell flare, bare cocoa bands on the gooseneck and on the bell stem, torn tolex on the near wall, scuffed bell end, the green ghost of a sticker and a pale scuff on the lid.", "Schallstück und Mundstück sind hohle gedrehte Schalen mit Innenhaut, der kakaobraune Schlund 80 mm tief, auf der Mündung mit einem Innenring gezeichnet, wo das Schallstück von vorn gesehen wird; der Koffer ist eine hohle Wanne und ein hohler Deckel, je ein Wandring mit Boden und kirschrotem Plüsch, in der Wanne zwei Schaumauflagen. Die verchromten Innenrohre sind himmelblau und zeigen sich, wenn der Zug ausfährt. Gebrauchsspuren: der kakaobraune Bluterguss mit Tuschefalte am Schallstück, blanke kakaobraune Bänder an Schwanenhals und Schallstückrohr, gerissenes Tolex an der nahen Wand, verschrammtes Schallstückende, der grüne Schatten eines Aufklebers und eine helle Schramme auf dem Deckel."),
        text("Mouthpiece receiver and bell receiver, handle posts, cup and saddle of the water key.", "Mundstückhülse und Schallstückhülse, Griffböckchen, Kappe und Sattel der Wasserklappe."),
    )


def toy(k):
    k.pen = 0.06
    k.bar("mast", "stand", "ink", STEEL, (0.0, 0.160, -0.22), (0.0, 0.495, -0.22), 0.018)
    k.bead("hub", "stand", "ink", STEEL, (0.0, 0.172, -0.22), (0.034, 0.032, 0.034))
    k.bead("clamp", "stand", "ink", STEEL, (0.0, 0.485, -0.22), (0.032, 0.024, 0.032))
    k.bar("peg", "stand-peg", "ink", STEEL, (0.0, 0.500, -0.22), (0.0, 0.780, -0.22), 0.013)
    k.egg("cone", "stand-peg", "cherry", FELT, "y", [(0.530, 0.0, 0.036, 0.036), (0.545, 0.0, 0.060, 0.060), (0.590, 0.0, 0.056, 0.056), (0.650, 0.0, 0.028, 0.028), (0.790, 0.0, 0.014, 0.014)], cz=-0.22)
    for tag in ("1", "2", "3"):
        k.own_rope("leg-" + tag, "leg-" + tag, "ink", STEEL, (0.0, 0.0, 0.0), (0.262, 0.0, 0.0), 0.013)
        k.own_rope("foot-" + tag, "leg-" + tag, "cherry", FELT, (0.236, 0.0, 0.0), (0.275, 0.0, 0.0), 0.0215)
    outline = [(-0.346, 0.232), (-0.332, 0.194), (-0.295, 0.186), (-0.040, 0.184), (0.220, 0.187), (0.502, 0.226), (0.526, 0.248), (0.526, 0.372), (0.502, 0.394), (0.220, 0.433), (-0.040, 0.436), (-0.295, 0.434), (-0.332, 0.426), (-0.346, 0.388)]
    plate(k, "case-floor", "case", "sky", TOLEX, 0.012, 0.012, [(-0.345, 0.088), (-0.318, 0.120), (-0.040, 0.126), (0.220, 0.122), (0.495, 0.085), (0.524, 0.072)])
    wall(k, "case-wall", "case", "sky", TOLEX, outline, 0.075, 0.014, 0.070)
    wall(k, "closure-band", "case", "shade", ALU, outline, 0.150, 0.016, 0.018)
    plate(k, "case-pad", "case", "cherry", PLUSH, 0.033, 0.009, [(-0.330, 0.075), (-0.305, 0.108), (-0.040, 0.114), (0.220, 0.110), (0.482, 0.075), (0.510, 0.064)])
    k.box("rest-bell", "case", "cherry", PLUSH, -0.110, 0.070, 0.31, 0.026, 0.030, 0.098)
    k.box("rest-slide", "case", "cherry", PLUSH, 0.310, 0.064, 0.31, 0.026, 0.024, 0.080)
    k.box("latch-1", "case", "cream", HARDWARE, -0.250, 0.144, 0.166, 0.036, 0.034, 0.010)
    k.box("latch-2", "case", "cream", HARDWARE, 0.180, 0.144, 0.168, 0.036, 0.034, 0.010)
    k.bend("handle", "case", "ink", GRIP, [(-0.045, 0.098, 0.174, 0.015), (-0.028, 0.094, 0.160, 0.017), (0.030, 0.086, 0.158, 0.019), (0.088, 0.094, 0.160, 0.017), (0.105, 0.098, 0.174, 0.015)], sagittal=False)
    k.bead("wall-tear", "case", "cream", TORN, (0.170, 0.058, 0.171), (0.056, 0.034, 0.005))
    k.bead("end-scuff", "case", "cream", TORN, (-0.225, 0.040, 0.170), (0.090, 0.026, 0.005))
    wall(k, "lid-rim", "case-lid", "sky", TOLEX, outline, 0.206, 0.014, 0.036)
    plate(k, "lid-foam", "case-lid", "cherry", PLUSH, 0.218, 0.009, [(-0.330, 0.075), (-0.305, 0.108), (-0.040, 0.114), (0.220, 0.110), (0.482, 0.075), (0.510, 0.064)])
    k.egg("lid-top", "case-lid", "sky", TOLEX, "x", [(-0.359, 0.234, 0.010, 0.082), (-0.330, 0.236, 0.012, 0.125), (-0.040, 0.238, 0.013, 0.1395), (0.220, 0.238, 0.013, 0.135), (0.505, 0.236, 0.012, 0.096), (0.539, 0.234, 0.010, 0.072)], exponent=7, cz=0.31)
    k.bead("sticker-ghost", "case-lid", "grass", TORN, (0.025, 0.251, 0.300), (0.080, 0.004, 0.056))
    k.bead("lid-scuff", "case-lid", "cream", TORN, (0.360, 0.250, 0.275), (0.100, 0.004, 0.040))
    for tag, z in (("a", -0.114), ("b", -0.224)):
        k.bar("inner-" + tag, "slide", "sky", CHROME, (0.127, 0.800, z), (0.127, 0.130, z), 0.0140)
        k.bar("barrel-" + tag, "slide", "cream", NICKEL, (0.127, 0.842, z), (0.127, 0.800, z), 0.0210)
        k.bar("outer-" + tag, "outer-slide", "cream", NICKEL, (0.127, 0.755, z), (0.127, 0.130, z), 0.0185)
    k.bar("inner-brace", "slide", "cream", NICKEL, (0.127, 0.826, -0.206), (0.127, 0.826, -0.132), 0.0145)
    horn(k, "mouthpiece", "mouthpiece", "cream", SILVER, (0.127, 0.852, -0.116), (0.0, 1.0, 0.0), [(0.0, 0.015), (0.028, 0.018), (0.056, 0.036), (0.080, 0.042), (0.090, 0.038)], [(0.080, 0.030), (0.053, 0.015)])
    k.bead("mouthpiece-cup", "mouthpiece", "shade", SILVER, (0.127, 0.921, -0.116), (0.024, 0.003, 0.024))
    hairpin(k, "slide-bow", "outer-slide", "sunflower", BRASS, 0.127, [(0.140, -0.224), (0.108, -0.224), (0.078, -0.212), (0.056, -0.190), (0.050, -0.169), (0.056, -0.148), (0.078, -0.126), (0.108, -0.114), (0.140, -0.114)], 0.0195)
    k.bar("grip-brace", "outer-slide", "cream", NICKEL, (0.127, 0.725, -0.206), (0.127, 0.725, -0.132), 0.0145)
    k.bar("gooseneck", "bell-section", "sunflower", BRASS, (0.127, 0.865, -0.22), (0.127, 1.100, -0.22), 0.0190)
    k.bar("neck-wear", "bell-section", "shade", WORN, (0.127, 0.930, -0.22), (0.127, 0.985, -0.22), 0.0200)
    k.bar("sleeve-neck", "bell-section", "cream", NICKEL, (0.127, 1.055, -0.22), (0.127, 1.085, -0.22), 0.0230)
    k.bar("sleeve-bell", "bell-section", "cream", NICKEL, (-0.002, 1.055, -0.22), (-0.002, 1.085, -0.22), 0.0240)
    k.bar("brace-front", "bell-section", "cream", NICKEL, (0.112, 0.880, -0.22), (0.022, 0.880, -0.22), 0.0145)
    k.bar("brace-rear", "bell-section", "cream", NICKEL, (0.112, 1.012, -0.22), (0.018, 1.012, -0.22), 0.0145)
    k.bend("tuning-crook", "tuning-slide", "sunflower", BRASS, [(0.127, 1.085, -0.22, 0.0190), (0.127, 1.103, -0.22, 0.0190), (0.121, 1.129, -0.22, 0.0195), (0.097, 1.155, -0.22, 0.0200), (0.0625, 1.163, -0.22, 0.0205), (0.028, 1.155, -0.22, 0.0200), (0.004, 1.129, -0.22, 0.0200), (-0.002, 1.103, -0.22, 0.0200), (-0.002, 1.085, -0.22, 0.0200)])
    horn(k, "bell", "bell", "sunflower", BRASS, (-0.002, 1.060, -0.22), (-0.045, -1.0, 0.0), [(0.0, 0.020), (0.180, 0.024), (0.320, 0.041), (0.395, 0.063), (0.448, 0.098), (0.480, 0.124), (0.490, 0.119)], [(0.460, 0.084), (0.405, 0.050), (0.330, 0.028), (0.240, 0.016)])
    k.bar("stem-wear", "bell", "shade", WORN, (-0.007, 0.940, -0.22), (-0.011, 0.850, -0.22), 0.0240, 0.0290)
    k.ball("bell-throat", "bell", "shade", WORN, (-0.020, 0.658, -0.22), (0.047, 0.002, 0.047))
    mouth(k, "bell-mouth", "bell", "sunflower", (-0.002, 1.060, -0.22), (-0.045, -1.0, 0.0), 0.4902, 0.4916, 0.088)
    mouth(k, "bell-throat", "bell", "shade", (-0.002, 1.060, -0.22), (-0.045, -1.0, 0.0), 0.4918, 0.4932, 0.040)
    k.own_bead("dent-bruise", "bell-dent", "shade", WORN, (0.028, 0.044, -0.006), (0.038, 0.012, 0.046))
    k.front = {"peg": dict(e=-0.05, f=-0.05), "cone": dict(e=-0.04, f=-0.04, p=-0.1), "leg-2": dict(f=0.02), "foot-2": dict(f=0.02), "bell-throat": dict(e=-0.06, f=-0.06, p=-0.2), "bell-mouth": dict(e=-0.07, f=-0.07, p=-0.2), "case-wall": dict(e=0.15, f=0.5, p=0.01), "closure-band": dict(e=0.151, f=0.501), "lid-rim": dict(e=0.15, f=0.5), "lid-top": dict(e=-0.01, f=-0.01), "sticker-ghost": dict(e=-0.02), "lid-scuff": dict(e=-0.03), "rest-bell": dict(e=-0.005), "wall-tear": dict(e=0.02, f=0.6), "end-scuff": dict(e=0.02, f=0.6), "handle": dict(f=0.7), "latch-1": dict(e=0.03, f=0.8, p=0.02), "latch-2": dict(e=0.03, f=0.6, p=0.02), "barrel-a": dict(e=0.01, f=0.01), "barrel-b": dict(e=0.01, f=0.01), "slide-bow": dict(e=-0.08, f=-0.005), "mouthpiece-cup": dict(e=-0.02, f=-0.02, p=0.05), "neck-wear": dict(e=0.01, f=0.01, p=0.01), "sleeve-neck": dict(e=0.02, f=0.02), "sleeve-bell": dict(e=0.02, f=0.03), "stem-wear": dict(e=0.01, f=0.03), "brace-front": dict(e=-0.005), "brace-rear": dict(e=-0.005), "dent-bruise": dict(e=0.02, p=0.2), "bell": dict(p=-0.05)}
    return (
        text("The toy: the gold trombone with its lopsided bell on the cherry cone, the cream paperclip of the slide beside it, three ink legs in cherry boots, the puffy sky-blue coffin case behind.", "Das Spielzeug: die goldene Posaune mit ihrem schiefen Schallstück auf dem kirschroten Kegel, daneben die cremeweiße Büroklammer des Zugs, drei Tuschebeine in kirschroten Stiefeln, dahinter der pralle himmelblaue Sargkoffer."),
        text("Slide tubes 37 mm at 110 mm spacing, gooseneck 38 mm, bows 38 to 41 mm, braces 29 mm, bell mouth 248 mm and 24 mm off the axis, mouthpiece cup 84 mm, cone 120 mm, mast 36 mm, legs 26 mm with boots of 44 mm, walls 28 mm, band 36 mm, latches 72 by 68 mm. Pen 0.06 (0.15 mm contour).", "Zugrohre 37 mm mit 110 mm Abstand, Schwanenhals 38 mm, Bögen 38 bis 41 mm, Stege 29 mm, Schallstückrand 248 mm und 24 mm aus der Achse, Mundstückkessel 84 mm, Kegel 120 mm, Mast 36 mm, Beine 26 mm mit Stiefeln von 44 mm, Wände 28 mm, Band 36 mm, Verschlüsse 72 mal 68 mm. Stift 0,06 (0,15 mm Kontur)."),
        text("Bell, mouthpiece, tub and lid stay hollow; ferrules, lock nut and knob are merged into their hoses, the torn tolex is one patch. Traces of use: bruise on the flare, bare bands on gooseneck and stem, torn tolex, scuffed end, sticker ghost and scuff on the lid.", "Schallstück, Mundstück, Wanne und Deckel bleiben hohl; Zwingen, Überwurfmutter und Knopf sind in ihre Schläuche aufgegangen, das gerissene Tolex ist ein Fleck. Gebrauchsspuren: Bluterguss am Schallstück, blanke Bänder an Schwanenhals und Rohr, gerissenes Tolex, verschrammtes Ende, Aufkleberschatten und Schramme auf dem Deckel."),
        text("Water key, tuning brace, clamp screw, hinges, case feet, dent crease and everything omitted at 1:50.", "Wasserklappe, Stimmbogensteg, Klemmschraube, Scharniere, Kofferfüße, Dellenfalte und alles bei 1:50 Weggelassene."),
    )


def pictogram(k):
    k.pen = 0.05
    k.bar("mast", "stand", "ink", STEEL, (-0.006, 0.170, -0.22), (-0.006, 0.500, -0.22), 0.024, 0.020)
    k.bar("peg", "stand-peg", "ink", STEEL, (-0.006, 0.500, -0.22), (-0.006, 0.760, -0.22), 0.016)
    k.egg("cone", "stand-peg", "cherry", FELT, "y", [(0.500, -0.010, 0.050, 0.050), (0.520, -0.010, 0.078, 0.078), (0.570, -0.010, 0.074, 0.074), (0.640, -0.010, 0.032, 0.032), (0.770, -0.006, 0.017, 0.017)], cz=-0.22)
    for tag in ("1", "2", "3"):
        k.own_rope("leg-" + tag, "leg-" + tag, "ink", STEEL, (0.0, 0.0, 0.0), (0.280, 0.0, 0.0), 0.019)
    outline = [(-0.340, 0.240), (-0.318, 0.196), (-0.040, 0.190), (0.210, 0.195), (0.495, 0.234), (0.520, 0.262), (0.520, 0.358), (0.495, 0.386), (0.210, 0.425), (-0.040, 0.430), (-0.318, 0.424), (-0.340, 0.380)]
    plate(k, "case-floor", "case", "sky", TOLEX, 0.015, 0.015, [(-0.338, 0.080), (-0.310, 0.112), (-0.040, 0.118), (0.210, 0.114), (0.490, 0.076), (0.518, 0.060)])
    wall(k, "case-wall", "case", "sky", TOLEX, outline, 0.072, 0.020, 0.070)
    wall(k, "closure-band", "case", "shade", ALU, outline, 0.148, 0.0205, 0.027)
    plate(k, "case-pad", "case", "cherry", PLUSH, 0.040, 0.012, [(-0.318, 0.066), (-0.292, 0.095), (-0.040, 0.101), (0.210, 0.097), (0.472, 0.062), (0.500, 0.050)])
    k.bar("handle", "case", "ink", GRIP, (-0.040, 0.075, 0.168), (0.100, 0.075, 0.168), 0.027)
    k.bead("wall-tear", "case", "cream", TORN, (-0.225, 0.062, 0.170), (0.095, 0.046, 0.006))
    k.box("latch", "case", "cream", HARDWARE, 0.225, 0.140, 0.172, 0.052, 0.046, 0.012)
    wall(k, "lid-rim", "case-lid", "sky", TOLEX, outline, 0.206, 0.020, 0.034)
    plate(k, "lid-foam", "case-lid", "cherry", PLUSH, 0.208, 0.012, [(-0.318, 0.066), (-0.292, 0.095), (-0.040, 0.101), (0.210, 0.097), (0.472, 0.062), (0.500, 0.050)])
    k.egg("lid-top", "case-lid", "sky", TOLEX, "x", [(-0.360, 0.230, 0.014, 0.085), (-0.320, 0.233, 0.016, 0.130), (-0.040, 0.234, 0.017, 0.140), (0.210, 0.234, 0.017, 0.135), (0.500, 0.233, 0.016, 0.094), (0.540, 0.230, 0.014, 0.064)], exponent=7, cz=0.31)
    k.bead("sticker-ghost", "case-lid", "grass", TORN, (0.040, 0.251, 0.310), (0.110, 0.005, 0.078))
    k.bar("inner-a", "slide", "sky", CHROME, (0.136, 0.835, -0.098), (0.136, 0.130, -0.098), 0.0215)
    k.bar("inner-b", "slide", "sky", CHROME, (0.136, 0.835, -0.236), (0.136, 0.130, -0.236), 0.0215)
    k.bar("inner-brace", "slide", "cream", NICKEL, (0.136, 0.838, -0.232), (0.136, 0.838, -0.104), 0.0270)
    k.egg("mouthpiece", "mouthpiece", "cream", SILVER, "y", [(0.850, 0.136, 0.026, 0.026), (0.885, 0.136, 0.030, 0.030), (0.915, 0.136, 0.050, 0.050), (0.948, 0.136, 0.054, 0.054), (0.960, 0.136, 0.046, 0.046)], cz=-0.100)
    k.bar("outer-a", "outer-slide", "cream", NICKEL, (0.136, 0.735, -0.098), (0.136, 0.155, -0.098), 0.0265)
    k.bar("outer-b", "outer-slide", "cream", NICKEL, (0.136, 0.735, -0.236), (0.136, 0.155, -0.236), 0.0265)
    hairpin(k, "slide-bow", "outer-slide", "sunflower", BRASS, 0.136, [(0.175, -0.236), (0.125, -0.236), (0.080, -0.214), (0.060, -0.167), (0.080, -0.120), (0.125, -0.098), (0.175, -0.098)], 0.0275)
    k.bar("gooseneck", "bell-section", "sunflower", BRASS, (0.132, 0.880, -0.22), (0.132, 1.085, -0.22), 0.0260)
    k.bar("brace", "bell-section", "cream", NICKEL, (0.115, 0.975, -0.22), (0.015, 0.975, -0.22), 0.0230)
    k.bend("tuning-crook", "tuning-slide", "sunflower", BRASS, [(0.132, 1.070, -0.22, 0.0265), (0.132, 1.092, -0.22, 0.0265), (0.124, 1.124, -0.22, 0.0270), (0.098, 1.149, -0.22, 0.0270), (0.062, 1.157, -0.22, 0.0275), (0.026, 1.149, -0.22, 0.0270), (0.000, 1.124, -0.22, 0.0270), (-0.008, 1.092, -0.22, 0.0265), (-0.008, 1.070, -0.22, 0.0265)])
    horn(k, "bell", "bell", "sunflower", BRASS, (-0.008, 1.070, -0.22), (-0.060, -1.0, 0.0), [(0.0, 0.0265), (0.220, 0.032), (0.380, 0.062), (0.460, 0.106), (0.506, 0.134), (0.518, 0.126)], [(0.470, 0.084), (0.390, 0.040), (0.270, 0.019)])
    k.bar("stem-wear", "bell", "shade", WORN, (-0.019, 0.885, -0.22), (-0.024, 0.800, -0.22), 0.0320, 0.0400)
    k.ball("bell-throat", "bell", "shade", WORN, (-0.034, 0.640, -0.22), (0.062, 0.003, 0.062))
    mouth(k, "bell-throat", "bell", "shade", (-0.008, 1.070, -0.22), (-0.060, -1.0, 0.0), 0.5182, 0.5200, 0.062)
    k.own_bead("dent-bruise", "bell-dent", "shade", WORN, (0.036, 0.060, -0.010), (0.046, 0.016, 0.056))
    k.front = {"peg": dict(e=-0.05, f=-0.05), "cone": dict(e=-0.04, f=-0.04, p=-0.1), "leg-2": dict(f=-0.05), "bell-throat": dict(e=-0.06, f=-0.06, p=-0.2), "case-wall": dict(e=0.15, f=0.5, p=0.01), "closure-band": dict(e=0.151, f=0.501), "lid-rim": dict(e=0.15, f=0.5), "lid-top": dict(e=-0.01, f=-0.01), "sticker-ghost": dict(e=-0.02), "wall-tear": dict(e=0.02, f=0.6), "handle": dict(f=0.7, e=0.02), "latch": dict(e=0.03, f=0.6, p=0.02), "inner-brace": dict(e=0.01, f=0.01), "slide-bow": dict(e=-0.08, f=-0.005), "stem-wear": dict(e=0.01, f=0.03), "brace": dict(e=-0.005), "dent-bruise": dict(e=0.02, p=0.2), "bell": dict(p=-0.05)}
    return (
        text("The pictogram: a gold hook ending in a big lopsided bell on a cherry cone, a cream paperclip beside it, a black tripod, a sky-blue coffin with a cocoa belt.", "Das Piktogramm: ein goldener Haken, der in einem großen schiefen Schallstück auf einem kirschroten Kegel endet, daneben eine cremeweiße Büroklammer, ein schwarzes Dreibein, ein himmelblauer Sarg mit kakaobraunem Gürtel."),
        text("Slide tubes 53 mm at 138 mm spacing instead of 98 mm so that the paperclip stays open, gooseneck and bow 52 to 55 mm, one brace of 46 mm, bell mouth 268 mm and 39 mm off the axis, mouthpiece 108 mm, cone 156 mm, mast 48 to 40 mm, legs 38 mm, walls 40 mm, belt 54 mm, handle 54 mm. Pen 0.05 (0.13 mm contour).", "Zugrohre 53 mm mit 138 mm Abstand statt 98 mm, damit die Büroklammer offen bleibt, Schwanenhals und Bogen 52 bis 55 mm, ein Steg von 46 mm, Schallstückrand 268 mm und 39 mm aus der Achse, Mundstück 108 mm, Kegel 156 mm, Mast 48 bis 40 mm, Beine 38 mm, Wände 40 mm, Gürtel 54 mm, Griff 54 mm. Stift 0,05 (0,13 mm Kontur)."),
        text("One brace for two, one swollen latch for two, barrels merged into the inner brace, boots into the legs, foam rests into the pad; bell, tub and lid stay hollow, the mouthpiece is solid. Traces of use: bruise on the flare, bare band on the stem, torn tolex at the bell end, sticker ghost.", "Ein Steg für zwei, ein geschwollener Verschluss für zwei, die Hülsen in den Innensteg, die Stiefel in die Beine, die Schaumauflagen in die Einlage aufgegangen; Schallstück, Wanne und Deckel bleiben hohl, das Mundstück ist voll. Gebrauchsspuren: Bluterguss am Schallstück, blankes Band am Rohr, gerissenes Tolex am Schallstückende, Aufkleberschatten."),
        text("Tuning sleeves, grip brace, neck wear, end scuff, lid scuff, hub and clamp and everything omitted at 1:100.", "Stimmzughülsen, Griffsteg, blankes Band am Schwanenhals, Schrammen an Ende und Deckel, Nabe und Klemme und alles bei 1:100 Weggelassene."),
    )


def confetti(k):
    k.pen = 0.04
    k.bar("mast", "stand", "ink", STEEL, (-0.010, 0.170, -0.22), (-0.010, 0.500, -0.22), 0.026)
    k.egg("cone", "stand-peg", "cherry", FELT, "y", [(0.440, -0.020, 0.060, 0.060), (0.465, -0.020, 0.098, 0.098), (0.530, -0.020, 0.092, 0.092), (0.620, -0.014, 0.034, 0.034), (0.760, -0.010, 0.020, 0.020)], cz=-0.22)
    for tag in ("1", "2", "3"):
        k.own_rope("leg-" + tag, "leg-" + tag, "ink", STEEL, (0.0, 0.0, 0.0), (0.274, 0.0, 0.0), 0.022)
    plate(k, "case-tub", "case", "sky", TOLEX, 0.068, 0.068, [(-0.360, 0.095), (-0.310, 0.132), (-0.030, 0.140), (0.210, 0.134), (0.490, 0.096), (0.540, 0.070)])
    plate(k, "case-pad", "case", "cherry", PLUSH, 0.136, 0.010, [(-0.300, 0.064), (-0.270, 0.088), (-0.030, 0.094), (0.210, 0.088), (0.440, 0.058), (0.470, 0.048)])
    k.bar("handle", "case", "ink", GRIP, (-0.030, 0.075, 0.175), (0.090, 0.075, 0.175), 0.032)
    plate(k, "lid", "case-lid", "sky", TOLEX, 0.200, 0.050, [(-0.360, 0.085), (-0.310, 0.130), (-0.030, 0.140), (0.210, 0.132), (0.490, 0.094), (0.540, 0.062)])
    k.bead("sticker-ghost", "case-lid", "grass", TORN, (0.050, 0.251, 0.310), (0.150, 0.006, 0.086))
    k.egg("inner-slide", "slide", "sky", CHROME, "y", [(0.120, 0.156, 0.030, 0.056), (0.140, 0.156, 0.036, 0.066), (0.840, 0.156, 0.036, 0.066), (0.860, 0.156, 0.030, 0.056)], cz=-0.165)
    k.bead("mouthpiece", "mouthpiece", "cream", SILVER, (0.156, 0.905, -0.100), (0.058, 0.062, 0.058))
    k.egg("outer-slide", "outer-slide", "cream", NICKEL, "y", [(0.034, 0.156, 0.026, 0.040), (0.050, 0.156, 0.040, 0.068), (0.090, 0.156, 0.046, 0.088), (0.700, 0.156, 0.046, 0.088), (0.735, 0.156, 0.040, 0.076)], cz=-0.165)
    k.box("slide-slot", "outer-slide", "ink", NICKEL, 0.156, 0.390, -0.165, 0.049, 0.255, 0.018)
    k.bend("neck-and-bow", "bell-section", "sunflower", BRASS, [(0.150, 0.890, -0.22, 0.037), (0.150, 1.060, -0.22, 0.037), (0.141, 1.102, -0.22, 0.038), (0.110, 1.136, -0.22, 0.038), (0.066, 1.147, -0.22, 0.039), (0.022, 1.136, -0.22, 0.038), (-0.009, 1.102, -0.22, 0.038), (-0.018, 1.060, -0.22, 0.037), (-0.018, 0.990, -0.22, 0.037)])
    k.egg("bell", "bell", "sunflower", BRASS, "y", [(1.000, -0.018, 0.037, 0.037), (0.820, -0.022, 0.048, 0.050), (0.660, -0.040, 0.092, 0.104), (0.560, -0.060, 0.148, 0.172), (0.535, -0.060, 0.142, 0.166)], cz=-0.22)
    k.bead("bell-throat", "bell", "shade", WORN, (-0.060, 0.532, -0.22), (0.054, 0.004, 0.064))
    k.own_bead("dent-bruise", "bell-dent", "shade", WORN, (0.040, 0.086, -0.012), (0.062, 0.020, 0.072))
    k.front = {"mast": dict(e=-0.05, f=-0.05), "cone": dict(e=-0.04, f=-0.04, p=-0.1), "leg-2": dict(f=-0.10), "lid": dict(e=0.01, f=0.01), "sticker-ghost": dict(e=-0.02), "case-pad": dict(e=-0.02), "handle": dict(e=0.02, f=0.3), "bell-throat": dict(e=-0.06, f=-0.06, p=-0.2), "slide-slot": dict(e=-0.10, f=0.02, p=-0.02), "outer-slide": dict(e=0.06), "mouthpiece": dict(f=0.01), "dent-bruise": dict(e=0.02, p=0.2), "bell": dict(e=0.01, p=-0.05)}
    return (
        text("The confetti: a gold hook with a fat bell on a cherry blob, a cream paddle with a black slot for the slide, a black tripod and a sky-blue bean of a case with a green spot.", "Das Konfetti: ein goldener Haken mit dickem Schallstück auf einem kirschroten Klecks, ein cremeweißes Paddel mit schwarzem Schlitz als Zug, ein schwarzes Dreibein und eine himmelblaue Bohne von Koffer mit grünem Punkt."),
        text("Gold hose 74 to 78 mm, bell mouth 296 by 344 mm and 60 mm off the axis, slide a paddle of 92 by 176 mm, mouthpiece 116 mm, cone 196 mm, mast 52 mm, legs 44 mm, handle 64 mm, sticker 300 by 172 mm; the outer box is the true one. Pen 0.04, the thinnest contour that prints (0.1 mm).", "Goldschlauch 74 bis 78 mm, Schallstückrand 296 mal 344 mm und 60 mm aus der Achse, Zug ein Paddel von 92 mal 176 mm, Mundstück 116 mm, Kegel 196 mm, Mast 52 mm, Beine 44 mm, Griff 64 mm, Aufkleber 300 mal 172 mm; die Hüllmaße sind die wahren. Stift 0,04, die dünnste druckbare Kontur (0,1 mm)."),
        text("The paperclip closes to a paddle, its gap is the ink slot; both inner tubes are one sky tongue that shows when the slide goes out; gooseneck, tuning bow and bell stem are one hook; tub and lid are two solid beans with a plush field between them; the bell is filled and carries its cocoa throat as a disc on the mouth. Traces of use: the bruise on the bell and the sticker ghost.", "Die Büroklammer schließt sich zum Paddel, ihre Lücke ist der Tuscheschlitz; beide Innenrohre sind eine himmelblaue Zunge, die beim Ausfahren erscheint; Schwanenhals, Stimmbogen und Schallstückrohr sind ein Haken; Wanne und Deckel sind zwei volle Bohnen mit einem Plüschfeld dazwischen; das Schallstück ist gefüllt und trägt seinen kakaobraunen Schlund als Scheibe auf der Mündung. Gebrauchsspuren: der Bluterguss am Schallstück und der Aufkleberschatten."),
        text("Braces, belt, latches, torn tolex, bare bands and everything omitted at 1:200.", "Stege, Gürtel, Verschlüsse, gerissenes Tolex, blanke Bänder und alles bei 1:200 Weggelassene."),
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
