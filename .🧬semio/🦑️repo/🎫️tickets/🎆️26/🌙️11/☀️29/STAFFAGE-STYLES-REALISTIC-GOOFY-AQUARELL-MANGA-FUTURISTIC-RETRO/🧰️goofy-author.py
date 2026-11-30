"""🤡 The drawing board of the goofy renditions: every shape below is placed by hand in rest-pose metres and written to `🗂️catalog/<category>/<slug>/🎭️styles/goofy/🔣️.json`.

Flat shapes are drawn in the world frame of the rest pose (elevation: ahead, up; front: left, up; plan: ahead, left) and the board converts elevation shapes into the frame of their bone with the rest frames of `🗑️generated/goofy/frames.json` (`repo ./🧰️goofy-rings.ts frames …`). Hoses and gloves are lofts in the frame of their bone, one definition for the three views.

Usage: python3 🧰️goofy-author.py [asset…]
"""
import json
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
CATALOG = os.path.normpath(os.path.join(HERE, "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog"))
FRAMES = json.load(open(os.path.join(HERE, "🗑️generated/goofy/frames.json"), encoding="utf8"))
TONE = {"cherry": 0.45, "sunflower": 0.85, "sky": 0.7, "grass": 0.6, "cream": 0.95, "ink": 0.1, "shade": 0.4}
LIMB = [0.5, 0.5, 0.5, 0.5]
VIEW = {"e": "elevation", "f": "front", "p": "plan"}


def n(x):
    return round(x + 0.0, 4)


def spline(points, closed, k):
    count = len(points)
    at = (lambda i: points[i % count]) if closed else (lambda i: points[min(max(i, 0), count - 1)])
    d = "M%s %s" % (n(points[0][0]), n(points[0][1]))
    for i in range(count if closed else count - 1):
        p0, p1, p2, p3 = at(i - 1), at(i), at(i + 1), at(i + 2)
        c1 = (p1[0] + (p2[0] - p0[0]) * k, p1[1] + (p2[1] - p0[1]) * k)
        c2 = (p2[0] - (p3[0] - p1[0]) * k, p2[1] - (p3[1] - p1[1]) * k)
        d += " C%s %s %s %s %s %s" % (n(c1[0]), n(c1[1]), n(c2[0]), n(c2[1]), n(p2[0]), n(p2[1]))
    return d + (" Z" if closed else "")


def tube(a0, a1, r, v=0.0, w=0.0, rw=None):
    rw = r if rw is None else rw
    return [{"at": [n(a), n(v), n(w)], "rx": n(r * s), "ry": n(rw * s), "rotation": LIMB} for a, s in ((a0 - 0.85 * r, 0.5), (a0 - 0.5 * r, 0.85), (a0, 1), (a1, 1), (a1 + 0.5 * r, 0.85), (a1 + 0.85 * r, 0.5))]


def sausage(p, q, r, w=0.0):
    length = math.hypot(q[0] - p[0], q[1] - p[1])
    d = ((q[0] - p[0]) / length, (q[1] - p[1]) / length)
    return [{"at": [n(p[0] + d[0] * t), n(p[1] + d[1] * t), n(w)], "rx": n(r * s), "ry": n(r * s)} for t, s in ((-0.85 * r, 0.5), (-0.5 * r, 0.85), (0, 1), (length, 1), (length + 0.5 * r, 0.85), (length + 0.85 * r, 0.5))]


def slant(a0, a1, r, w0, w1):
    return [{"at": [n(a), 0.0, n(w)], "rx": n(r * s), "ry": n(r * s), "rotation": LIMB} for a, w, s in ((a0 - 0.85 * r, w0, 0.5), (a0 - 0.5 * r, w0, 0.85), (a0, w0, 1), (a1, w1, 1), (a1 + 0.5 * r, w1, 0.85), (a1 + 0.85 * r, w1, 0.5))]


def bulb(rows, w=0.0):
    return [{"at": [n(a), n(v), n(w)], "rx": n(rv), "ry": n(rw), "rotation": LIMB} for a, v, rv, rw in rows]


def lumpy(cx, cy, rx, ry, bumps, phase, dent=0.1):
    return [(cx + rx * (1 - dent * (i % 2)) * math.cos(math.radians(phase + i * 180 / bumps)), cy + ry * (1 - dent * (i % 2)) * math.sin(math.radians(phase + i * 180 / bumps))) for i in range(2 * bumps)]


class Board:
    def __init__(self, asset):
        self.asset = asset
        self.bones = FRAMES[asset]["bones"]
        self.geometry = {"elevation": [], "front": [], "plan": []}
        self.lofts = {}
        self.pen = None

    def local(self, bone, p):
        a, b, c, d, e, f = self.bones[bone]["affine"]
        det = a * d - b * c
        x, y = p[0] - e, p[1] - f
        return ((d * x - c * y) / det, (a * y - b * x) / det)

    def turn(self, bone):
        a, b = self.bones[bone]["affine"][:2]
        return math.degrees(math.atan2(b, a))

    def place(self, view, bone, points):
        return [self.local(bone, p) for p in points] if view == "e" else points

    def add(self, view, shape, sw, role, filled):
        shapes = self.geometry[VIEW[view]]
        head = {"id": shape.pop("id"), "bone": shape.pop("bone"), "role": role, "z": len(shapes) + 1, "filled": filled, "tone": TONE[sw], "swatch": sw}
        shapes.append({**head, **({} if self.pen is None else {"penMm": self.pen}), **shape})

    def blob(self, view, id, bone, sw, points, k=1 / 6, role="body"):
        self.add(view, {"id": id, "bone": bone, "kind": "path", "d": spline(self.place(view, bone, points), True, k)}, sw, role, True)

    def ell(self, view, id, bone, sw, cx, cy, rx, ry, rot=0.0, role="body"):
        (x, y), = self.place(view, bone, [(cx, cy)])
        shape = {"id": id, "bone": bone, "kind": "ellipse", "cx": n(x), "cy": n(y), "rx": n(rx), "ry": n(ry)}
        angle = rot - (self.turn(bone) if view == "e" else 0)
        if abs(rx - ry) > 1e-9 and abs(angle) > 1e-9:
            shape["rotationDeg"] = n(angle)
        self.add(view, shape, sw, role, True)

    def cap(self, view, id, bone, sw, p, q, r0, r1=None, role="body"):
        (x0, y0), (x1, y1) = self.place(view, bone, [p, q])
        self.add(view, {"id": id, "bone": bone, "kind": "capsule", "x0": n(x0), "y0": n(y0), "x1": n(x1), "y1": n(y1), "r0": n(r0), "r1": n(r0 if r1 is None else r1)}, sw, role, True)

    def loft(self, id, bone, sw, sections):
        self.lofts[id] = (bone, sw, sections)

    def put(self, view, *ids):
        for id in ids:
            bone, sw, sections = self.lofts[id]
            self.add(view, {"id": id, "bone": bone, "kind": "loft", "sections": sections}, sw, "body", True)


def text(en, de):
    return {"en": en, "de": de}


def standing_adult():
    b = Board("standing-adult")
    for s, m in (("l", 1), ("r", -1)):
        b.loft("arm-" + s, "arm-" + s, "ink", slant(0, 0.3135, 0.028, 0, m * 0.036))
        b.loft("forearm-" + s, "forearm-" + s, "ink", slant(0, 0.247, 0.028, m * 0.036, m * 0.062))
        b.loft("thigh-" + s, "thigh-" + s, "ink", tube(0.02, 0.41325, 0.031))
        b.loft("shank-" + s, "shank-" + s, "ink", tube(0, 0.39, 0.031))
        b.loft("cuff-" + s, "hand-" + s, "cream", tube(-0.014, 0.01, 0.046, w=m * 0.062))
        b.loft("palm-" + s, "hand-" + s, "cream", bulb([(0.0, 0.0, 0.034, 0.03), (0.03, 0.0, 0.058, 0.048), (0.075, 0.0, 0.066, 0.054), (0.115, 0.0, 0.056, 0.046), (0.135, 0.0, 0.034, 0.03)], w=m * 0.062))
        b.loft("thumb-" + s, "hand-" + s, "cream", sausage((0.04, 0.05), (0.078, 0.108), 0.025, w=m * 0.062))
        for name, v in (("index", 0.046), ("middle", 0.0), ("little", -0.046)):
            b.loft(name + "-" + s, "hand-" + s, "cream", tube(0.115, 0.168, 0.026, v=v, w=m * 0.062))
    hand = lambda s: ["cuff-" + s, "index-" + s, "middle-" + s, "little-" + s, "thumb-" + s, "palm-" + s]
    shoe = [(-0.085, 0.045), (-0.065, 0.115), (0.0, 0.14), (0.09, 0.128), (0.19, 0.12), (0.25, 0.07), (0.238, 0.015), (0.15, 0.0), (0.05, 0.0), (-0.05, 0.005)]
    # elevation: seen from the right, the left limbs first; the near forearm and glove over the head, so an arm raised towards the viewer shows
    b.put("e", "arm-l", "forearm-l", *hand("l"), "thigh-l", "shank-l")
    b.blob("e", "shoe-l", "foot-l", "sunflower", shoe)
    b.put("e", "thigh-r", "shank-r")
    b.blob("e", "shoe-r", "foot-r", "sunflower", shoe)
    b.blob("e", "shorts", "pelvis", "cherry", [(-0.13, 0.92), (-0.11, 1.0), (0.0, 1.02), (0.11, 1.0), (0.135, 0.92), (0.15, 0.76), (0.115, 0.64), (0.0, 0.615), (-0.115, 0.64), (-0.15, 0.76)])
    b.blob("e", "jumper", "torso", "sky", [(-0.115, 1.3), (-0.05, 1.4), (0.05, 1.4), (0.115, 1.3), (0.142, 1.12), (0.115, 0.985), (0.0, 0.955), (-0.115, 0.985), (-0.142, 1.12)])
    b.put("e", "arm-r")
    b.blob("e", "head", "head", "cream", [(-0.02, 1.69), (0.1, 1.655), (0.17, 1.55), (0.185, 1.43), (0.15, 1.29), (0.045, 1.21), (-0.085, 1.212), (-0.185, 1.29), (-0.222, 1.43), (-0.2, 1.565), (-0.125, 1.655)])
    b.ell("e", "eye", "head", "ink", 0.116, 1.475, 0.02, 0.046)
    b.blob("e", "smile", "head", "ink", [(0.04, 1.342), (0.095, 1.32), (0.15, 1.34), (0.118, 1.29), (0.07, 1.296)])
    b.ell("e", "nose", "head", "cherry", 0.182, 1.4, 0.036, 0.035)
    b.blob("e", "cap", "head", "sunflower", [(-0.215, 1.575), (-0.165, 1.675), (-0.03, 1.72), (0.095, 1.69), (0.178, 1.595), (0.09, 1.585), (-0.03, 1.575), (-0.13, 1.57)])
    b.ell("e", "pompom", "head", "cherry", -0.035, 1.735, 0.034, 0.034)
    b.put("e", "forearm-r", *hand("r"))
    # front: seen from ahead, the legs behind the body, the upper arms behind the head
    front_shoe = lambda m: [(m * 0.012, 0.045), (m * 0.032, 0.115), (m * 0.09, 0.138), (m * 0.148, 0.115), (m * 0.172, 0.045), (m * 0.145, 0.0), (m * 0.04, 0.0)]
    b.put("f", "thigh-l", "shank-l", "thigh-r", "shank-r")
    b.blob("f", "shoe-l", "foot-l", "sunflower", front_shoe(1))
    b.blob("f", "shoe-r", "foot-r", "sunflower", front_shoe(-1))
    b.blob("f", "shorts", "pelvis", "cherry", [(-0.156, 0.92), (-0.118, 1.0), (0.0, 1.02), (0.118, 1.0), (0.156, 0.92), (0.176, 0.76), (0.142, 0.64), (0.0, 0.615), (-0.142, 0.64), (-0.176, 0.76)])
    b.blob("f", "jumper", "torso", "sky", [(-0.128, 1.3), (-0.065, 1.4), (0.065, 1.4), (0.128, 1.3), (0.168, 1.12), (0.136, 0.985), (0.0, 0.955), (-0.136, 0.985), (-0.168, 1.12)])
    b.ell("f", "button-top", "torso", "sunflower", 0.0, 1.14, 0.03, 0.03)
    b.ell("f", "button-low", "torso", "sunflower", 0.0, 1.04, 0.03, 0.03)
    b.put("f", "arm-l", "arm-r")
    b.blob("f", "head", "head", "cream", [(0.0, 1.69), (0.13, 1.66), (0.222, 1.56), (0.248, 1.43), (0.2, 1.285), (0.08, 1.21), (-0.08, 1.21), (-0.2, 1.285), (-0.248, 1.43), (-0.222, 1.56), (-0.13, 1.66)])
    b.ell("f", "eye-l", "head", "ink", 0.08, 1.475, 0.024, 0.048)
    b.ell("f", "eye-r", "head", "ink", -0.08, 1.475, 0.024, 0.048)
    b.blob("f", "smile", "head", "ink", [(-0.118, 1.352), (-0.06, 1.318), (0.0, 1.308), (0.06, 1.318), (0.118, 1.352), (0.072, 1.283), (0.0, 1.26), (-0.072, 1.283)])
    b.ell("f", "nose", "head", "cherry", 0.0, 1.395, 0.044, 0.038)
    b.blob("f", "cap", "head", "sunflower", [(-0.238, 1.575), (-0.19, 1.67), (-0.08, 1.716), (0.08, 1.716), (0.19, 1.67), (0.238, 1.575), (0.12, 1.592), (0.0, 1.598), (-0.12, 1.592)])
    b.ell("f", "pompom", "head", "cherry", 0.0, 1.735, 0.034, 0.034)
    b.put("f", "forearm-l", *hand("l"), "forearm-r", *hand("r"))
    # plan: seen from above, the head and its cap over everything
    plan_shoe = lambda m: [(-0.085, m * 0.09), (-0.045, m * 0.155), (0.1, m * 0.172), (0.22, m * 0.14), (0.25, m * 0.09), (0.22, m * 0.04), (0.1, m * 0.012), (-0.045, m * 0.025)]
    b.blob("p", "shoe-l", "foot-l", "sunflower", plan_shoe(1))
    b.blob("p", "shoe-r", "foot-r", "sunflower", plan_shoe(-1))
    b.put("p", "shank-l", "thigh-l", "shank-r", "thigh-r")
    b.ell("p", "shorts", "pelvis", "cherry", 0.0, 0.0, 0.15, 0.176)
    b.ell("p", "jumper", "torso", "sky", 0.0, 0.0, 0.142, 0.168)
    for s in ("l", "r"):
        b.put("p", "index-" + s, "middle-" + s, "little-" + s, "thumb-" + s, "palm-" + s, "cuff-" + s, "forearm-" + s, "arm-" + s)
    b.ell("p", "nose", "head", "cherry", 0.182, 0.0, 0.036, 0.042)
    b.ell("p", "head", "head", "cream", -0.018, 0.0, 0.204, 0.248)
    b.ell("p", "cap", "head", "sunflower", -0.03, 0.0, 0.16, 0.19)
    b.ell("p", "pompom", "head", "cherry", -0.035, 0.0, 0.034, 0.034)
    return b, "👤️humans", text(
        "Drawn by hand as a rubber-hose character on the adult's own rig: a cream bobble head one third of the height under a sunflower bobble cap, a sky-blue pear jumper, cherry shorts, ink hose limbs, cream three-finger mitten gloves and sunflower bump shoes. Hoses and gloves are lofts, so the three views agree in every pose.",
        "Von Hand als Gummischlauch-Figur auf dem Rig der Erwachsenen gezeichnet: ein cremefarbener Wackelkopf von einem Drittel der Höhe unter gelber Bommelmütze, ein himmelblauer Birnenpulli, kirschrote Shorts, Tuscheschlauch-Glieder, cremefarbene Dreifinger-Fäustlinge und gelbe Knubbelschuhe. Schläuche und Handschuhe sind Lofts, die drei Ansichten stimmen daher in jeder Pose überein."), {
        "essence": text("A cheerful bobble-headed person: the head is the figure, everything below it is a small pear on two hoses.", "Ein fröhlicher Mensch mit Wackelkopf: der Kopf ist die Figur, alles darunter ist eine kleine Birne auf zwei Schläuchen."),
        "proportions": text("Head 0.52 m of 1.72 m (about one third), 0.50 m wide and 0.42 m deep; the shoulders of the rig lie behind the cheeks, so the arms come out from under the head. Height, shoulder and hip pivots, hand and foot positions are those of the realistic adult.", "Kopf 0,52 m von 1,72 m (rund ein Drittel), 0,50 m breit und 0,42 m tief; die Schultern des Rigs liegen hinter den Wangen, die Arme kommen also unter dem Kopf hervor. Höhe, Schulter- und Hüftdrehpunkte, Hand- und Fußlage sind die der realistischen Erwachsenen."),
        "simplified": text("Arms and legs are uniform ink hoses without elbows or knees; the hand is a palm, a thumb and three finger bumps on the hand bone; the face is two pie eyes, a ball nose and one smile crescent; hoodie and trousers became a jumper blob and shorts.", "Arme und Beine sind gleichmäßige Tuscheschläuche ohne Ellbogen und Knie; die Hand ist Handfläche, Daumen und drei Fingerhöcker am Handknochen; das Gesicht sind zwei Pie-Augen, eine Kugelnase und eine Lächelsichel; Kapuzenpulli und Hose wurden zu Pulliklecks und Shorts."),
        "omitted": text("Neck, ears, hair, finger joints, hood, pocket, seams, cloth folds and every hatch.", "Hals, Ohren, Haare, Fingergelenke, Kapuze, Tasche, Nähte, Stofffalten und jede Schraffur.")}


def domestic_cat():
    b = Board("domestic-cat")
    b.pen = 0.12
    paw = lambda tip: bulb([(-0.026, 0.018, 0.014, 0.016), (-0.012, 0.022, 0.024, 0.026), (tip - 0.016, 0.022, 0.024, 0.027), (tip, 0.018, 0.014, 0.017)])
    for s in ("hf", "hn"):
        b.loft("thigh-" + s, "thigh-" + s, "ink", tube(0.02, 0.098, 0.015))
        b.loft("shank-" + s, "shank-" + s, "ink", tube(0, 0.104, 0.014))
        b.loft("metatarsus-" + s, "metatarsus-" + s, "ink", tube(0, 0.058, 0.014))
        b.loft("paw-" + s, "paw-" + s, "cream", paw(0.054))
    for s in ("ff", "fn"):
        b.loft("humerus-" + s, "humerus-" + s, "ink", tube(0.02, 0.09, 0.015))
        b.loft("forearm-" + s, "forearm-" + s, "ink", tube(0, 0.0841, 0.014))
        b.loft("metacarpus-" + s, "metacarpus-" + s, "ink", tube(0, 0.03, 0.014))
        b.loft("paw-" + s, "paw-" + s, "cream", paw(0.052))
    for i, length in ((1, 0.064), (2, 0.064), (3, 0.063), (4, 0.059)):
        b.loft("tail-%d" % i, "tail-%d" % i, "ink", tube(0, length, 0.015))
    b.loft("tail-tip", "tail-5", "sunflower", tube(0.004, 0.036, 0.026))
    b.loft("neck", "neck", "sunflower", tube(-0.03, 0.05, 0.045))
    hind = lambda s: ["thigh-" + s, "shank-" + s, "metatarsus-" + s, "paw-" + s]
    fore = lambda s: ["humerus-" + s, "forearm-" + s, "metacarpus-" + s, "paw-" + s]
    tail = ["tail-1", "tail-2", "tail-3", "tail-4", "tail-tip"]
    # elevation: seen from the right; every leg hangs out from under the bean
    b.put("e", *hind("hf"), *fore("ff"), *tail, *hind("hn"), *fore("fn"), "neck")
    b.blob("e", "body", "thorax-a", "sunflower", [(-0.052, 0.008), (-0.005, 0.058), (0.1, 0.078), (0.2, 0.07), (0.28, 0.04), (0.31, -0.012), (0.285, -0.062), (0.2, -0.086), (0.1, -0.078), (0.02, -0.076), (-0.042, -0.045)])
    b.blob("e", "ear-f", "ear-f", "sunflower", [(0.348, 0.085), (0.356, 0.135), (0.374, 0.168), (0.396, 0.14), (0.414, 0.095), (0.382, 0.075)])
    b.blob("e", "ear-n", "ear-n", "sunflower", [(0.318, 0.085), (0.326, 0.135), (0.344, 0.168), (0.366, 0.14), (0.384, 0.095), (0.352, 0.075)])
    b.blob("e", "head", "head", "sunflower", [(0.385, 0.122), (0.44, 0.104), (0.468, 0.05), (0.458, -0.012), (0.41, -0.05), (0.35, -0.046), (0.306, -0.005), (0.3, 0.05), (0.332, 0.104)])
    b.ell("e", "eye", "head", "ink", 0.426, 0.066, 0.01, 0.021)
    b.ell("e", "nose", "head", "cherry", 0.468, 0.02, 0.022, 0.02)
    # front: seen from ahead
    b.put("f", *tail, *hind("hf"), *hind("hn"), *fore("ff"), *fore("fn"), "neck")
    b.ell("f", "body", "thorax-a", "sunflower", 0.0, -0.005, 0.066, 0.08)
    b.blob("f", "ear-f", "ear-f", "sunflower", [(0.02, 0.09), (0.034, 0.14), (0.056, 0.168), (0.074, 0.135), (0.082, 0.085), (0.05, 0.072)])
    b.blob("f", "ear-n", "ear-n", "sunflower", [(-0.02, 0.09), (-0.034, 0.14), (-0.056, 0.168), (-0.074, 0.135), (-0.082, 0.085), (-0.05, 0.072)])
    b.blob("f", "head", "head", "sunflower", [(0.0, 0.122), (0.05, 0.108), (0.085, 0.05), (0.076, -0.012), (0.04, -0.05), (-0.04, -0.05), (-0.076, -0.012), (-0.085, 0.05), (-0.05, 0.108)])
    b.ell("f", "eye-f", "head", "ink", 0.036, 0.068, 0.01, 0.021)
    b.ell("f", "eye-n", "head", "ink", -0.036, 0.068, 0.01, 0.021)
    b.ell("f", "nose", "head", "cherry", 0.0, 0.016, 0.022, 0.019)
    # plan: seen from above
    b.put("p", *reversed(hind("hf")), *reversed(hind("hn")), *reversed(fore("ff")), *reversed(fore("fn")), *tail, "neck")
    b.blob("p", "body", "thorax-a", "sunflower", [(-0.052, 0.0), (-0.025, 0.052), (0.05, 0.066), (0.15, 0.058), (0.24, 0.066), (0.295, 0.044), (0.31, 0.0), (0.295, -0.044), (0.24, -0.066), (0.15, -0.058), (0.05, -0.066), (-0.025, -0.052)])
    b.ell("p", "nose", "head", "cherry", 0.468, 0.0, 0.022, 0.022)
    b.ell("p", "ear-f", "ear-f", "sunflower", 0.348, 0.062, 0.022, 0.024)
    b.ell("p", "ear-n", "ear-n", "sunflower", 0.348, -0.062, 0.022, 0.024)
    b.blob("p", "head", "head", "sunflower", [(0.3, 0.0), (0.325, 0.065), (0.385, 0.085), (0.44, 0.06), (0.468, 0.0), (0.44, -0.06), (0.385, -0.085), (0.325, -0.065)])
    return b, "🐕️animals", text(
        "Drawn by hand as a rubber-hose cat on the cat's own rig: a sunflower bean body and a big round head with two ear bumps, ink hose legs and tail, cream bump paws, one pie eye and a cherry nose. Legs, tail and neck are lofts on their bones, so walk, sit and stretch read in the three views.",
        "Von Hand als Gummischlauch-Katze auf dem Rig der Katze gezeichnet: ein sonnengelber Bohnenkörper und ein großer runder Kopf mit zwei Ohrhöckern, Tuscheschlauch-Beine und -Schwanz, cremefarbene Knubbelpfoten, ein Pie-Auge und eine kirschrote Nase. Beine, Schwanz und Hals sind Lofts an ihren Knochen, Gehen, Sitzen und Strecken stimmen daher in den drei Ansichten."), {
        "essence": text("A bean with a ball for a head on four hoses: a cat a child would draw with a fat marker.", "Eine Bohne mit einer Kugel als Kopf auf vier Schläuchen: eine Katze, wie ein Kind sie mit dickem Filzstift zeichnet."),
        "proportions": text("Head 0.15 m across on a 0.37 m body (well over one third), 0.156 m wide where the realistic head is 0.126 m; back height, paw positions, leg joints and tail length are those of the realistic cat.", "Kopf 0,15 m Durchmesser an 0,37 m Körper (deutlich über ein Drittel), 0,156 m breit statt 0,126 m; Rückenhöhe, Pfotenlage, Beingelenke und Schwanzlänge sind die der realistischen Katze."),
        "simplified": text("The spine is one bean on the middle thorax bone; legs are uniform hoses that hang out from under it, paws are single cream bumps, the tail is a hose with a yellow knob; the face is an eye dot and a nose ball.", "Die Wirbelsäule ist eine Bohne am mittleren Brustknochen; Beine sind gleichmäßige Schläuche, die darunter hervorhängen, Pfoten einzelne cremefarbene Höcker, der Schwanz ein Schlauch mit gelbem Knubbel; das Gesicht ist ein Augenpunkt und eine Nasenkugel."),
        "omitted": text("Jaw, muzzle, whiskers, toes, shoulder blades, hips, fur and every inner line.", "Kiefer, Schnauze, Schnurrhaare, Zehen, Schulterblätter, Hüften, Fell und jede Binnenlinie.")}


def apple_tree():
    b = Board("apple-tree")
    trunk = [(-0.66, 0.03), (-0.44, 0.34), (-0.36, 1.2), (-0.42, 2.6), (0.42, 2.6), (0.36, 1.2), (0.44, 0.34), (0.66, 0.03), (0.3, 0.0), (-0.3, 0.0)]
    # lobes of the crown as ellipsoids: bone, centre (ahead, up, left), radii (ahead, up, left)
    lobes = {
        "lobe-far": ("fol-core-low", (0.1, 3.35, 1.85), (1.3, 1.2, 1.2), 6, 10),
        "lobe-w2": ("fol-w2", (-1.35, 4.6, 1.23), (1.35, 1.2, 1.3), 7, 25),
        "lobe-e1": ("fol-e1", (2.0, 3.05, 0.33), (1.39, 1.15, 1.5), 7, 0),
        "lobe-core-low": ("fol-core-low", (0.0, 3.5, 0.0), (1.6, 1.3, 1.6), 8, 15),
        "lobe-core-up": ("fol-core-up", (0.0, 4.5, 0.0), (1.4, 1.1, 1.4), 7, 40),
        "lobe-top": ("fol-top", (-0.05, 5.25, 0.0), (1.3, 1.14, 1.3), 7, 90),
        "lobe-w1": ("fol-w1", (-2.05, 3.0, -0.33), (1.38, 1.15, 1.5), 7, 180),
        "lobe-e2": ("fol-e2", (1.3, 4.75, -1.14), (1.35, 1.2, 1.3), 6, 60),
        "lobe-near": ("fol-core-low", (-0.1, 3.2, -1.85), (1.25, 1.15, 1.2), 6, 270),
    }
    axes = {"e": (0, 1), "f": (2, 1), "p": (0, 2)}
    order = {
        "e": ["lobe-far", "lobe-w2", "lobe-e1", "lobe-core-low", "lobe-core-up", "lobe-top", "lobe-w1", "lobe-e2", "lobe-near"],
        "f": ["lobe-w1", "lobe-w2", "lobe-top", "lobe-core-low", "lobe-core-up", "lobe-near", "lobe-far", "lobe-e2", "lobe-e1"],
        "p": ["lobe-w1", "lobe-e1", "lobe-near", "lobe-far", "lobe-core-low", "lobe-core-up", "lobe-w2", "lobe-e2", "lobe-top"],
    }
    # apples sit on the lobes in space: lobe, offset from its centre in radii (ahead, up, left); a view shows the ones on its side that no later lobe covers
    apples = [
        ("lobe-w1", (-0.5, 0.2, -0.5)), ("lobe-w1", (0.2, -0.45, -0.6)), ("lobe-w1", (-0.6, 0.45, 0.25)), ("lobe-w1", (-0.2, 0.3, 0.7)),
        ("lobe-e1", (0.45, 0.3, -0.5)), ("lobe-e1", (0.2, -0.5, -0.6)), ("lobe-e1", (0.65, -0.35, 0.2)), ("lobe-e1", (0.4, 0.45, 0.5)), ("lobe-e1", (0.75, -0.05, -0.4)),
        ("lobe-near", (0.3, -0.35, -0.6)), ("lobe-near", (-0.3, 0.4, -0.6)), ("lobe-near", (0.6, 0.3, -0.35)),
        ("lobe-far", (0.55, -0.3, 0.35)), ("lobe-far", (0.5, 0.4, 0.45)), ("lobe-far", (-0.35, 0.5, 0.5)),
        ("lobe-e2", (0.0, 0.4, -0.6)), ("lobe-e2", (0.5, -0.25, -0.5)), ("lobe-e2", (0.55, 0.45, 0.2)),
        ("lobe-w2", (-0.3, 0.35, -0.6)), ("lobe-w2", (0.55, 0.2, 0.45)), ("lobe-w2", (-0.4, 0.6, 0.3)),
        ("lobe-top", (-0.3, 0.5, -0.5)), ("lobe-top", (0.55, 0.35, 0.3)), ("lobe-top", (0.1, 0.7, 0.1)),
    ]
    facing = {"e": (2, -1), "f": (0, 1), "p": (1, 1)}
    for view in ("e", "f", "p"):
        i, j = axes[view]
        if view == "p":
            b.ell("p", "trunk", "trunk", "shade", 0.0, 0.0, 0.4, 0.4)
        else:
            b.blob(view, "trunk", "trunk", "shade", trunk, k=0.12)
            b.ell(view, "knot", "trunk", "ink", 0.04, 1.1, 0.07, 0.12)
        for id in order[view]:
            bone, centre, radii, bumps, phase = lobes[id]
            b.blob(view, id, bone, "grass", lumpy(centre[i], centre[j], radii[i], radii[j], bumps, phase + 37 * "efp".index(view)), k=0.2)
        axis, sign = facing[view]
        for index, (lobe, towards) in enumerate(apples):
            bone, centre, radii, _, _ = lobes[lobe]
            offset = [0.97 * t / math.sqrt(sum(c * c for c in towards)) for t in towards]
            x, y = centre[i] + offset[i] * radii[i], centre[j] + offset[j] * radii[j]
            covered = any(((x - lobes[later][1][i]) / (lobes[later][2][i] + 0.2)) ** 2 + ((y - lobes[later][1][j]) / (lobes[later][2][j] + 0.2)) ** 2 < 1 for later in order[view][order[view].index(lobe) + 1:])
            if sign * offset[axis] > 0.15 and not covered:
                b.ell(view, "apple-%d" % (index + 1), bone, "cherry", x, y, 0.2, 0.2)
    return b, "🌳️vegetation", text(
        "Drawn by hand as a cartoon cloud tree on the apple tree's own rig: nine fat, lumpy grass-green lobes on the foliage bones, a cocoa trunk with a flared foot and a knot hole, and twenty-four oversized cherry apples that sit on the lobes in space, each view showing the ones on its side. Every lobe is one ellipsoid read in the three views, so widths, depths, heights and fruit agree.",
        "Von Hand als Cartoon-Wolkenbaum auf dem Rig des Apfelbaums gezeichnet: neun dicke, bucklige grasgrüne Ballen an den Laubknochen, ein kakaobrauner Stamm mit ausgestelltem Fuß und Astloch und vierundzwanzig übergroße kirschrote Äpfel, die räumlich auf den Ballen sitzen; jede Ansicht zeigt die auf ihrer Seite. Jeder Ballen ist ein Ellipsoid, das in den drei Ansichten gelesen wird, Breiten, Tiefen, Höhen und Früchte stimmen daher überein."), {
        "essence": text("A green cloud full of red dots on a fat stump: the tree of every picture book.", "Eine grüne Wolke voller roter Punkte auf einem dicken Stumpf: der Baum aus jedem Bilderbuch."),
        "proportions": text("The crown takes the full realistic envelope (6.8 m by 6.2 m, top at 6.4 m) and starts at 1.85 m; the trunk is 0.72 m thick instead of 0.3 m and the apples are 0.4 m across instead of 0.08 m.", "Die Krone füllt die ganze realistische Hülle (6,8 m mal 6,2 m, Spitze auf 6,4 m) und beginnt auf 1,85 m; der Stamm ist 0,72 m dick statt 0,3 m und die Äpfel messen 0,4 m statt 0,08 m."),
        "simplified": text("Scaffold branches, spurs and leaf masses became nine overlapping lobes bound to the seven foliage bones (two extra side lobes ride on the lower core bone); the root plate and the trunk are one blob.", "Leitäste, Fruchtspieße und Laubmassen wurden zu neun überlappenden Ballen an den sieben Laubknochen (zwei zusätzliche Seitenballen sitzen am unteren Kernknochen); Wurzelteller und Stamm sind ein Klecks."),
        "omitted": text("Branches inside the crown, single leaves, bark texture, shade hatching and the true number of fruit.", "Äste in der Krone, einzelne Blätter, Rindenstruktur, Schattenschraffur und die wahre Zahl der Früchte.")}


def cafe_chair():
    b = Board("cafe-chair")
    b.cap("e", "stretcher", "stretcher", "shade", (0.035, 0.16), (0.44, 0.16), 0.024)
    b.cap("e", "leg-rear", "leg-rear", "sunflower", (0.006, 0.028), (0.06, 0.44), 0.028, 0.04)
    b.cap("e", "leg-front", "leg-front", "sunflower", (0.45, 0.028), (0.433, 0.44), 0.028, 0.04)
    b.cap("e", "post", "back", "sunflower", (0.06, 0.46), (0.014, 0.8), 0.034, 0.028)
    b.blob("e", "cushion", "seat", "cherry", [(0.018, 0.47), (0.05, 0.525), (0.25, 0.54), (0.45, 0.525), (0.485, 0.47), (0.45, 0.425), (0.25, 0.412), (0.05, 0.425)])
    b.cap("e", "pad", "back", "cherry", (0.036, 0.6), (0.002, 0.848), 0.036)
    for m, s in ((1, "l"), (-1, "r")):
        b.cap("f", "leg-rear-" + s, "leg-rear", "sunflower", (m * 0.16, 0.028), (m * 0.172, 0.44), 0.028, 0.04)
        b.cap("f", "post-" + s, "back", "sunflower", (m * 0.172, 0.46), (m * 0.16, 0.74), 0.034, 0.028)
    b.ell("f", "pad", "back", "cherry", 0.0, 0.722, 0.212, 0.162)
    b.ell("f", "tuft", "back", "sunflower", 0.0, 0.722, 0.034, 0.034)
    for m, s in ((1, "l"), (-1, "r")):
        b.cap("f", "leg-front-" + s, "leg-front", "sunflower", (m * 0.168, 0.028), (m * 0.178, 0.44), 0.028, 0.04)
    b.cap("f", "cushion", "seat", "cherry", (-0.166, 0.476), (0.166, 0.476), 0.056)
    b.cap("p", "pad", "back", "cherry", (0.017, -0.176), (0.017, 0.176), 0.036)
    b.blob("p", "cushion", "seat", "cherry", [(0.018, 0.0), (0.035, 0.165), (0.1, 0.215), (0.25, 0.2225), (0.42, 0.212), (0.476, 0.15), (0.486, 0.0), (0.476, -0.15), (0.42, -0.212), (0.25, -0.2225), (0.1, -0.215), (0.035, -0.165)])
    b.ell("p", "tuft", "seat", "sunflower", 0.262, 0.0, 0.036, 0.036)
    return b, "🛋️furniture", text(
        "Drawn by hand as a cartoon chair on the café chair's own bones: four sunflower sausage legs that swell towards the seat, a fat cherry pillow for a seat and a cherry balloon for a back with a yellow tuft button.",
        "Von Hand als Cartoon-Stuhl auf den Knochen des Caféstuhls gezeichnet: vier sonnengelbe Wurstbeine, die zum Sitz hin anschwellen, ein dickes kirschrotes Kissen als Sitz und ein kirschroter Ballon als Lehne mit gelbem Polsterknopf."), {
        "essence": text("A pillow on four sausages with a balloon to lean on.", "Ein Kissen auf vier Würsten mit einem Ballon zum Anlehnen."),
        "proportions": text("Seat height 0.47 m, depth 0.47 m, width 0.445 m and overall height 0.88 m are the realistic ones; the cushion is 0.11 m thick and the legs 0.06 to 0.08 m instead of 0.03 m.", "Sitzhöhe 0,47 m, Tiefe 0,47 m, Breite 0,445 m und Gesamthöhe 0,88 m sind die realistischen; das Kissen ist 0,11 m dick und die Beine 0,06 bis 0,08 m statt 0,03 m."),
        "simplified": text("The bentwood frame became four tapered capsules and two back posts, the slatted back one oval pad, the two side stretchers one cocoa bar.", "Das Bugholzgestell wurde zu vier konischen Kapseln und zwei Lehnenpfosten, die Sprossenlehne zu einem ovalen Polster, die beiden Seitenstege zu einem kakaobraunen Stab."),
        "omitted": text("Seat frame, back slats, glides, joints and the wood grain.", "Sitzrahmen, Lehnensprossen, Gleiter, Verbindungen und die Holzmaserung.")}


def city_car():
    b = Board("city-car")
    # elevation: seen from the right, the nose on the right
    b.blob("e", "body", "chassis", "cherry", [(1.93, 0.55), (1.9, 0.76), (1.6, 0.9), (1.05, 0.97), (0.74, 1.2), (0.36, 1.43), (-0.2, 1.5), (-0.9, 1.48), (-1.32, 1.4), (-1.56, 1.26), (-1.8, 0.98), (-1.94, 0.66), (-1.88, 0.34), (-1.2, 0.24), (0.0, 0.22), (1.2, 0.24), (1.82, 0.32)])
    b.blob("e", "window-front", "chassis", "sky", [(0.72, 1.06), (0.52, 1.24), (0.24, 1.38), (-0.06, 1.4), (-0.16, 1.24), (-0.12, 1.05), (0.3, 1.0)], role="glazing")
    b.blob("e", "window-rear", "chassis", "sky", [(-0.38, 1.05), (-0.4, 1.26), (-0.52, 1.39), (-0.92, 1.365), (-1.28, 1.22), (-1.4, 1.06), (-0.9, 1.0)], role="glazing")
    b.cap("e", "handle", "chassis", "cream", (-0.12, 0.86), (0.06, 0.86), 0.035)
    b.blob("e", "bonnet", "bonnet", "cherry", [(0.96, 0.99), (1.4, 0.955), (1.8, 0.87), (1.88, 0.78), (1.42, 0.83), (1.0, 0.88)])
    b.ell("e", "hatch-hinge", "chassis", "cherry", -1.47, 1.37, 0.1, 0.09)
    b.blob("e", "hatch", "hatch", "cherry", [(-1.5, 1.42), (-1.72, 1.13), (-1.9, 0.86), (-1.8, 0.78), (-1.6, 1.02), (-1.38, 1.33)])
    b.ell("e", "headlight", "chassis", "sunflower", 1.8, 0.64, 0.1, 0.13, rot=-12)
    b.ell("e", "taillight", "chassis", "sunflower", -1.88, 0.66, 0.05, 0.1)
    b.cap("e", "bumper-front", "chassis", "cream", (1.5, 0.37), (1.87, 0.4), 0.09)
    b.cap("e", "bumper-rear", "chassis", "cream", (-1.87, 0.4), (-1.56, 0.37), 0.09)
    for s, x in (("f", 1.15), ("r", -1.3)):
        b.ell("e", "tyre-" + s, "axle-" + s, "ink", x, 0.31, 0.39, 0.31)
        b.ell("e", "hub-" + s, "wheel-" + s, "sunflower", x, 0.3, 0.17, 0.17)
        for i, a in enumerate((90, 210, 330)):
            b.ell("e", "nut-%s-%d" % (s, i + 1), "wheel-" + s, "ink", x + 0.085 * math.cos(math.radians(a)), 0.3 + 0.085 * math.sin(math.radians(a)), 0.028, 0.028)
    # front: seen from ahead, the car looks at you
    for s in ("r", "f"):
        for m, t in ((1, "l"), (-1, "r")):
            b.cap("f", "tyre-%s-%s" % (s, t), "axle-" + s, "ink", (m * 0.84, 0.13), (m * 0.84, 0.42), 0.13)
    b.blob("f", "body", "chassis", "cherry", [(0.92, 0.6), (0.9, 0.88), (0.74, 1.04), (0.63, 1.38), (0.3, 1.5), (-0.3, 1.5), (-0.63, 1.38), (-0.74, 1.04), (-0.9, 0.88), (-0.92, 0.6), (-0.8, 0.28), (0.0, 0.22), (0.8, 0.28)])
    for m, t in ((1, "l"), (-1, "r")):
        b.ell("f", "mirror-" + t, "chassis", "cherry", m * 0.86, 1.06, 0.09, 0.07)
    b.blob("f", "windscreen", "chassis", "sky", [(0.58, 1.08), (0.5, 1.36), (0.0, 1.42), (-0.5, 1.36), (-0.58, 1.08), (0.0, 1.04)], role="glazing")
    b.blob("f", "bonnet", "bonnet", "cherry", [(0.72, 0.97), (0.0, 1.01), (-0.72, 0.97), (-0.78, 0.84), (0.0, 0.8), (0.78, 0.84)])
    for m, t in ((1, "l"), (-1, "r")):
        b.ell("f", "headlight-" + t, "chassis", "sunflower", m * 0.58, 0.66, 0.16, 0.16)
        b.ell("f", "pupil-" + t, "chassis", "ink", m * 0.55, 0.64, 0.035, 0.06)
    b.blob("f", "grin", "chassis", "ink", [(-0.3, 0.6), (-0.15, 0.558), (0.0, 0.548), (0.15, 0.558), (0.3, 0.6), (0.17, 0.5), (0.0, 0.475), (-0.17, 0.5)])
    b.cap("f", "bumper-front", "chassis", "cream", (-0.76, 0.37), (0.76, 0.37), 0.09)
    # plan: seen from above, the nose on the right
    for s, x in (("f", 1.15), ("r", -1.3)):
        for m, t in ((1, "l"), (-1, "r")):
            b.cap("p", "tyre-%s-%s" % (s, t), "axle-" + s, "ink", (x - 0.26, m * 0.84), (x + 0.26, m * 0.84), 0.13)
    b.blob("p", "body", "chassis", "cherry", [(1.95, 0.0), (1.86, 0.6), (1.4, 0.9), (0.0, 0.93), (-1.4, 0.9), (-1.88, 0.6), (-1.95, 0.0), (-1.88, -0.6), (-1.4, -0.9), (0.0, -0.93), (1.4, -0.9), (1.86, -0.6)])
    for m, t in ((1, "l"), (-1, "r")):
        b.ell("p", "mirror-" + t, "chassis", "cherry", 0.62, m * 0.87, 0.09, 0.08)
        b.ell("p", "headlight-" + t, "chassis", "sunflower", 1.8, m * 0.58, 0.1, 0.16)
    b.blob("p", "glass", "chassis", "sky", [(0.74, 0.0), (0.6, 0.56), (0.0, 0.7), (-1.0, 0.68), (-1.4, 0.45), (-1.47, 0.0), (-1.4, -0.45), (-1.0, -0.68), (0.0, -0.7), (0.6, -0.56)], k=0.2, role="glazing")
    b.blob("p", "roof", "chassis", "cherry", [(0.18, 0.0), (0.08, 0.5), (-0.4, 0.58), (-0.95, 0.52), (-1.05, 0.0), (-0.95, -0.52), (-0.4, -0.58), (0.08, -0.5)], k=0.2)
    b.blob("p", "bonnet", "bonnet", "cherry", [(0.96, 0.0), (1.0, 0.6), (1.5, 0.7), (1.8, 0.4), (1.86, 0.0), (1.8, -0.4), (1.5, -0.7), (1.0, -0.6)])
    b.ell("p", "hatch-hinge", "chassis", "cherry", -1.47, 0.0, 0.1, 0.16)
    b.blob("p", "hatch", "hatch", "cherry", [(-1.5, 0.0), (-1.52, 0.5), (-1.78, 0.5), (-1.87, 0.0), (-1.78, -0.5), (-1.52, -0.5)])
    return b, "🚜️vehicles", text(
        "Drawn by hand as a jelly-bean car on the city car's own bones: one cherry bean with a bubble cabin, sky-blue bubble windows, fat squashed ink tyres with sunflower hubcaps whose three nuts turn with the wheel bones, cream sausage bumpers, and headlights that look at you above a grin. Bonnet and hatch are lids on their own bones and open.",
        "Von Hand als Geleebohnen-Auto auf den Knochen des Stadtautos gezeichnet: eine kirschrote Bohne mit Blasenkabine, himmelblaue Blasenfenster, dicke gequetschte Tuschereifen mit sonnengelben Radkappen, deren drei Muttern sich mit den Radknochen drehen, cremefarbene Wurststoßstangen und Scheinwerfer, die einen über einem Grinsen ansehen. Motorhaube und Heckklappe sind Deckel an ihren eigenen Knochen und öffnen sich."), {
        "essence": text("A red jelly bean on four black doughnuts that grins at you.", "Eine rote Geleebohne auf vier schwarzen Krapfen, die einen angrinst."),
        "proportions": text("Length 3.85 m, width 1.84 m (1.9 m with the mirrors) and height 1.5 m are the realistic ones, wheelbase and hinges those of the rig; the tyres are 0.78 m wide ovals instead of 0.6 m circles and the cabin is a dome.", "Länge 3,85 m, Breite 1,84 m (1,9 m mit Spiegeln) und Höhe 1,5 m sind die realistischen, Radstand und Scharniere die des Rigs; die Reifen sind 0,78 m breite Ovale statt 0,6-m-Kreise und die Kabine ist eine Kuppel."),
        "simplified": text("Body panels, pillars and wheel arches became one blob; the side glazing is two bubbles, the front is two eyes, a grin and a bumper; the door is only its handle.", "Karosseriebleche, Säulen und Radhäuser wurden ein Klecks; die Seitenverglasung sind zwei Blasen, die Front zwei Augen, ein Grinsen und eine Stoßstange; die Tür ist nur ihr Griff."),
        "omitted": text("Door seams, wipers, number plate, grille, spokes, tread, exhaust and the glass sheen hatch.", "Türfugen, Wischer, Kennzeichen, Kühlergrill, Speichen, Profil, Auspuff und die Glasglanz-Schraffur.")}


def street_lamp():
    b = Board("street-lamp")
    base = [(-0.243, 0.03), (-0.232, 0.2), (-0.165, 0.4), (0.0, 0.5), (0.165, 0.4), (0.232, 0.2), (0.243, 0.03), (0.12, 0.0), (-0.12, 0.0)]
    bell = lambda x: [(x, 5.93), (x + 0.13, 5.9), (x + 0.21, 5.76), (x + 0.28, 5.56), (x + 0.275, 5.44), (x, 5.4), (x - 0.275, 5.44), (x - 0.28, 5.56), (x - 0.21, 5.76), (x - 0.13, 5.9)]
    for view in ("e", "f"):
        b.cap(view, "pole", "pole", "sky", (0.0, 0.45), (0.0, 5.3), 0.13, 0.08)
        b.blob(view, "base", "foundation", "cherry", base, k=0.14)
        b.cap(view, "collar", "pole", "sunflower", (-0.11, 0.64), (0.11, 0.64), 0.06)
    b.ell("e", "bulb", "head", "sunflower", 0.9, 5.36, 0.19, 0.17)
    b.blob("e", "bell", "head", "cherry", bell(0.9))
    b.blob("e", "neck", "arm", "sky", [(-0.078, 5.2), (-0.078, 5.55), (0.03, 5.85), (0.34, 5.985), (0.7, 5.99), (0.93, 5.985), (0.97, 5.915), (0.93, 5.845), (0.7, 5.84), (0.37, 5.84), (0.16, 5.77), (0.078, 5.52), (0.078, 5.2)], k=0.14)
    b.cap("f", "neck", "arm", "sky", (0.0, 5.2), (0.0, 5.915), 0.078)
    b.ell("f", "bulb", "head", "sunflower", 0.0, 5.36, 0.19, 0.17)
    b.blob("f", "bell", "head", "cherry", bell(0.0))
    b.ell("p", "base", "foundation", "cherry", 0.0, 0.0, 0.245, 0.245)
    b.ell("p", "pole", "pole", "sky", 0.0, 0.0, 0.13, 0.13)
    b.ell("p", "bell", "head", "cherry", 0.9, 0.0, 0.3, 0.3)
    b.cap("p", "neck", "arm", "sky", (0.0, 0.0), (0.9, 0.0), 0.078)
    return b, "🪑️objects", text(
        "Drawn by hand as a cartoon gooseneck lamp on the street lamp's own bones: a cherry gumdrop foot, a fat sky-blue pole that tapers upwards and bends over like a hose, a cherry bell and a sunflower bulb that hangs out of it.",
        "Von Hand als Cartoon-Schwanenhalslampe auf den Knochen der Straßenleuchte gezeichnet: ein kirschroter Gummibonbon-Fuß, ein dicker himmelblauer Mast, der sich nach oben verjüngt und wie ein Schlauch umbiegt, eine kirschrote Glocke und eine sonnengelbe Birne, die daraus hervorhängt."), {
        "essence": text("A drinking straw with a bell on its end and a glowing ball in the bell.", "Ein Trinkhalm mit einer Glocke am Ende und einer leuchtenden Kugel in der Glocke."),
        "proportions": text("Height 6 m, outreach 1.225 m and the 0.5 m foot are the realistic ones; the pole is 0.26 m thick at the foot and 0.16 m at the top instead of 0.17 to 0.08 m, the head is a 0.6 m bell with a 0.38 m bulb instead of a flat 0.5 m luminaire.", "Höhe 6 m, Ausladung 1,225 m und der 0,5-m-Fuß sind die realistischen; der Mast ist am Fuß 0,26 m und oben 0,16 m dick statt 0,17 bis 0,08 m, der Kopf ist eine 0,6-m-Glocke mit 0,38-m-Birne statt einer flachen 0,5-m-Leuchte."),
        "simplified": text("Plinth, base plate and shroud became one gumdrop; arm and strut became the bend of the pole; the luminaire is a bell and a ball.", "Sockel, Fußplatte und Manschette wurden ein Gummibonbon; Ausleger und Strebe wurden die Biegung des Mastes; die Leuchte ist eine Glocke und eine Kugel."),
        "omitted": text("Anchor bolts, door, clamp, cooling fins, the glass cover and the concrete stipple.", "Ankerbolzen, Masttür, Klemme, Kühlrippen, die Glasabdeckung und die Betonpunktierung.")}


ASSETS = {"standing-adult": standing_adult, "domestic-cat": domestic_cat, "apple-tree": apple_tree, "cafe-chair": cafe_chair, "city-car": city_car, "street-lamp": street_lamp}


def write(board, category, notes, decisions):
    lines = ["{", '  "$schema": "../../../../../🧬️schema/🎭️style/🔣️.json",', '  "version": "semio.staffage-style/v1",', '  "rendition": {', '    "asset": %s,' % json.dumps(board.asset), '    "style": "goofy",',
             '    "provenance": {"author": "Semio staffage content (goofy)", "method": "handcrafted", "created": "2026-11-29", "notes": %s},' % json.dumps(notes, ensure_ascii=False),
             '    "representations": {', '      "50": {', '        "status": "authored",', '        "denominator": 50,', '        "validRange": {"minDenominator": 20, "maxDenominator": 75},', '        "geometry": {']
    views = list(board.geometry.items())
    for v, (view, shapes) in enumerate(views):
        lines.append('          "%s": [' % view)
        lines += ["            %s%s" % (json.dumps(shape, ensure_ascii=False), "," if i < len(shapes) - 1 else "") for i, shape in enumerate(shapes)]
        lines.append("          ]" + ("," if v < len(views) - 1 else ""))
    lines += ["        },", '        "decisions": {']
    keys = list(decisions.items())
    lines += ['          "%s": %s%s' % (key, json.dumps(value, ensure_ascii=False), "," if i < len(keys) - 1 else "") for i, (key, value) in enumerate(keys)]
    lines += ["        }", "      }", "    }", "  }", "}", ""]
    folder = os.path.join(CATALOG, category, board.asset, "🎭️styles", "goofy")
    os.makedirs(folder, exist_ok=True)
    path = os.path.join(folder, "🔣️.json")
    document = "\n".join(lines)
    mark = ',\n    "volumes": {'
    if os.path.exists(path):
        with open(path, encoding="utf8") as file:
            previous = file.read()
        if mark in previous:
            document = document[:document.rindex("\n  }\n}\n")] + previous[previous.index(mark):]
    with open(path, "w", encoding="utf8") as file:
        file.write(document)
    print(board.asset, {view: len(shapes) for view, shapes in board.geometry.items()})


for name in sys.argv[1:] or ASSETS:
    write(*ASSETS[name]())
