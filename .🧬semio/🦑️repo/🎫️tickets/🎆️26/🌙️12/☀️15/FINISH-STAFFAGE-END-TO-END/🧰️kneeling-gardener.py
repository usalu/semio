"""🧑‍🌾 Kneeling gardener at 1:200 and 1:500: the realistic drawings (one tube per limb segment, hat, pad, trug, trowel) and the five styled drawings.

Every section of the realistic drawings is typed by hand in bone coordinates (metres along the bone, across it, to the left; half widths) against the
bodies of the two scales: fewer stations than the body, parts merged (clog with toe, sleeve with elbow, glove with thumb, head with neck) and, at 1:500,
hands and trowel fattened to print. A tube is one shape for all three views and follows its bone in every pose. The styled drawings state the sections
of their own hand-typed bodies (see `🧰️b03_board.py`). Run: `python3 🧰️kneeling-gardener.py look|write|suit [realistic|<style>…]`.
"""
import importlib.util, os, sys
spec = importlib.util.spec_from_file_location("board", os.path.join(os.path.dirname(os.path.abspath(__file__)), "🧰️b03_board.py"))
B = importlib.util.module_from_spec(spec)
spec.loader.exec_module(B)
text, poly, decide = B.text, B.poly, B.decide
a = B.Asset("👤️humans", "kneeling-gardener")
ALONG = [0, -0.70711, 0, 0.70711]  # a section stands across its bone
# paint order per view, taken from the 1:100 drawing of this figure: far limbs, trunk, head, near limbs
Z = {
    "pad": (0.5, 0.5, 0.5), "trug": (0.6, 8, 0.6), "weeds": (0.65, 7.9, 0.65),
    "thigh-l": (1, 2.4, 1.6), "shank-l": (1.1, 2.3, 1.5), "clog-l": (1.2, 2.2, 1.4), "sleeve-l": (2.02, 5.02, 4.82), "elbow-l": (2.04, 5.04, 4.84), "forearm-l": (2.1, 5.1, 4.9), "glove-l": (2.2, 5.2, 5),
    "seat": (3.05, 3.85, 3.85), "shirt-waist": (3.19, 3.99, 3.99), "shirt": (3.2, 4, 4), "head": (5, 6, 6), "sunhat": (5.8, 6.8, 6.8),
    "thigh-r": (6, 2.4, 1.6), "shank-r": (6.1, 2.3, 1.5), "clog-r": (6.2, 2.2, 1.4), "sleeve-r": (7.42, 5.02, 4.82), "elbow-r": (7.44, 5.04, 4.84), "forearm-r": (7.5, 5.1, 4.9), "glove-r": (7.6, 5.2, 5), "trowel": (7.82, 7.4, 4.84),
}
SKIN, LINEN, CANVAS, CLOG, GLOVE, STRAW, STEEL = (0.86, "skin"), (0.88, "linen"), (0.45, "canvas"), (0.3, "rubber-clog"), (0.6, "glove"), (0.8, "straw"), (0.7, "steel")


def tube(id, bone, look, region, stations, exponent=2, regions=None):
    """One limb tube per view: stations are (along, across, left, half width, half depth)."""
    out = []
    for i in range(3):
        s = {"id": id, "bone": bone, "role": "body", "z": Z[id][i], "filled": True, "tone": look[0]}
        if regions:
            s["regions"] = regions
        else:
            s["region"] = region
        s.update(material=look[1], kind="loft", sections=[{"at": [x, y, z], "rx": rx, "ry": ry, "exponent": exponent, "rotation": ALONG} for x, y, z, rx, ry in stations])
        out.append(s)
    return out


def side(sign, coarse):
    """The limbs of one side (sign +1 left, -1 right)."""
    t = "l" if sign > 0 else "r"
    out = [
        tube("thigh-" + t, "thigh-" + t, CANVAS, "trousers", [(-0.048, 0, -0.004 * sign, 0.063, 0.074), (0.034, 0.006, 0, 0.089, 0.099), (0.322, 0.008, 0, 0.065, 0.072), (0.461, 0.002, 0, 0.034, 0.035)] if coarse else [(-0.048, 0, -0.004 * sign, 0.063, 0.074), (0.034, 0.006, 0, 0.089, 0.099), (0.151, 0.01, 0, 0.083, 0.09), (0.322, 0.008, 0, 0.065, 0.072), (0.416, 0.005, 0, 0.058, 0.062), (0.461, 0.002, 0, 0.034, 0.035)]),
        tube("shank-" + t, "shank-" + t, CANVAS, "trousers", [(-0.05, 0.004, 0, 0.036, 0.036), (0.006, 0.004, 0, 0.059, 0.063), (0.406, 0, 0, 0.036, 0.039)] if coarse else [(-0.05, 0.004, 0, 0.034, 0.034), (0.006, 0.004, 0, 0.059, 0.063), (0.13, -0.009, 0, 0.057, 0.065), (0.351, -0.002, 0, 0.045, 0.051), (0.406, 0, 0, 0.034, 0.039)]),
        tube("clog-" + t, "foot-" + t, CLOG, "clogs", [(-0.073, -0.053, 0, 0.028, 0.021), (0.084, -0.035, 0, 0.048, 0.04), (0.21, -0.053, 0, 0.019, 0.014)] if coarse else [(-0.073, -0.053, 0, 0.028, 0.021), (-0.035, -0.035, 0, 0.04, 0.04), (0.084, -0.035, 0.002 * sign, 0.048, 0.04), (0.169, -0.044, 0, 0.047, 0.03), (0.21, -0.053, -0.007 * sign, 0.019, 0.014)]),
    ]
    if coarse:
        out.append(tube("sleeve-" + t, "upper-arm-" + t, LINEN, "shirt-sleeves", [(-0.054, 0, -0.011 * sign, 0.036, 0.036), (0.01, 0.001, 0, 0.052, 0.055), (0.228, 0.002, 0, 0.05, 0.054), (0.326, -0.002, 0, 0.036, 0.036)]))
        out.append(tube("forearm-" + t, "forearm-" + t, SKIN, "forearms", [(-0.032, 0, 0, 0.036, 0.036), (0.031, 0.003, 0, 0.042, 0.042), (0.254, 0, -0.036 if sign > 0 else 0, 0.036, 0.036)]))
    else:
        out.append(tube("sleeve-" + t, "upper-arm-" + t, LINEN, "shirt-sleeves", [(-0.054, 0, -0.011 * sign, 0.018, 0.02), (-0.03, 0, -0.006 * sign, 0.04, 0.043), (0.01, 0.001, 0, 0.051, 0.054), (0.228, 0.002, 0, 0.05, 0.054)]))
        out.append(tube("elbow-" + t, "upper-arm-" + t, SKIN, "forearms", [(0.213, 0.002, 0, 0.044, 0.047), (0.292, -0.003, 0, 0.041, 0.04), (0.327, -0.002, 0, 0.026, 0.026)]))
        out.append(tube("forearm-" + t, "forearm-" + t, SKIN, "forearms", [(-0.032, 0, 0, 0.026, 0.025), (0.031, 0.003, -0.004 if sign > 0 else 0, 0.042, 0.042), (0.135, 0.002, -0.019 if sign > 0 else 0, 0.035, 0.035), (0.254, 0, -0.036 if sign > 0 else 0, 0.029, 0.023) if sign > 0 else (0.254, 0, 0, 0.023, 0.029)]))
    if sign > 0:
        out.append(tube("glove-l", "hand-l", GLOVE, "gloves", [(-0.015, 0, -0.036, 0.038, 0.038), (0.05, 0, -0.038, 0.047, 0.038), (0.18, -0.012, -0.036, 0.038, 0.036)] if coarse else [(-0.015, 0, -0.036, 0.03, 0.023), (0.043, 0, -0.042, 0.05, 0.024), (0.133, -0.006, -0.036, 0.046, 0.016), (0.18, -0.019, -0.036, 0.032, 0.012)]))
    else:
        out.append(tube("glove-r", "hand-r", GLOVE, "gloves", [(-0.014, 0, -0.008, 0.036, 0.036), (0.05, -0.004, -0.004, 0.04, 0.043), (0.112, -0.003, 0.004, 0.036, 0.036)] if coarse else [(-0.014, 0, -0.01, 0.02, 0.027), (0.025, -0.003, -0.008, 0.03, 0.039), (0.065, 0.002, 0, 0.04, 0.046), (0.112, -0.003, 0.004, 0.017, 0.02)]))
    return out


def figure(coarse):
    trunk = [
        tube("seat", "pelvis", CANVAS, "trousers", [(-0.098, 0.015, 0, 0.056, 0.047), (-0.02, 0.028, 0, 0.172, 0.122), (0.124, 0, 0, 0.149, 0.1)] if coarse else [(-0.1, 0.014, 0, 0.042, 0.036), (-0.075, 0.024, 0, 0.12, 0.098), (-0.04, 0.03, 0, 0.165, 0.122), (0.01, 0.026, 0, 0.174, 0.122), (0.128, 0, 0, 0.147, 0.099)], 2.2),
        tube("shirt-waist", "lumbar", LINEN, "shirt-torso", [(-0.075, -0.01, 0, 0.17, 0.122), (0.2, -0.011, 0, 0.158, 0.136)] if coarse else [(-0.075, -0.01, 0, 0.17, 0.122), (-0.035, -0.009, 0, 0.17, 0.13), (0.06, -0.015, 0, 0.152, 0.126), (0.2, -0.01, 0, 0.155, 0.131)], 2.4),
        tube("shirt", "chest-wall", LINEN, "shirt-torso", [(-0.008, -0.012, 0, 0.156, 0.132), (0.105, -0.009, 0, 0.163, 0.142), (0.21, 0.015, 0, 0.169, 0.116), (0.3, 0.01, 0, 0.057, 0.06)] if coarse else [(-0.008, -0.011, 0, 0.152, 0.126), (0.105, -0.009, 0, 0.163, 0.142), (0.175, 0.009, 0, 0.167, 0.129), (0.24, 0.018, 0, 0.17, 0.102), (0.276, 0.018, 0, 0.124, 0.077), (0.298, 0.01, 0, 0.06, 0.06)], 2.2),
        tube("head", "head", SKIN, "face", [(-0.182, -0.006, 0, 0.05, 0.05), (-0.124, -0.033, 0, 0.05, 0.074), (0.0, -0.024, 0, 0.074, 0.093), (0.074, -0.013, 0, 0.044, 0.052)] if coarse else [(-0.182, -0.006, 0, 0.05, 0.05), (-0.124, -0.033, 0, 0.05, 0.074), (-0.09, -0.043, 0, 0.06, 0.082), (-0.027, -0.031, 0, 0.071, 0.093), (0.02, -0.016, 0, 0.074, 0.091), (0.074, -0.013, 0, 0.044, 0.052)]),
        # the sun hat: brim disc, crown and flat top as one turned tube on the head
        tube("sunhat", "head", STRAW, "hat", [(-0.01, -0.016, 0, 0.19, 0.19), (0.009, -0.016, 0, 0.19, 0.19), (0.021, -0.016, 0, 0.093, 0.093), (0.093, -0.016, 0, 0.085, 0.085), (0.111, -0.016, 0, 0.047, 0.047)] if coarse else [(-0.008, -0.016, 0, 0.186, 0.186), (0.005, -0.016, 0, 0.19, 0.19), (0.02, -0.016, 0, 0.09, 0.09), (0.057, -0.016, 0, 0.093, 0.093), (0.095, -0.016, 0, 0.08, 0.08), (0.11, -0.016, 0, 0.045, 0.045)]),
    ]
    trowel = tube("trowel", "trowel", STEEL, "trowel", [(-0.055, 0, 0, 0.038, 0.038), (0.12, -0.02, 0, 0.04, 0.038), (0.2, -0.022, 0, 0.04, 0.036), (0.253, -0.017, 0, 0.012, 0.012)] if coarse else [(-0.057, 0, 0, 0.014, 0.014), (-0.033, 0, 0, 0.018, 0.017), (0.09, -0.008, 0, 0.016, 0.016), (0.12, -0.023, 0, 0.04, 0.016), (0.196, -0.024, 0, 0.038, 0.014), (0.253, -0.017, 0, 0.009, 0.009)])
    return side(1, coarse) + trunk + side(-1, coarse) + [trowel]


TRUG_X = 1.02  # the trug stands 1.02 m ahead of the pad origin
DISH = [(-0.176, 0.0), (0.176, 0.0), (0.19, 0.02), (0.249, 0.2), (0.247, 0.211), (-0.247, 0.211), (-0.249, 0.2), (-0.19, 0.02)]  # a bowl 0.21 m high, 0.35 m across the base and 0.5 m across the rim
WEEDS = [(-0.2, 0.2), (-0.1, 0.226), (0.1, 0.228), (0.2, 0.2)]  # the heap shows 0.02 m above the rim
DISH_500 = [(-0.176, 0.0), (0.176, 0.0), (0.248, 0.21), (0.1, 0.219), (-0.1, 0.219), (-0.248, 0.21)]
RING = [(0.248, 0.0), (0.229, 0.095), (0.175, 0.175), (0.095, 0.229), (0.0, 0.248), (-0.095, 0.229), (-0.175, 0.175), (-0.229, 0.095), (-0.248, 0.0), (-0.229, -0.095), (-0.175, -0.175), (-0.095, -0.229), (0.0, -0.248), (0.095, -0.229), (0.175, -0.175), (0.229, -0.095)]
HEAP = [(0.224, 0.0), (0.15, 0.15), (0.0, 0.215), (-0.16, 0.15), (-0.22, 0.0), (-0.14, -0.16), (0.0, -0.224), (0.16, -0.14)]


def props(coarse):
    """Pad and trug: fixed on the ground, drawn per view in metres from the pad origin."""
    pad = lambda i, pts, **kw: poly("pad", "pad", 0.55, "eva-foam", Z["pad"][i], pts, region="pad", **kw)
    trug = lambda i, pts: poly("trug", "trug", 0.72, "polyethylene", Z["trug"][i], pts, region="trug")
    dish = DISH_500 if coarse else DISH
    if coarse:  # 0.04 m is 0.04 mm at 1:1000: the pad is a stroke in the side views
        e = [pad(0, [(-0.535, 0.025), (0.175, 0.025)], filled=False, pen=0.1, closed=False), trug(0, dish)]
        f = [pad(1, [(-0.175, 0.025), (0.175, 0.025)], filled=False, pen=0.1, closed=False), trug(1, dish)]
    else:
        weeds = lambda i: poly("weeds", "trug", 0.42, "polyethylene", 0.55 if i == 0 else Z["weeds"][i], WEEDS, region="trug")
        e = [pad(0, [(-0.56, 0.0), (0.2, 0.0), (0.2, 0.04), (-0.56, 0.04)]), weeds(0), trug(0, dish)]
        f = [pad(1, [(-0.2, 0.0), (0.2, 0.0), (0.2, 0.04), (-0.2, 0.04)]), weeds(1), trug(1, dish)]
    p = [pad(2, [(-0.56, -0.2), (0.2, -0.2), (0.2, 0.2), (-0.56, 0.2)]), trug(2, [(TRUG_X + x, z) for x, z in RING])]
    if not coarse:
        p.append(poly("weeds", "trug", 0.42, "polyethylene", Z["weeds"][2], [(TRUG_X + x, z) for x, z in HEAP], region="trug"))
    return e, f, p


def realistic(scale):
    coarse = scale == 500
    e, f, p = props(coarse)
    tubes = figure(coarse)
    geometry = {"elevation": e + [t[0] for t in tubes], "front": f + [t[1] for t in tubes], "plan": p + [t[2] for t in tubes]}
    if coarse:
        decisions = {
            "silhouette": text("At 1:500 the gardener is 2 mm high and 3.7 mm long with pad and trug: a bowed trunk under a hat disc on folded legs, two arms reaching to the ground and the trowel, the pad as a line under the shins, the trug as a dish ahead.", "Bei 1:500 ist die Gärtnerin 2 mm hoch und mit Kissen und Korb 3,7 mm lang: ein gebeugter Rumpf unter einer Hutscheibe auf gefalteten Beinen, zwei zum Boden reichende Arme und die Schaufel, das Kissen als Linie unter den Schienbeinen, der Korb als Schale davor."),
            "retained": text("Retained: one tube per limb segment on its own bone, so every pose and clip still kneels, reaches and digs; the hat as the widest part of the head, the trowel, pad and trug.", "Beibehalten: ein Schlauch je Gliedmaßensegment auf seinem eigenen Knochen, sodass jede Pose und jeder Clip weiter kniet, greift und gräbt; der Hut als breitester Teil des Kopfs, Schaufel, Kissen und Korb."),
            "merged": text("Merged: clog and toe, sleeve and elbow, neck into head, brim and crown into one turned hat, trowel grip and blade, trug and its weeds; every tube has two to four stations.", "Zusammengefasst: Clog und Zehe, Ärmel und Ellbogen, Hals in den Kopf, Krempe und Hutkopf zu einem gedrehten Hut, Schaufelgriff und Blatt, Korb und Unkraut; jeder Schlauch hat zwei bis vier Stationen."),
            "omitted": text("Omitted: fingers and thumbs, hems, cuffs, hair, the trug handles, the weeds and every fold.", "Weggelassen: Finger und Daumen, Säume, Bündchen, Haare, die Korbgriffe, das Unkraut und jede Falte."),
            "thinElements": text("The 0.04 m pad is a 0.1 mm stroke in the side views (0.05 m). Gloves, trowel and the ends of the arm and shank tubes are fattened to 0.072 m across (0.07 mm at 1:1000 inside a 0.13 mm outline) so they print.", "Das 0,04 m dicke Kissen ist in den Seitenansichten ein Strich von 0,1 mm (0,05 m). Handschuhe, Schaufel und die Enden der Arm- und Unterschenkelschläuche sind auf 0,072 m verdickt (0,07 mm bei 1:1000 in einem Umriss von 0,13 mm), damit sie drucken."),
            "hatching": text("No hatching; 0.13 mm outline, 0.18 mm ground line.", "Keine Schraffur; Umriss 0,13 mm, Bodenlinie 0,18 mm."),
            "styles": text("Light line: outlines of the tubes. Dark solid: light shirt and hat over dark trousers and clogs.", "Helle Linie: Umrisse der Schläuche. Dunkel flächig: helles Hemd und Hut über dunkler Hose und Clogs."),
            "overlays": text("Every tube carries the region of its part: face, hat, shirt-torso, shirt-sleeves, forearms, gloves, trousers, clogs, trowel; pad and trug carry theirs.", "Jeder Schlauch trägt die Region seines Teils: face, hat, shirt-torso, shirt-sleeves, forearms, gloves, trousers, clogs, trowel; Kissen und Korb tragen ihre."),
        }
        return B.representation(500, (350, 1000), {"body": 0.13, "detail": None, "texture": None, "glazing": None, "ground": 0.18}, geometry, decisions)
    decisions = {
        "silhouette": text("At 1:200 the gardener is 5 mm high and 9 mm long with pad and trug: the bowed back, the hat with its brim, folded legs with clogs, both arms with bare forearms and gloves, the trowel with its blade, the pad and the trug dish with its heap of weeds.", "Bei 1:200 ist die Gärtnerin 5 mm hoch und mit Kissen und Korb 9 mm lang: der gebeugte Rücken, der Hut mit Krempe, gefaltete Beine mit Clogs, beide Arme mit bloßen Unterarmen und Handschuhen, die Schaufel mit Blatt, das Kissen und die Korbschale mit ihrem Unkrauthaufen."),
        "retained": text("Retained: one tube per limb segment on its own bone, so every pose and clip still kneels, reaches and digs; sleeve against bare elbow and forearm, the flat gloves, the brim, the trowel blade.", "Beibehalten: ein Schlauch je Gliedmaßensegment auf seinem eigenen Knochen, sodass jede Pose und jeder Clip weiter kniet, greift und gräbt; Ärmel gegen bloßen Ellbogen und Unterarm, die flachen Handschuhe, die Krempe, das Schaufelblatt."),
        "merged": text("Merged: clog and toe, glove and thumb, neck into head, brim and crown into one turned hat, trowel grip and blade; tubes have four to six stations.", "Zusammengefasst: Clog und Zehe, Handschuh und Daumen, Hals in den Kopf, Krempe und Hutkopf zu einem gedrehten Hut, Schaufelgriff und Blatt; die Schläuche haben vier bis sechs Stationen."),
        "omitted": text("Omitted: fingers, hems, cuffs, socks, hair, the trug handles, single weeds and every fold.", "Weggelassen: Finger, Säume, Bündchen, Socken, Haare, die Korbgriffe, einzelne Unkräuter und jede Falte."),
        "thinElements": text("The 0.04 m pad is 0.2 mm and stays a filled bar; the trowel grip (0.03 m, 0.15 mm) stays in true width inside the 0.18 mm outline.", "Das 0,04 m dicke Kissen misst 0,2 mm und bleibt ein gefüllter Balken; der Schaufelgriff (0,03 m, 0,15 mm) bleibt in wahrer Breite im Umriss von 0,18 mm."),
        "hatching": text("No hatching; 0.18 mm outline, 0.2 mm ground line.", "Keine Schraffur; Umriss 0,18 mm, Bodenlinie 0,2 mm."),
        "styles": text("Light line: outlines of the tubes. Dark solid: light shirt and hat over dark trousers and clogs, mid-grey gloves.", "Helle Linie: Umrisse der Schläuche. Dunkel flächig: helles Hemd und Hut über dunkler Hose und Clogs, mittelgraue Handschuhe."),
        "overlays": text("Every tube carries the region of its part: face, hat, shirt-torso, shirt-sleeves, forearms, gloves, trousers, clogs, trowel; pad, trug and weeds carry pad and trug.", "Jeder Schlauch trägt die Region seines Teils: face, hat, shirt-torso, shirt-sleeves, forearms, gloves, trousers, clogs, trowel; Kissen, Korb und Unkraut tragen pad und trug."),
    }
    return B.representation(200, (150, 350), {"body": 0.18, "detail": 0.1, "texture": None, "glazing": None, "ground": 0.2}, geometry, decisions)


def ground():
    dash = [(-0.62, 0.0), (0.3, 0.008), (1.3, 0.0), (1.24, -0.05), (0.3, -0.065), (-0.56, -0.05)]
    front = [(-0.3, 0.0), (0.0, 0.008), (0.32, 0.0), (0.28, -0.05), (0.0, -0.065), (-0.26, -0.05)]
    pool = [(-0.5, -0.26), (0.4, -0.36), (1.2, -0.32), (1.36, -0.1), (1.2, 0.12), (0.5, 0.0), (-0.2, -0.02)]
    return {"elevation": B.ground_wash("earth-shadow", "pad", B.wash_path(dash)), "front": B.ground_wash("earth-shadow", "pad", B.wash_path(front)), "plan": B.ground_wash("earth-shadow", "pad", B.wash_path(pool))}


STYLED = {
    200: {
        "goofy": dict(decisions=decide(("The pictogram gardener: a bobble head with a swollen nose and two eye dots under a lens of a hat, mittens, a spoon trowel, a pillow and a bowl with one flower.", "Die Piktogramm-Gärtnerin: ein Wackelkopf mit geschwollener Nase und zwei Augenpunkten unter einer Hutlinse, Fäustlinge, eine Löffelschaufel, ein Kissen und eine Schüssel mit einer Blume."), ("Hoses 1.2 times thicker than the limbs; nose, eyes, brim and trowel swollen so they stay visible at 5 mm.", "Schläuche 1,2-mal dicker als die Glieder; Nase, Augen, Krempe und Schaufel geschwollen, damit sie bei 5 mm sichtbar bleiben."), ("Every limb one hose, trunk two balls, each hand one palm.", "Jedes Glied ein Schlauch, der Rumpf zwei Kugeln, jede Hand eine Handfläche."), ("Thumbs, ribbon, mouth and the second flower.", "Daumen, Hutband, Mund und die zweite Blume."))),
        "aquarell": dict(ground=ground(), decisions=decide(("An ochre hat bows over a paper-white smock towards the earthen trug; green knees on a blue cushion.", "Ein ockerfarbener Hut neigt sich über einem papierweißen Kittel zum erdfarbenen Korb; grüne Knie auf einem blauen Kissen."), ("The pad reaches 0.56 m behind the origin and the trug spans half a metre; the earth shadow runs the whole 1.9 m.", "Das Kissen reicht 0,56 m hinter den Ursprung, der Korb misst einen halben Meter; der Erdschatten läuft über die ganzen 1,9 m."), ("One wash per limb; arm and mitt are one stroke, brim and crown two touches, one wet fold on the smock.", "Eine Lasur je Glied; Arm und Fäustling sind ein Strich, Krempe und Hutkopf zwei Tupfen, eine nasse Falte im Kittel."), ("Pencil, hatband, cuffs and the basket handle.", "Bleistift, Hutband, Bündchen und der Korbgriff."))),
        "manga": dict(decisions=decide(("The gardener in bold planes: white hat with black underside and band, a black eye band, white shirt with one 20 % plane, 50 % trousers, black gloves, clogs, trowel and pad, white trug with three black weed cones.", "Die Gärtnerin in kräftigen Flächen: weißer Hut mit schwarzer Unterseite und Band, ein schwarzes Augenband, weißes Hemd mit einer 20-%-Fläche, Hose in 50 %, schwarze Handschuhe, Clogs, Schaufel und Kissen, weißer Korb mit drei schwarzen Unkrautkegeln."), ("Measured stature, joints, hat, pad and trug; the eye band sits at 45 % of the face.", "Gemessene Statur, Gelenke, Hut, Kissen und Korb; das Augenband sitzt auf 45 % der Gesichtshöhe."), ("One boxy tube per part, one knot and two locks of hair, each hand one block.", "Ein kantiger Schlauch je Teil, ein Knoten und zwei Haarsträhnen, jede Hand ein Block."), ("Thumb, mouth, fringe, folds and six weed cusps.", "Daumen, Mund, Pony, Falten und sechs Unkrautzacken."))),
        "futuristic": dict(pen=0.09, decisions=decide(("Icon level: a kneeling field worker in a segmented suit under a broad sun shield with one cyan sensor, on a deck, with a tapered bin and a spade.", "Icon-Ebene: eine kniende Gartenkraft im Gliederanzug unter breitem Sonnenschild mit einem cyanfarbenen Sensor, auf einer Platte, mit konischem Korb und Spaten."), ("The deck spreads 0.76 m behind the knees; the shield is 0.4 m across; no plate under 0.1 m.", "Die Platte liegt 0,76 m hinter den Knien; der Schild misst 0,4 m; keine Platte unter 0,1 m."), ("One shell per body segment in three hull values; the sensor is the only light.", "Eine Schale je Körpersegment in drei Hüllentönen; der Sensor ist das einzige Licht."), ("Seams, chevron, knee plates, hologram shards and the companion.", "Nähte, Winkel, Knieplatten, Hologrammsplitter und der Begleiter."))),
        "retro": dict(pen=0.1, decisions=decide(("The seed-packet gardener: a cream shirt wedge and teal limbs under a mustard saucer hat, with a burnt-orange kneeler and a boat trug with its bail.", "Die Samentüten-Gärtnerin: ein cremefarbener Hemdkeil und petrolfarbene Glieder unter einem senffarbenen Untertassenhut, mit gebrannt-orangem Kniekissen und einem Bootskorb mit Bügel."), ("The hat overhangs the shoulders; kneeler 0.76 m, trug 0.5 m.", "Der Hut überragt die Schultern; Kniekissen 0,76 m, Korb 0,5 m."), ("Every part is one turned or lofted body; clogs have a tip, the trug one bail.", "Jedes Teil ist ein gedrehter oder geformter Körper; die Clogs haben eine Spitze, der Korb einen Bügel."), ("Hat band, mouth, weeds beyond one heap and all halftone.", "Hutband, Mund, Unkraut über einen Haufen hinaus und jeder Raster."))),
    },
    500: {
        "goofy": dict(pen=0.04, decisions=decide(("Confetti: a head under a yellow lens over a blue and a brown ball on fat hoses, a green pillow and a brown bowl with a green ball.", "Konfetti: ein Kopf unter gelber Linse über einer blauen und einer braunen Kugel auf dicken Schläuchen, ein grünes Kissen und eine braune Schüssel mit grüner Kugel."), ("Hoses fattened once more and the nose kept as the only face; the thin 0.04 mm pen keeps the colours open at 2 mm.", "Schläuche nochmals verdickt, die Nase bleibt als einziges Gesicht; der dünne Stift von 0,04 mm hält die Farben bei 2 mm offen."), ("Every limb one hose, each hand one palm, the weeds one ball.", "Jedes Glied ein Schlauch, jede Hand eine Handfläche, das Unkraut eine Kugel."), ("Eyes, trowel, stalk and flower.", "Augen, Schaufel, Stiel und Blume."))),
        "aquarell": dict(ground=ground(), decisions=decide(("A broad straw dab bows towards a low heap of weeds; the rest is three touches of smock, legs and cushion on an earth shadow.", "Ein breiter strohfarbener Tupfer neigt sich zu einem flachen Unkrauthaufen; der Rest sind drei Tupfen aus Kittel, Beinen und Kissen auf einem Erdschatten."), ("The pad reaches 0.56 m behind the origin and the trug spans half a metre; the shadow is 0.065 m thick so it stays visible.", "Das Kissen reicht 0,56 m hinter den Ursprung, der Korb misst einen halben Meter; der Schatten ist 0,065 m dick, damit er sichtbar bleibt."), ("One wash per limb segment, one for the face, one for the hat, a dash for the pad.", "Eine Lasur je Gliedsegment, eine für das Gesicht, eine für den Hut, ein Strich für das Kissen."), ("Crown, wet fold, elbows and everything pencilled.", "Hutkopf, nasse Falte, Ellbogen und alles Gezeichnete."))),
        "manga": dict(decisions=decide(("The sign: a white hat disc with a black band over a black hair cap, white shirt and arms, black trousers, gloves, clogs, trowel and pad, a white trug under a black weed heap.", "Das Zeichen: eine weiße Hutscheibe mit schwarzem Band über einer schwarzen Haarkappe, weißes Hemd und weiße Arme, schwarze Hose, Handschuhe, Clogs, Schaufel und Kissen, ein weißer Korb unter einem schwarzen Unkrauthaufen."), ("Only black and white: the screens of 1:200 are closed to black so nothing greys out at 2 mm.", "Nur Schwarz und Weiß: die Raster von 1:200 sind zu Schwarz geschlossen, damit bei 2 mm nichts vergraut."), ("One tube per part, one weed cone, the face a white wedge.", "Ein Schlauch je Teil, ein Unkrautkegel, das Gesicht ein weißer Keil."), ("Eye, nose, locks, shade planes and two weed cones.", "Auge, Nase, Strähnen, Schattenflächen und zwei Unkrautkegel."))),
        "futuristic": dict(pen=0.04, decisions=decide(("Glyph level: a kneeling worker of dark shells under a brim with one cyan visor, on a base, with a bin and a blade.", "Glyph-Ebene: eine kniende Arbeitskraft aus dunklen Schalen unter einer Krempe mit einem cyanfarbenen Visier, auf einer Basis, mit Korb und Blatt."), ("Two hull values only; every shell is at least 0.1 m across.", "Nur zwei Hüllentöne; jede Schale misst mindestens 0,1 m."), ("One shell per segment; belt, smock and collar make the trunk.", "Eine Schale je Segment; Gurt, Kittel und Kragen bilden den Rumpf."), ("Sprout, sensor, neck joint and the lifted hull value.", "Spross, Sensor, Halsgelenk und der aufgehellte Hüllenton."))),
        "retro": dict(pen=0.07, decisions=decide(("The seed-packet gardener as a stamp: cream wedge, teal limbs, mustard hat, burnt-orange kneeler and trug.", "Die Samentüten-Gärtnerin als Stempel: cremefarbener Keil, petrolfarbene Glieder, senffarbener Hut, gebrannt-oranges Kniekissen und Korb."), ("The hat overhangs the shoulders; the low trug balances the kneeling figure.", "Der Hut überragt die Schultern; der flache Korb hält der knienden Figur das Gleichgewicht."), ("Every part is one turned or lofted body of one flat ink.", "Jedes Teil ist ein gedrehter oder geformter Körper in einer flachen Farbe."), ("The trug bail, hat band, mouth and all halftone.", "Der Korbbügel, Hutband, Mund und jeder Raster."))),
    },
}

if __name__ == "__main__":
    reps = {200: realistic(200), 500: realistic(500)}
    if len(sys.argv) > 1 and sys.argv[1] == "suit":
        for k, rep in reps.items():
            B.suit(a, rep, k)
    else:
        B.run(a, reps, {k: {st: B.styled(a, st, k, valid=(150, 350) if k == 200 else (350, 1000), **kw) for st, kw in per.items()} for k, per in STYLED.items()}, sys.argv)
