"""🎈 The modelling bench of the goofy 3D bodies: every solid below is placed by hand in rest-pose metres (ahead, up, left) or directly in the frame of its bone and written to `rendition.volumes["50"]` of `🗂️catalog/<category>/<slug>/🎭️styles/goofy/🔣️.json`.

The bench only carries a hand-placed solid into the rest frame of its bone (frames of `🗑️generated/goofy/frames.json`, `🧰️goofy-rings.ts frames …`); it derives nothing from the 2D shapes or from the realistic solids.

Usage: python3 🧰️goofy-volumes-author.py [asset…]
"""
import json
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
CATALOG = os.path.normpath(os.path.join(HERE, "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog"))
FRAMES = json.load(open(os.path.join(HERE, "🗑️generated/goofy/frames.json"), encoding="utf8"))
TONE = {"cherry": 0.45, "sunflower": 0.85, "sky": 0.7, "grass": 0.6, "cream": 0.95, "ink": 0.1, "shade": 0.4}
X, Y, Z = (1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0)


def n(x, digits=4):
    return round(x + 0.0, digits)


def dot(a, b):
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def cross(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def unit(v):
    length = math.sqrt(dot(v, v))
    return (v[0] / length, v[1] / length, v[2] / length)


def turned(v, axis, deg):
    c, s = math.cos(math.radians(deg)), math.sin(math.radians(deg))
    k = cross(axis, v)
    d = dot(axis, v) * (1 - c)
    return tuple(v[i] * c + k[i] * s + axis[i] * d for i in range(3))


def quaternion(columns):
    (a, d, g), (b, e, h), (c, f, i) = columns
    t = a + e + i
    if t > 0:
        s = math.sqrt(t + 1) * 2
        q = ((f - h) / s, (g - c) / s, (b - d) / s, s / 4)
    elif a > e and a > i:
        s = math.sqrt(1 + a - e - i) * 2
        q = (s / 4, (b + d) / s, (g + c) / s, (f - h) / s)
    elif e > i:
        s = math.sqrt(1 + e - a - i) * 2
        q = ((b + d) / s, s / 4, (f + h) / s, (g - c) / s)
    else:
        s = math.sqrt(1 + i - a - e) * 2
        q = ((g + c) / s, (f + h) / s, s / 4, (b - d) / s)
    length = math.sqrt(sum(x * x for x in q))
    return [n(q[0] / length, 6), n(q[1] / length, 6), n(q[2] / length, 6), n(-q[3] / length, 6)]


class Bench:
    def __init__(self, asset):
        self.asset = asset
        self.bones = FRAMES[asset]["bones"]
        self.solids = []

    def frame(self, bone):
        b = self.bones[bone]
        vec = lambda v: (v["x"], v["y"], v["z"]) if isinstance(v, dict) else tuple(v)
        return vec(b["o"]), vec(b["u"]), vec(b["v"]), vec(b["w"])

    def point(self, bone, p):
        o, u, v, w = self.frame(bone)
        d = (p[0] - o[0], p[1] - o[1], p[2] - o[2])
        return [n(dot(d, u)), n(dot(d, v)), n(dot(d, w))]

    def direction(self, bone, d):
        _, u, v, w = self.frame(bone)
        return (dot(d, u), dot(d, v), dot(d, w))

    def rotation(self, bone, xs, ys):
        return quaternion([self.direction(bone, a) for a in (xs, ys, cross(xs, ys))])

    def add(self, id, kind, bone, sw, mat, role, fields):
        self.solids.append({"id": id, "kind": kind, "bone": bone, "material": mat, "role": role, "tone": TONE[sw], "swatch": sw, **fields})

    def ball(self, id, bone, sw, mat, c, r, role="body", turn=None, axes=None, repeat=None, weights=None):
        """An ellipsoid with its radii along ahead, up, left, optionally turned about a world axis or laid along two own axes in space (the third radius along their cross product)."""
        xs, ys = X, Y
        if turn is not None:
            xs, ys = turned(X, *turn), turned(Y, *turn)
        if axes is not None:
            xs = unit(axes[0])
            ys = unit(tuple(axes[1][i] - dot(axes[1], xs) * xs[i] for i in range(3)))
        q = self.rotation(bone, xs, ys)
        transform = {"translation": self.point(bone, c)}
        if abs(q[3]) < 0.999999:
            transform["rotation"] = q
        self.add(id, "ellipsoid", bone, sw, mat, role, {"radii": [n(x) for x in r], "transform": transform, **({"repeat": repeat} if repeat else {}), **({"weights": weights} if weights else {})})

    def own_ball(self, id, bone, sw, mat, t, r, role="body", repeat=None):
        """An ellipsoid in the frame of its bone."""
        self.add(id, "ellipsoid", bone, sw, mat, role, {"radii": r, "transform": {"translation": t}, **({"repeat": repeat} if repeat else {})})

    def hose(self, id, bone, sw, mat, p, q, r0, r1=None, role="body"):
        """A capsule between two points in space."""
        self.add(id, "capsule", bone, sw, mat, role, {"p0": self.point(bone, p), "p1": self.point(bone, q), "r0": r0, "r1": r0 if r1 is None else r1})

    def own_hose(self, id, bone, sw, mat, p0, p1, r0, r1=None, role="body"):
        """A capsule in the frame of its bone."""
        self.add(id, "capsule", bone, sw, mat, role, {"p0": p0, "p1": p1, "r0": r0, "r1": r0 if r1 is None else r1})

    def stack(self, id, bone, sw, mat, along, rows, exponent=2, cz=0.0, role="body", weights=None):
        """A loft of flat sections: along "y" the rows are (up, centre ahead, radius ahead, radius left), along "x" (ahead, centre up, radius up, radius left)."""
        xs, ys = (X, Z) if along == "y" else (Y, Z)
        q = self.rotation(bone, xs, ys)
        sections = []
        for a, c, r1, r2 in rows:
            p = (c, a, cz) if along == "y" else (a, c, cz)
            sections.append({"at": self.point(bone, p), "rx": r1, "ry": r2, **({"exponent": exponent} if exponent != 2 else {}), "rotation": q})
        self.add(id, "loft", bone, sw, mat, role, {"sections": sections, "capStart": True, "capEnd": True, **({"weights": weights} if weights else {})})

    def path(self, id, bone, sw, mat, points, role="body", sagittal=False):
        """A loft along a free path of (ahead, up, left, rx, ry); the sections stand perpendicular to the path, and on a `sagittal` path (one that stays in the side plane) every section keeps ry along left, so the skin does not twist."""
        sections = []
        for i, p in enumerate(points):
            section = {"at": self.point(bone, p[:3]), "rx": p[3], "ry": p[4]}
            if sagittal:
                a, c = points[max(i - 1, 0)], points[min(i + 1, len(points) - 1)]
                t = unit((c[0] - a[0], c[1] - a[1], 0.0))
                section["rotation"] = self.rotation(bone, cross(Z, t), Z)
            sections.append(section)
        self.add(id, "loft", bone, sw, mat, role, {"sections": sections, "capStart": True, "capEnd": True})

    def turn(self, id, bone, sw, mat, origin, axis, profile, scale=None, role="body", repeat=None):
        """A profile of (axial, radial) revolved about an axis through a point in space."""
        self.add(id, "revolve", bone, sw, mat, role, {"profile": [[a, r] for a, r in profile], "axis": [n(x) for x in self.direction(bone, axis)], "origin": self.point(bone, origin), **({"transform": {"scale": scale}} if scale else {}), **({"repeat": repeat} if repeat else {})})


def text(en, de):
    return {"en": en, "de": de}


def standing_adult():
    b = Bench("standing-adult")
    skin, knit, denim, canvas = "skin", "fleece-sweatshirt", "denim", "canvas-sneaker"
    for s, m in (("l", 1), ("r", -1)):
        b.own_hose("thigh-" + s, "thigh-" + s, "ink", denim, [0.02, 0, 0], [0.41325, 0, 0], 0.031)
        b.own_hose("shank-" + s, "shank-" + s, "ink", denim, [0, 0, 0], [0.39, 0, 0], 0.031)
        b.ball("shoe-toe-" + s, "foot-" + s, "sunflower", canvas, (0.133, 0.07, m * 0.092), (0.117, 0.07, 0.082))
        b.ball("shoe-heel-" + s, "foot-" + s, "sunflower", canvas, (-0.012, 0.062, m * 0.088), (0.073, 0.062, 0.064))
        b.ball("shoe-instep-" + s, "foot-" + s, "sunflower", canvas, (0.045, 0.078, m * 0.09), (0.105, 0.062, 0.068))
    b.stack("shorts", "pelvis", "cherry", denim, "y", [(0.616, 0.0, 0.05, 0.062), (0.628, 0.0, 0.088, 0.108), (0.655, 0.0, 0.122, 0.146), (0.7, 0.0, 0.142, 0.168), (0.76, 0.0, 0.15, 0.176), (0.84, 0.0, 0.146, 0.17), (0.92, 0.0, 0.134, 0.156), (0.975, 0.0, 0.118, 0.136), (1.005, 0.0, 0.09, 0.104), (1.019, 0.0, 0.05, 0.058)], exponent=2.3)
    b.stack("jumper", "torso", "sky", knit, "y", [(0.956, 0.0, 0.045, 0.054), (0.968, 0.0, 0.082, 0.098), (0.995, 0.0, 0.116, 0.138), (1.04, 0.0, 0.134, 0.158), (1.1, 0.0, 0.142, 0.168), (1.16, 0.0, 0.139, 0.163), (1.23, 0.0, 0.128, 0.148), (1.3, 0.0, 0.113, 0.128), (1.36, 0.0, 0.09, 0.1), (1.4, 0.0, 0.055, 0.065)])
    b.ball("button-top", "torso", "sunflower", knit, (0.139, 1.15, 0), (0.016, 0.03, 0.03), role="detail")
    b.ball("button-low", "torso", "sunflower", knit, (0.133, 1.045, 0), (0.016, 0.03, 0.03), role="detail")
    for s, m in (("l", 1), ("r", -1)):
        b.own_hose("arm-" + s, "arm-" + s, "ink", knit, [0, 0, 0], [0.3135, 0, m * 0.036], 0.028)
        b.own_hose("forearm-" + s, "forearm-" + s, "ink", knit, [0, 0, m * 0.036], [0.247, 0, m * 0.062], 0.028)
        w = m * 0.062
        b.own_ball("cuff-" + s, "hand-" + s, "cream", skin, [0.0, 0, w], [0.022, 0.047, 0.047])
        b.own_ball("palm-" + s, "hand-" + s, "cream", skin, [0.072, 0, w], [0.066, 0.066, 0.05])
        b.own_hose("thumb-" + s, "hand-" + s, "cream", skin, [0.04, 0.05, w], [0.078, 0.108, w], 0.025)
        for name, v in (("index", 0.046), ("middle", 0.0), ("little", -0.046)):
            b.own_hose(name + "-" + s, "hand-" + s, "cream", skin, [0.112, v, w], [0.168, v * 1.08, w], 0.026)
    b.stack("head", "head", "cream", skin, "y", [(1.211, -0.02, 0.06, 0.072), (1.224, -0.02, 0.108, 0.13), (1.25, -0.019, 0.145, 0.174), (1.29, -0.018, 0.172, 0.206), (1.35, -0.015, 0.19, 0.234), (1.42, -0.014, 0.199, 0.247), (1.49, -0.014, 0.197, 0.245), (1.555, -0.014, 0.186, 0.228), (1.61, -0.016, 0.166, 0.198), (1.65, -0.015, 0.134, 0.16), (1.676, -0.015, 0.098, 0.116), (1.69, -0.015, 0.055, 0.064)])
    b.ball("cap", "head", "sunflower", knit, (-0.018, 1.585, 0), (0.192, 0.135, 0.236))
    b.ball("cap-brim", "head", "sunflower", knit, (-0.016, 1.582, 0), (0.204, 0.03, 0.25))
    b.ball("pompom", "head", "cherry", knit, (-0.035, 1.735, 0), (0.036, 0.036, 0.036))
    for s, m in (("l", 1), ("r", -1)):
        b.ball("eye-" + s, "head", "ink", skin, (0.171, 1.475, m * 0.08), (0.014, 0.048, 0.024), role="detail", turn=(Y, m * -22))
    b.ball("nose", "head", "cherry", skin, (0.182, 1.398, 0), (0.036, 0.036, 0.042))
    b.path("smile", "head", "ink", skin, [(0.146, 1.35, -0.116, 0.007, 0.006), (0.149, 1.336, -0.1, 0.014, 0.01), (0.152, 1.309, -0.06, 0.02, 0.013), (0.156, 1.296, 0.0, 0.023, 0.014), (0.152, 1.309, 0.06, 0.02, 0.013), (0.149, 1.336, 0.1, 0.014, 0.01), (0.146, 1.35, 0.116, 0.007, 0.006)], role="detail")
    return b, "👤️humans", {
        "essence": text("A bobble head on a pear: the cream head is a third of the figure and round from every side, everything below it is two soft blobs on ink hoses.", "Ein Wackelkopf auf einer Birne: der cremefarbene Kopf ist ein Drittel der Figur und von jeder Seite rund, alles darunter sind zwei weiche Kleckse auf Tuscheschläuchen."),
        "proportions": text("Head 0.48 m high, 0.40 m deep and 0.49 m wide under a cap that tops out at 1.72 m with a pompom above; the jumper is 0.34 m and the shorts 0.35 m wide so that the arms, which bow outwards by 0.06 m at the wrist, hang free of them; the gloves are 0.13 m mittens and the shoes 0.33 m bumps.", "Kopf 0,48 m hoch, 0,40 m tief und 0,49 m breit unter einer Mütze, die bei 1,72 m endet, der Bommel darüber; der Pulli ist 0,34 m und die Shorts 0,35 m breit, damit die Arme, die am Handgelenk 0,06 m nach außen bogen, frei daneben hängen; die Handschuhe sind 0,13-m-Fäustlinge und die Schuhe 0,33-m-Knubbel."),
        "simplified": text("Every limb segment is one ink capsule on its bone, so elbows and knees are the round ends of the hoses; head, jumper and shorts are stacks of round sections; a glove is a cuff roll, a palm ball, a thumb and three finger capsules on the hand bone; a shoe is three balls on the foot bone.", "Jedes Gliedsegment ist eine Tuschekapsel an seinem Knochen, Ellbogen und Knie sind also die runden Enden der Schläuche; Kopf, Pulli und Shorts sind Stapel runder Schnitte; ein Handschuh ist Bündchenwulst, Handballen, Daumen und drei Fingerkapseln am Handknochen; ein Schuh sind drei Kugeln am Fußknochen."),
        "omitted": text("Neck, ears, hair, finger joints, toes, hood, pocket, seams and folds.", "Hals, Ohren, Haare, Fingergelenke, Zehen, Kapuze, Tasche, Nähte und Falten.")}


def domestic_cat():
    b = Bench("domestic-cat")
    fur, pad = "short-fur", "bare-skin"
    spine = [{"bone": "lumbar", "weight": 0.4}, {"bone": "thorax-a", "weight": 0.3}, {"bone": "pelvis", "weight": 0.15}, {"bone": "thorax-b", "weight": 0.15}]
    for s, m in (("hf", 1), ("hn", -1)):
        b.own_hose("thigh-" + s, "thigh-" + s, "ink", fur, [0.02, 0, 0], [0.098, 0, 0], 0.015)
        b.own_hose("shank-" + s, "shank-" + s, "ink", fur, [0, 0, 0], [0.104, 0, 0], 0.014)
        b.own_hose("metatarsus-" + s, "metatarsus-" + s, "ink", fur, [0, 0, 0], [0.058, 0, 0], 0.014)
        b.own_ball("paw-" + s, "paw-" + s, "cream", pad, [0.013, 0.013, 0], [0.044, 0.024, 0.027])
    for s, m in (("ff", 1), ("fn", -1)):
        b.own_hose("humerus-" + s, "humerus-" + s, "ink", fur, [0.02, 0, 0], [0.09, 0, 0], 0.015)
        b.own_hose("forearm-" + s, "forearm-" + s, "ink", fur, [0, 0, 0], [0.0841, 0, 0], 0.014)
        b.own_hose("metacarpus-" + s, "metacarpus-" + s, "ink", fur, [0, 0, 0], [0.03, 0, 0], 0.014)
        b.own_ball("paw-" + s, "paw-" + s, "cream", pad, [0.012, 0.013, 0], [0.043, 0.024, 0.027])
    for i, length in ((1, 0.064), (2, 0.064), (3, 0.063), (4, 0.059)):
        b.own_hose("tail-%d" % i, "tail-%d" % i, "ink", fur, [0, 0, 0], [length, 0, 0], 0.015)
    b.own_ball("tail-tip", "tail-5", "sunflower", fur, [0.02, 0, 0], [0.038, 0.026, 0.026])
    b.stack("body", "thorax-a", "sunflower", fur, "x", [(-0.051, -0.008, 0.02, 0.018), (-0.044, -0.008, 0.036, 0.032), (-0.028, -0.008, 0.052, 0.046), (0.0, -0.007, 0.066, 0.058), (0.05, -0.002, 0.075, 0.066), (0.1, 0.0, 0.078, 0.066), (0.15, -0.004, 0.077, 0.059), (0.2, -0.008, 0.078, 0.064), (0.25, -0.012, 0.07, 0.066), (0.283, -0.013, 0.052, 0.052), (0.3, -0.012, 0.034, 0.034), (0.308, -0.012, 0.018, 0.018)], weights=spine)
    b.own_hose("neck", "neck", "sunflower", fur, [-0.03, 0, 0], [0.05, 0, 0], 0.045)
    b.ball("head", "head", "sunflower", fur, (0.384, 0.036, 0), (0.084, 0.086, 0.086))
    for s, m in (("f", 1), ("n", -1)):
        b.hose("ear-" + s, "ear-" + s, "sunflower", fur, (0.37, 0.098, m * 0.05), (0.376, 0.152, m * 0.058), 0.03, 0.013)
        b.ball("eye-" + s, "head", "ink", "cornea", (0.452, 0.068, m * 0.036), (0.007, 0.021, 0.01), role="detail", turn=(Y, m * -25))
    b.ball("nose", "head", "cherry", pad, (0.468, 0.02, 0), (0.022, 0.02, 0.022))
    return b, "🐕️animals", {
        "essence": text("A bean with a ball for a head on four hoses, round from every side.", "Eine Bohne mit einer Kugel als Kopf auf vier Schläuchen, von jeder Seite rund."),
        "proportions": text("The head is a 0.17 m ball on a 0.36 m bean that is 0.16 m high and 0.13 m wide; legs and tail are 0.03 m hoses, the paws 0.09 m cream bumps and the tail ends in a 0.08 m knob.", "Der Kopf ist eine 0,17-m-Kugel an einer 0,36-m-Bohne, die 0,16 m hoch und 0,13 m breit ist; Beine und Schwanz sind 0,03-m-Schläuche, die Pfoten 0,09-m-Höcker in Creme und der Schwanz endet in einem 0,08-m-Knubbel."),
        "simplified": text("The spine is one bean blended over pelvis, lumbar and thorax bones; every leg and tail segment is one ink capsule on its bone; a paw is one ellipsoid, an ear a round cone, the face two eye buttons and a nose ball.", "Die Wirbelsäule ist eine Bohne, über Becken-, Lenden- und Brustknochen gemittelt; jedes Bein- und Schwanzsegment ist eine Tuschekapsel an seinem Knochen; eine Pfote ist ein Ellipsoid, ein Ohr ein runder Kegel, das Gesicht zwei Augenknöpfe und eine Nasenkugel."),
        "omitted": text("Jaw, muzzle, whiskers, toes, shoulder blades, hips and fur.", "Kiefer, Schnauze, Schnurrhaare, Zehen, Schulterblätter, Hüften und Fell.")}


LOBES = {
    "lobe-far": ("fol-core-low", (0.1, 3.35, 1.85), (1.3, 1.2, 1.2)),
    "lobe-w2": ("fol-w2", (-1.35, 4.6, 1.23), (1.35, 1.2, 1.3)),
    "lobe-e1": ("fol-e1", (2.0, 3.05, 0.33), (1.39, 1.15, 1.5)),
    "lobe-core-low": ("fol-core-low", (0.0, 3.5, 0.0), (1.6, 1.3, 1.6)),
    "lobe-core-up": ("fol-core-up", (0.0, 4.5, 0.0), (1.4, 1.1, 1.4)),
    "lobe-top": ("fol-top", (-0.05, 5.25, 0.0), (1.3, 1.14, 1.3)),
    "lobe-w1": ("fol-w1", (-2.05, 3.0, -0.33), (1.38, 1.15, 1.5)),
    "lobe-e2": ("fol-e2", (1.3, 4.75, -1.14), (1.35, 1.2, 1.3)),
    "lobe-near": ("fol-core-low", (-0.1, 3.2, -1.85), (1.25, 1.15, 1.2)),
}
# apples: lobe and the direction from its centre (ahead, up, left) in which the apple sits on its skin
APPLES = [
    ("lobe-w1", (-0.5, 0.2, -0.5)), ("lobe-w1", (0.2, -0.45, -0.6)), ("lobe-w1", (-0.6, 0.45, 0.25)), ("lobe-w1", (-0.2, 0.3, 0.7)),
    ("lobe-e1", (0.45, 0.3, -0.5)), ("lobe-e1", (0.2, -0.5, -0.6)), ("lobe-e1", (0.65, -0.35, 0.2)), ("lobe-e1", (0.4, 0.45, 0.5)), ("lobe-e1", (0.75, -0.05, -0.4)),
    ("lobe-near", (0.3, -0.35, -0.6)), ("lobe-near", (-0.3, 0.4, -0.6)), ("lobe-near", (0.6, 0.3, -0.35)),
    ("lobe-far", (0.55, -0.3, 0.35)), ("lobe-far", (0.5, 0.4, 0.45)), ("lobe-far", (-0.35, 0.5, 0.5)),
    ("lobe-e2", (0.0, 0.4, -0.6)), ("lobe-e2", (0.5, -0.25, -0.5)), ("lobe-e2", (0.55, 0.45, 0.2)),
    ("lobe-w2", (-0.3, 0.35, -0.6)), ("lobe-w2", (0.55, 0.2, 0.45)), ("lobe-w2", (-0.4, 0.6, 0.3)),
    ("lobe-top", (-0.3, 0.5, -0.5)), ("lobe-top", (0.55, 0.35, 0.3)), ("lobe-top", (0.1, 0.7, 0.1)),
]
# lumps: lobe, direction from its centre and radius of a smaller ball that swells the skin of the lobe there
LUMPS = [
    ("lobe-top", (0.55, 0.45, -0.5), 0.62), ("lobe-top", (-0.6, 0.35, 0.45), 0.6),
    ("lobe-core-up", (0.3, 0.1, -0.95), 0.66), ("lobe-core-up", (-0.35, 0.15, 0.93), 0.66),
    ("lobe-w1", (-0.55, 0.75, -0.2), 0.6), ("lobe-w1", (0.15, 0.2, -0.95), 0.62),
    ("lobe-e1", (0.5, 0.78, 0.1), 0.6), ("lobe-e1", (-0.1, 0.25, -0.95), 0.62),
    ("lobe-w2", (-0.2, 0.3, 0.9), 0.58), ("lobe-e2", (0.25, 0.3, -0.9), 0.58),
    ("lobe-near", (-0.55, 0.5, -0.6), 0.55), ("lobe-far", (0.5, 0.55, 0.6), 0.55),
]


def on_skin(lobe, direction, depth=1.0):
    _, centre, radii = LOBES[lobe]
    length = math.sqrt(sum(x * x for x in direction))
    return tuple(centre[i] + radii[i] * direction[i] / length * depth for i in range(3))


def apple_tree():
    b = Bench("apple-tree")
    bark, leaf, fruit = "apple-bark", "apple-leaf-sun", "apple-fruit"
    b.turn("trunk-foot", "root-plate", "shade", bark, (0, 0, 0), Y, [(0, 0), (0, 0.55), (0.03, 0.645), (0.075, 0.655), (0.15, 0.6), (0.25, 0.51), (0.38, 0.435), (0.52, 0.4), (0.62, 0.3), (0.66, 0)])
    b.turn("trunk", "trunk", "shade", bark, (0, 0, 0), Y, [(0.3, 0), (0.32, 0.3), (0.4, 0.42), (0.7, 0.385), (1.2, 0.36), (1.6, 0.368), (1.78, 0.3), (1.84, 0)])
    b.turn("trunk-neck", "ld", "shade", bark, (0, 0, 0), Y, [(1.45, 0), (1.47, 0.28), (1.6, 0.368), (1.9, 0.38), (2.3, 0.4), (2.6, 0.42), (2.75, 0.34), (2.82, 0)])
    b.ball("knot-side", "trunk", "ink", bark, (0.04, 1.1, -0.345), (0.07, 0.12, 0.045), role="detail")
    b.ball("knot-front", "trunk", "ink", bark, (0.345, 1.1, 0.04), (0.045, 0.12, 0.07), role="detail")
    for id, (bone, centre, radii) in LOBES.items():
        b.ball(id, bone, "grass", leaf, centre, radii)
    for i, (lobe, direction, radius) in enumerate(LUMPS):
        b.ball("lump-%d" % (i + 1), LOBES[lobe][0], "grass", leaf, on_skin(lobe, direction, 0.62), (radius * 1.15, radius * 1.06, radius * 1.15))
    for i, (lobe, direction) in enumerate(APPLES):
        b.ball("apple-%d" % (i + 1), LOBES[lobe][0], "cherry", fruit, on_skin(lobe, direction, 0.97), (0.2, 0.2, 0.2), role="detail")
    return b, "🌳️vegetation", {
        "essence": text("A green cloud of fat balls full of red apples on a stump: the picture-book tree, round from every side.", "Eine grüne Wolke aus dicken Kugeln voller roter Äpfel auf einem Stumpf: der Bilderbuchbaum, von jeder Seite rund."),
        "proportions": text("Nine lobes of 2.3 to 3.2 m fill the realistic crown envelope (6.8 m by 6.2 m, top at 6.4 m) from 1.85 m up; the stump is 0.72 to 0.84 m thick with a 1.3 m foot and the apples are 0.4 m balls half sunk into the lobes.", "Neun Ballen von 2,3 bis 3,2 m füllen die realistische Kronenhülle (6,8 m mal 6,2 m, Spitze auf 6,4 m) ab 1,85 m; der Stumpf ist 0,72 bis 0,84 m dick mit 1,3-m-Fuß und die Äpfel sind 0,4-m-Kugeln, halb in die Ballen gedrückt."),
        "simplified": text("Every lobe is one ellipsoid on its foliage bone with a few smaller balls that make it lumpy; the apples sit on the skin of their lobe and sway with it; root plate, trunk and leader are three turned pieces that overlap; one knot hole faces the side and one the front, as the two drawings show it.", "Jeder Ballen ist ein Ellipsoid an seinem Laubknochen mit einigen kleineren Kugeln, die ihn bucklig machen; die Äpfel sitzen auf der Haut ihres Ballens und schwanken mit ihm; Wurzelteller, Stamm und Leittrieb sind drei überlappende Drehkörper; ein Astloch zeigt zur Seite und eines nach vorn, wie es die beiden Zeichnungen zeigen."),
        "omitted": text("Scaffold branches, spurs, single leaves, bark texture and the true number of fruit.", "Leitäste, Fruchtspieße, einzelne Blätter, Rindenstruktur und die wahre Zahl der Früchte.")}


def cafe_chair():
    b = Bench("cafe-chair")
    wood, steel = "beech-timber", "steel-tube"
    for s, m in (("l", 1), ("r", -1)):
        b.hose("leg-rear-" + s, "leg-rear", "sunflower", wood, (0.006, 0.028, m * 0.16), (0.06, 0.44, m * 0.172), 0.028, 0.04)
        b.hose("leg-front-" + s, "leg-front", "sunflower", wood, (0.45, 0.028, m * 0.168), (0.433, 0.44, m * 0.178), 0.028, 0.04)
        b.hose("post-" + s, "back", "sunflower", wood, (0.06, 0.46, m * 0.172), (0.022, 0.76, m * 0.158), 0.034, 0.028)
        b.hose("stretcher-" + s, "stretcher", "shade", steel, (0.026, 0.16, m * 0.164), (0.445, 0.16, m * 0.171), 0.024)
    b.stack("cushion", "seat", "cherry", wood, "y", [(0.413, 0.252, 0.13, 0.12), (0.42, 0.252, 0.185, 0.174), (0.438, 0.252, 0.22, 0.209), (0.476, 0.252, 0.234, 0.2225), (0.512, 0.252, 0.222, 0.211), (0.53, 0.252, 0.19, 0.18), (0.539, 0.252, 0.13, 0.12)], exponent=3)
    b.ball("cushion-tuft", "seat", "sunflower", wood, (0.262, 0.536, 0), (0.036, 0.016, 0.036), role="detail")
    b.own_ball("pad", "back", "cherry", wood, [0.28, 0.002, 0], [0.162, 0.046, 0.212])
    b.own_ball("pad-tuft", "back", "sunflower", wood, [0.28, -0.04, 0], [0.034, 0.016, 0.034], role="detail")
    return b, "🛋️furniture", {
        "essence": text("A pillow on four sausages with a balloon to lean on.", "Ein Kissen auf vier Würsten mit einem Ballon zum Anlehnen."),
        "proportions": text("Seat height 0.47 m, depth 0.47 m, width 0.445 m and overall height 0.88 m; the cushion is 0.13 m thick, the balloon 0.42 m by 0.32 m and 0.09 m thick, the legs swell from 0.056 m at the floor to 0.08 m under the seat.", "Sitzhöhe 0,47 m, Tiefe 0,47 m, Breite 0,445 m und Gesamthöhe 0,88 m; das Kissen ist 0,13 m dick, der Ballon 0,42 m mal 0,32 m und 0,09 m dick, die Beine schwellen von 0,056 m am Boden auf 0,08 m unter dem Sitz."),
        "simplified": text("Four tapered capsules for legs, two for the back posts, a stack of rounded squares for the cushion, one ellipsoid for the back and a cocoa capsule from rear to front leg on each side, where the side drawing shows one bar.", "Vier konische Kapseln als Beine, zwei als Lehnenpfosten, ein Stapel gerundeter Quadrate als Kissen, ein Ellipsoid als Lehne und je Seite eine kakaobraune Kapsel vom hinteren zum vorderen Bein, wo die Seitenzeichnung einen Stab zeigt."),
        "omitted": text("Seat frame, back slats, glides and joints.", "Sitzrahmen, Lehnensprossen, Gleiter und Verbindungen.")}


def city_car():
    b = Bench("city-car")
    paint, glass, rubber, alloy, trim = "paint", "glass", "rubber", "alloy", "plastic-trim"
    b.stack("body", "chassis", "cherry", paint, "x", [(-1.945, 0.63, 0.07, 0.14), (-1.925, 0.63, 0.16, 0.34), (-1.87, 0.635, 0.26, 0.54), (-1.75, 0.635, 0.345, 0.73), (-1.5, 0.63, 0.39, 0.86), (-1.0, 0.62, 0.395, 0.915), (0.0, 0.605, 0.385, 0.93), (1.0, 0.6, 0.375, 0.915), (1.4, 0.59, 0.35, 0.88), (1.7, 0.57, 0.29, 0.75), (1.85, 0.56, 0.21, 0.55), (1.92, 0.555, 0.13, 0.33), (1.945, 0.555, 0.06, 0.14)], exponent=2.6)
    b.stack("cabin", "chassis", "cherry", paint, "y", [(0.86, -0.395, 1.41, 0.8), (1.04, -0.395, 1.365, 0.76), (1.2, -0.435, 1.185, 0.7), (1.3, -0.47, 1.05, 0.66), (1.4, -0.465, 0.835, 0.59), (1.455, -0.465, 0.635, 0.47), (1.487, -0.46, 0.42, 0.31), (1.5, -0.46, 0.19, 0.14)], exponent=2.4)
    b.ball("windscreen", "chassis", "sky", glass, (0.633, 0.921, 0), (0.55, 0.4, 0.33), role="glazing", axes=((0, 0, 1), (0.862, -0.507, 0)))
    for s, m in (("l", 1), ("r", -1)):
        b.ball("window-front-" + s, "chassis", "sky", glass, (0.19, 1.108, m * 0.474), (0.48, 0.31, 0.22), role="glazing", axes=((0.959, -0.158, m * -0.232), (0, m * 0.8266, -0.5623)))
        b.ball("window-rear-" + s, "chassis", "sky", glass, (-0.88, 1.134, m * 0.525), (0.6, 0.31, 0.22), role="glazing", axes=((0.986, 0.067, m * 0.156), (0, m * 0.9198, -0.393)))
    b.own_ball("bonnet", "bonnet", "cherry", paint, [0.46, -0.005, 0], [0.46, 0.085, 0.68])
    b.ball("hatch-hinge", "chassis", "cherry", paint, (-1.47, 1.37, 0), (0.1, 0.09, 0.16), role="detail")
    b.own_ball("hatch", "hatch", "cherry", paint, [0.4, 0.08, 0], [0.4, 0.085, 0.56])
    b.own_ball("hatch-window", "hatch", "sky", glass, [0.3, 0.05, 0], [0.15, 0.08, 0.42], role="glazing")
    for s, m in (("l", 1), ("r", -1)):
        b.ball("headlight-" + s, "chassis", "sunflower", glass, (1.72, 0.66, m * 0.58), (0.15, 0.16, 0.16))
        b.ball("pupil-" + s, "chassis", "ink", glass, (1.856, 0.645, m * 0.555), (0.022, 0.06, 0.036), role="detail", turn=(Y, m * -12))
        b.ball("taillight-" + s, "chassis", "sunflower", glass, (-1.83, 0.66, m * 0.46), (0.09, 0.1, 0.13))
        b.hose("handle-" + s, "chassis", "cream", trim, (-0.12, 0.86, m * 0.795), (0.06, 0.86, m * 0.795), 0.035, role="detail")
        b.hose("mirror-stalk-" + s, "chassis", "cherry", paint, (0.6, 1.0, m * 0.7), (0.62, 1.06, m * 0.85), 0.04, role="detail")
        b.ball("mirror-" + s, "chassis", "cherry", paint, (0.62, 1.06, m * 0.86), (0.09, 0.07, 0.08), role="detail")
    b.path("grin", "chassis", "ink", trim, [(1.88, 0.6, -0.31, 0.012, 0.012), (1.892, 0.588, -0.285, 0.02, 0.022), (1.915, 0.545, -0.17, 0.026, 0.034), (1.93, 0.522, 0.0, 0.03, 0.038), (1.915, 0.545, 0.17, 0.026, 0.034), (1.892, 0.588, 0.285, 0.02, 0.022), (1.88, 0.6, 0.31, 0.012, 0.012)], role="detail")
    b.path("bumper-front", "chassis", "cream", trim, [(1.42, 0.365, -0.86, 0.04, 0.04), (1.47, 0.368, -0.848, 0.075, 0.075), (1.56, 0.372, -0.81, 0.09, 0.09), (1.73, 0.385, -0.66, 0.09, 0.09), (1.835, 0.398, -0.37, 0.09, 0.09), (1.86, 0.4, 0.0, 0.09, 0.09), (1.835, 0.398, 0.37, 0.09, 0.09), (1.73, 0.385, 0.66, 0.09, 0.09), (1.56, 0.372, 0.81, 0.09, 0.09), (1.47, 0.368, 0.848, 0.075, 0.075), (1.42, 0.365, 0.86, 0.04, 0.04)])
    b.path("bumper-rear", "chassis", "cream", trim, [(-1.48, 0.365, -0.86, 0.04, 0.04), (-1.53, 0.368, -0.848, 0.075, 0.075), (-1.62, 0.372, -0.8, 0.09, 0.09), (-1.76, 0.385, -0.64, 0.09, 0.09), (-1.84, 0.398, -0.35, 0.09, 0.09), (-1.86, 0.4, 0.0, 0.09, 0.09), (-1.84, 0.398, 0.35, 0.09, 0.09), (-1.76, 0.385, 0.64, 0.09, 0.09), (-1.62, 0.372, 0.8, 0.09, 0.09), (-1.53, 0.368, 0.848, 0.075, 0.075), (-1.48, 0.365, 0.86, 0.04, 0.04)])
    tyre = [(-0.13, 0), (-0.13, 0.2), (-0.118, 0.29), (-0.085, 0.352), (-0.04, 0.383), (0, 0.39), (0.04, 0.383), (0.085, 0.352), (0.118, 0.29), (0.13, 0.2), (0.13, 0)]
    hub = [(-0.06, 0), (-0.06, 0.168), (-0.01, 0.17), (0.022, 0.158), (0.045, 0.125), (0.06, 0.07), (0.066, 0)]
    for a, x in (("f", 1.15), ("r", -1.3)):
        for s, m in (("l", 1), ("r", -1)):
            b.turn("tyre-%s-%s" % (a, s), "axle-" + a, "ink", rubber, (x, 0.3 + 0.01 / 0.795, m * 0.84), (0, 0, m), tyre, scale=[1, 0.795, 1])
            b.turn("hub-%s-%s" % (a, s), "wheel-" + a, "sunflower", alloy, (x, 0.3, m * 0.945), (0, 0, m), hub)
            b.ball("nut-%s-%s" % (a, s), "wheel-" + a, "ink", alloy, (x, 0.385, m * 0.992), (0.028, 0.028, 0.02), role="detail", repeat={"count": 3, "rotationAxis": [0, 0, 1], "rotationRad": 2.094395})
    return b, "🚜️vehicles", {
        "essence": text("A red jelly bean with a bubble cabin on four black doughnuts that looks at you and grins.", "Eine rote Geleebohne mit Blasenkabine auf vier schwarzen Krapfen, die einen ansieht und grinst."),
        "proportions": text("Length 3.91 m, height 1.5 m and a 1.86 m body are the realistic ones; the tyres are 0.78 m by 0.62 m ovals, 0.26 m fat, and stand 0.04 m proud of the body so they read from the side; the headlights are 0.32 m balls.", "Länge 3,91 m, Höhe 1,5 m und 1,86 m Karosserie sind die realistischen; die Reifen sind Ovale von 0,78 m mal 0,62 m, 0,26 m dick, und stehen 0,04 m über die Karosserie hinaus, damit sie von der Seite lesbar sind; die Scheinwerfer sind 0,32-m-Kugeln."),
        "simplified": text("The body is one stack of rounded sections and the cabin a dome on it; the glazing is five ellipsoids inside the dome that swell out of it as windscreen and side bubbles, the pillars are what stays red between them; bonnet and hatch are pads on their bones and open, the hatch with its own window bubble on a hinge knob at the roof; grin and bumpers are sausages along the nose.", "Die Karosserie ist ein Stapel gerundeter Schnitte und die Kabine eine Kuppel darauf; die Verglasung sind fünf Ellipsoide in der Kuppel, die als Frontscheibe und Seitenblasen herausquellen, die Säulen sind, was dazwischen rot bleibt; Motorhaube und Heckklappe sind Polster an ihren Knochen und öffnen sich, die Klappe mit eigener Fensterblase an einem Scharnierknubbel am Dach; Grinsen und Stoßstangen sind Würste entlang der Nase."),
        "omitted": text("Wheel arches, door seams, wipers, number plate, grille, spokes, tread, exhaust and the interior.", "Radhäuser, Türfugen, Wischer, Kennzeichen, Kühlergrill, Speichen, Profil, Auspuff und der Innenraum.")}


def street_lamp():
    b = Bench("street-lamp")
    steel, concrete, alu, poly = "galv-steel", "concrete", "aluminium-anodised", "polycarbonate"
    b.turn("base", "foundation", "cherry", concrete, (0, 0, 0), Y, [(0, 0), (0, 0.2), (0.012, 0.232), (0.04, 0.244), (0.1, 0.245), (0.2, 0.232), (0.3, 0.205), (0.4, 0.165), (0.46, 0.115), (0.49, 0.06), (0.5, 0)])
    b.own_hose("pole", "pole", "sky", steel, [0.33, 0, 0], [5.18, 0, 0], 0.13, 0.08)
    b.own_ball("collar", "pole", "sunflower", steel, [0.52, 0, 0], [0.06, 0.172, 0.172], role="detail")
    r = 0.078
    b.path("neck", "arm", "sky", steel, [(0, 5.16, 0, r, r), (0, 5.5, 0, r, r), (0.022, 5.66, 0, r, r), (0.085, 5.79, 0, r, r), (0.19, 5.875, 0, r, r), (0.34, 5.912, 0, r, r), (0.6, 5.915, 0, r, r), (0.9, 5.915, 0, r, r), (0.95, 5.915, 0, r * 0.8, r * 0.8), (0.975, 5.915, 0, r * 0.4, r * 0.4)], sagittal=True)
    b.turn("bell", "head", "cherry", alu, (0.9, 5.8, 0), Y, [(0.13, 0), (0.122, 0.07), (0.1, 0.13), (0.03, 0.185), (-0.04, 0.21), (-0.14, 0.248), (-0.24, 0.278), (-0.31, 0.29), (-0.36, 0.28), (-0.385, 0.25), (-0.392, 0.2), (-0.392, 0)])
    b.ball("bulb", "head", "sunflower", poly, (0.9, 5.36, 0), (0.19, 0.17, 0.19))
    return b, "🪑️objects", {
        "essence": text("A drinking straw with a bell on its end and a glowing ball in the bell.", "Ein Trinkhalm mit einer Glocke am Ende und einer leuchtenden Kugel in der Glocke."),
        "proportions": text("Height 6 m and the 0.5 m foot are the realistic ones; the pole is 0.26 m thick at the foot and 0.16 m at the top, the bell 0.58 m across and 0.52 m high with a 0.38 m bulb hanging out of it.", "Höhe 6 m und der 0,5-m-Fuß sind die realistischen; der Mast ist am Fuß 0,26 m und oben 0,16 m dick, die Glocke 0,58 m breit und 0,52 m hoch mit einer 0,38-m-Birne, die heraushängt."),
        "simplified": text("The foot is one turned gumdrop, the pole a tapered capsule with a bead for a collar, arm and strut one hose that bends over on the arm bone, the luminaire a turned bell and a ball on the head bone.", "Der Fuß ist ein gedrehter Gummibonbon, der Mast eine konische Kapsel mit einer Perle als Manschette, Ausleger und Strebe ein Schlauch, der am Auslegerknochen umbiegt, die Leuchte eine gedrehte Glocke und eine Kugel am Kopfknochen."),
        "omitted": text("Anchor bolts, door, clamp, cooling fins and the glass cover.", "Ankerbolzen, Masttür, Klemme, Kühlrippen und die Glasabdeckung.")}


ASSETS = {"standing-adult": standing_adult, "domestic-cat": domestic_cat, "apple-tree": apple_tree, "cafe-chair": cafe_chair, "city-car": city_car, "street-lamp": street_lamp}
MARK = ',\n    "volumes": {'
TAIL = "\n  }\n}\n"


def write(bench, category, decisions):
    lines = ['    "volumes": {', '      "50": {', '        "status": "authored",', '        "denominator": 50,', '        "body": [']
    lines += ["          %s%s" % (json.dumps(solid, ensure_ascii=False), "," if i < len(bench.solids) - 1 else "") for i, solid in enumerate(bench.solids)]
    lines += ["        ],", '        "decisions": {']
    keys = list(decisions.items())
    lines += ['          "%s": %s%s' % (key, json.dumps(value, ensure_ascii=False), "," if i < len(keys) - 1 else "") for i, (key, value) in enumerate(keys)]
    lines += ["        }", "      }", "    }"]
    path = os.path.join(CATALOG, category, bench.asset, "🎭️styles", "goofy", "🔣️.json")
    with open(path, encoding="utf8") as file:
        document = file.read()
    head = document[:document.index(MARK)] if MARK in document else document[:document.rindex(TAIL)]
    document = head + ",\n" + "\n".join(lines) + TAIL
    json.loads(document)
    with open(path, "w", encoding="utf8") as file:
        file.write(document)
    print(bench.asset, len(bench.solids), "solids")


for name in sys.argv[1:] or ASSETS:
    write(*ASSETS[name]())
