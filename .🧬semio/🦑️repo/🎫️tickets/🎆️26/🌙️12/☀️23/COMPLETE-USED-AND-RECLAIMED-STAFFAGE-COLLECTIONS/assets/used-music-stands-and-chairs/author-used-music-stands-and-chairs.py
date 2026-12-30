#!/usr/bin/env python3
"""🎼️ Authoritative author script of the staffage asset `used-music-stands-and-chairs`: a stack of four second-hand orchestra chairs with four folded music stands laid across the top seat.

Every hand-chosen number is stated here in world metres (x ahead, y up, z left) for the stored pose; the script converts it to the bone-local data of the
`semio.staffage/v2` document, draws the 2D shapes of every scale and view to the same numbers as the solids and writes `🔣️.json` next to itself.

@see ../../brief.md — the binding brief of this ticket
@see ../../../../🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE/r3-tools.md — the validation and rendering tools
"""
import json
import math
import os

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "🔣️.json")
SCALES = (50, 100, 200, 500)
FEATURE = {50: 0.0075, 100: 0.015, 200: 0.03, 500: 0.075}
TUBE = 0.010
PITCH, SHIFT = 0.08, 0.04
SEAT_H, RAIL_Y = 0.47, 0.41
XF, XB, FOOT_F, FOOT_B = 0.17, -0.17, 0.20, -0.24
TOP = (-0.262, 0.84)
ZL = 0.225
PLACE = 1.25
STAND_AHEAD = 0.68
X_E, Y0, PILE = -0.025, SEAT_H + 3 * PITCH + 0.013, 0.037
R0, LEG, STRUT, PHI = 0.014, 0.34, 0.14, 58.0
EXTEND, TILT = 0.38, 15.0
LEGS = (("a", 0.0), ("b", 120.0), ("c", 240.0))
EARS = {1: (18.0, 4.0), 2: (0.0, 25.0), 3: (10.0, 10.0), 4: (30.0, 0.0)}
DENSITY = {"painted-steel": 7850, "beech-plywood": 700, "upholstery": 80, "black-plastic": 950, "nickel-steel": 7850, "lacquered-steel": 7850, "paper": 800}
TF = 1 - (17 / 20) ** 2


def v_add(a, b):
    """➕️ Sum of two 3-vectors."""
    return (a[0] + b[0], a[1] + b[1], a[2] + b[2])


def v_sub(a, b):
    """➖️ Difference of two 3-vectors."""
    return (a[0] - b[0], a[1] - b[1], a[2] - b[2])


def v_mul(a, k):
    """✖️ A 3-vector scaled by k."""
    return (a[0] * k, a[1] * k, a[2] * k)


def v_dot(a, b):
    """🔘️ Dot product."""
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def v_len(a):
    """📏️ Length of a 3-vector."""
    return math.sqrt(v_dot(a, a))


def v_unit(a):
    """🎯️ The unit vector of a."""
    n = v_len(a)
    return (a[0] / n, a[1] / n, a[2] / n)


def v_cross(a, b):
    """❎️ Cross product."""
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def m_cols(m):
    """🧱️ The three columns of a 3x3 matrix given as columns."""
    return m


def m_apply(m, p):
    """🔁️ Matrix (as columns u, v, w) times a vector."""
    return v_add(v_add(v_mul(m[0], p[0]), v_mul(m[1], p[1])), v_mul(m[2], p[2]))


def m_apply_t(m, p):
    """🔙️ Transposed matrix (columns u, v, w) times a vector: the components of p along u, v, w."""
    return (v_dot(m[0], p), v_dot(m[1], p), v_dot(m[2], p))


def m_mul(a, b):
    """🧮️ Product of two matrices given as columns."""
    return (m_apply(a, b[0]), m_apply(a, b[1]), m_apply(a, b[2]))


def rot_w(deg):
    """🔄️ The rotation about the local w axis by deg, as columns."""
    c, s = math.cos(math.radians(deg)), math.sin(math.radians(deg))
    return ((c, s, 0.0), (-s, c, 0.0), (0.0, 0.0, 1.0))


def quat(m):
    """🌀️ The unit quaternion [x, y, z, w] of a rotation matrix given as columns."""
    r = [[m[j][i] for j in range(3)] for i in range(3)]
    t = r[0][0] + r[1][1] + r[2][2]
    if t > 0:
        s = math.sqrt(t + 1.0) * 2
        q = ((r[2][1] - r[1][2]) / s, (r[0][2] - r[2][0]) / s, (r[1][0] - r[0][1]) / s, 0.25 * s)
    elif r[0][0] > r[1][1] and r[0][0] > r[2][2]:
        s = math.sqrt(1.0 + r[0][0] - r[1][1] - r[2][2]) * 2
        q = (0.25 * s, (r[0][1] + r[1][0]) / s, (r[0][2] + r[2][0]) / s, (r[2][1] - r[1][2]) / s)
    elif r[1][1] > r[2][2]:
        s = math.sqrt(1.0 + r[1][1] - r[0][0] - r[2][2]) * 2
        q = ((r[0][1] + r[1][0]) / s, 0.25 * s, (r[1][2] + r[2][1]) / s, (r[0][2] - r[2][0]) / s)
    else:
        s = math.sqrt(1.0 + r[2][2] - r[0][0] - r[1][1]) * 2
        q = ((r[0][2] + r[2][0]) / s, (r[1][2] + r[2][1]) / s, 0.25 * s, (r[1][0] - r[0][1]) / s)
    n = math.sqrt(sum(c * c for c in q))
    return [round(c / n, 6) for c in q]


def rd(x, n=5):
    """🔢️ A rounded float without negative zero."""
    v = round(x, n)
    return 0.0 if v == 0 else v


def t(en, de):
    """🗣️ A bilingual text, English first."""
    return {"en": en, "de": de}


def polar(cx, cz, r, theta):
    """🧭️ The plan point at radius r and plan angle theta (degrees from +x towards +z) about (cx, cz): returns (x, z)."""
    a = math.radians(theta)
    return (cx + r * math.cos(a), cz + r * math.sin(a))


def hull2(points):
    """🪢️ The convex hull of 2D points, counter-clockwise (monotone chain)."""
    pts = sorted(set((round(p[0], 6), round(p[1], 6)) for p in points))
    if len(pts) <= 2:
        return pts

    def cross(o, a, b):
        """✳️ Turn of o-a-b."""
        return (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])

    lower, upper = [], []
    for p in pts:
        while len(lower) >= 2 and cross(lower[-2], lower[-1], p) <= 0:
            lower.pop()
        lower.append(p)
    for p in reversed(pts):
        while len(upper) >= 2 and cross(upper[-2], upper[-1], p) <= 0:
            upper.pop()
        upper.append(p)
    return lower[:-1] + upper[:-1]


def ring(c, axis, r, n=24):
    """⭕️ Sample points of a circle of radius r about a world axis through c."""
    a = v_unit(axis)
    ref = (0.0, 1.0, 0.0) if abs(a[1]) < 0.9 else (1.0, 0.0, 0.0)
    e1 = v_unit(v_cross(a, ref))
    e2 = v_cross(a, e1)
    return [v_add(c, v_add(v_mul(e1, r * math.cos(2 * math.pi * i / n)), v_mul(e2, r * math.sin(2 * math.pi * i / n)))) for i in range(n)]



def rot_u(deg):
    """🌪️ The twist about the local u axis by deg, as columns (v towards -w)."""
    c, s = math.cos(math.radians(deg)), math.sin(math.radians(deg))
    return ((1.0, 0.0, 0.0), (0.0, c, -s), (0.0, s, c))


EX, EY, EZ = (1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0)


class Rig:
    """🦴️ The rig with its rest frames: a bone is placed in its parent, turned about the parent's w and then twisted about its own u."""

    def __init__(self):
        """🏗️ An empty rig."""
        self.bones = []
        self.frames = {}

    def bone(self, bid, parent, x, y, angle, length, joint, title, z=0.0, twist=0.0):
        """➕️ Adds a bone and stores its rest frame."""
        b = {"id": bid, "parent": parent, "title": title, "x": rd(x), "y": rd(y), "angleDeg": rd(angle, 4), "lengthM": rd(length), "joint": joint}
        if z:
            b["z"] = rd(z)
        twist = (twist + 180.0) % 360.0 - 180.0
        if twist:
            b["twistDeg"] = rd(twist, 4)
        self.bones.append(b)
        self.frames[bid] = self.place(b, {}, self.frames.get(parent))
        return b

    @staticmethod
    def place(b, off, parent, root=(0.0, 0.0)):
        """📌️ The frame of a bone under an offset, from the frame of its parent."""
        rot = m_mul(m_mul(rot_w(b["angleDeg"]), rot_u(b.get("twistDeg", 0.0))), rot_w(off.get("angleDeg", 0.0)))
        pos = (b["x"] + off.get("dx", 0.0), b["y"] + off.get("dy", 0.0), b.get("z", 0.0))
        if parent is None:
            return (rot, (pos[0] + root[0], pos[1] + root[1], pos[2]))
        return (m_mul(parent[0], rot), v_add(parent[1], m_apply(parent[0], pos)))

    def posed(self, offsets, root=(0.0, 0.0)):
        """🤸️ The frames of every bone under the bone offsets of a pose."""
        frames = {}
        for b in self.bones:
            frames[b["id"]] = self.place(b, offsets.get(b["id"], {}), frames.get(b["parent"]), root)
        return frames

    def local(self, bid, p):
        """📍️ The bone-local coordinates of a world point of the rest pose."""
        m, o = self.frames[bid]
        return m_apply_t(m, v_sub(p, o))

    def local_dir(self, bid, d):
        """🧭️ The bone-local components of a world direction."""
        return m_apply_t(self.frames[bid][0], d)

    def rel_rot(self, bid, axes):
        """🌀️ The quaternion of a world orientation (columns) relative to the bone frame."""
        m = self.frames[bid][0]
        return quat(tuple(m_apply_t(m, a) for a in axes))


RIG = Rig()


def chair_origin(k):
    """🪑️ The floor point under the seat centre of chair k in the stack."""
    return ((k - 1) * SHIFT, (k - 1) * PITCH)


def stand_point(i, a, n, z=0.0):
    """🎼️ The world point of the folded stand i at the distance a along its tube from the lower end, n above the tube axis and z to the left."""
    return (X_E + a, Y0 + (i - 1) * PILE + n, z)


def leg_dir(theta):
    """🦵️ The unit direction of a leg plane about the tube of a lying stand: 0 is up towards the desk, in (x, y, z)."""
    a = math.radians(theta)
    return (0.0, math.cos(a), math.sin(a))


def build_rig():
    """🦴️ The rig: a fixed root, chair 1 on it, chairs 2 to 4 each on a lift and a slide, and per stand a lift, a slide, the outer tube, the inner tube, the desk, its ledge, the sleeve, three legs and three struts."""
    RIG.bone("set", None, 0.0, 0.0, 0.0, 0.0, {"type": "fixed"}, t("Floor origin of the set, under the seat centre of the bottom chair", "Bodenursprung des Satzes, unter der Sitzmitte des untersten Stuhls"))
    RIG.bone("chair-1", "set", 0.0, 0.0, 90.0, SEAT_H, {"type": "fixed"}, t("Chair 1, the bottom chair of the stack: from the floor to the seat", "Stuhl 1, der unterste des Stapels: vom Boden bis zum Sitz"))
    for k in (2, 3, 4):
        ox, oy = chair_origin(k)
        RIG.bone(f"chair-{k}-lift", "set", ox, oy, 0.0, 0.0, {"type": "prismatic", "axisDeg": 90, "minM": -0.3, "maxM": 0.3}, t(f"Lift of chair {k}: raises it off the stack and lowers it to the floor", f"Hub von Stuhl {k}: hebt ihn vom Stapel und senkt ihn auf den Boden"))
        RIG.bone(f"chair-{k}", f"chair-{k}-lift", 0.0, 0.0, 90.0, SEAT_H, {"type": "prismatic", "axisDeg": 0, "minM": 0, "maxM": 4.0}, t(f"Chair {k}, from its feet to the seat; slides ahead to its place", f"Stuhl {k}, von den Füßen bis zum Sitz; fährt nach vorn an seinen Platz"))
    for i in (1, 2, 3, 4):
        e = stand_point(i, 0.0, 0.0)
        RIG.bone(f"stand-{i}-lift", "set", e[0], e[1], 0.0, 0.0, {"type": "prismatic", "axisDeg": 90, "minM": -0.9, "maxM": 0.2}, t(f"Lift of stand {i}: raises it off the pile and lowers it to the floor", f"Hub von Pult {i}: hebt es vom Stoß und senkt es auf den Boden"))
        RIG.bone(f"stand-{i}-slide", f"stand-{i}-lift", 0.0, 0.0, 0.0, 0.0, {"type": "prismatic", "axisDeg": 0, "minM": 0, "maxM": 4.6}, t(f"Slide of stand {i}: carries it ahead to its place", f"Schlitten von Pult {i}: trägt es nach vorn an seinen Platz"))
        RIG.bone(f"stand-{i}", f"stand-{i}-slide", 0.0, 0.0, 0.0, 0.5, {"type": "revolute", "minDeg": 0, "maxDeg": 90}, t(f"Stand {i}: outer tube from its lower end to the clamp, lying when folded and turned upright for use", f"Pult {i}: Außenrohr vom unteren Ende bis zur Klemme, gefaltet liegend und zum Gebrauch aufgerichtet"))
        RIG.bone(f"inner-{i}", f"stand-{i}", 0.02, 0.0, 0.0, 0.5, {"type": "prismatic", "axisDeg": 0, "minM": 0, "maxM": 0.4}, t(f"Stand {i}: inner tube with the head, drawn out of the outer tube", f"Pult {i}: Innenrohr mit Kopf, aus dem Außenrohr gezogen"))
        RIG.bone(f"desk-{i}", f"inner-{i}", 0.525, 0.020, 180.0, 0.29, {"type": "revolute", "minDeg": -40, "maxDeg": 0}, t(f"Stand {i}: desk plate with the part booklet, hinged at the head", f"Pult {i}: Pultplatte mit dem Notenheft, am Kopf angelenkt"))
        RIG.bone(f"ledge-{i}", f"desk-{i}", 0.29, -0.0045, 180.0, 0.035, {"type": "revolute", "minDeg": 0, "maxDeg": 90}, t(f"Stand {i}: folding ledge at the lower edge of the desk", f"Pult {i}: Klappleiste an der Unterkante der Pultplatte"))
        RIG.bone(f"sleeve-{i}", f"stand-{i}", 2 * STRUT, 0.0, 0.0, 0.0, {"type": "prismatic", "axisDeg": 0, "minM": -2 * STRUT, "maxM": 0}, t(f"Stand {i}: sliding sleeve that carries the three legs", f"Pult {i}: Schiebemuffe, die die drei Beine trägt"))
        for key, theta in LEGS:
            d = leg_dir(theta)
            RIG.bone(f"leg-{i}-{key}", f"sleeve-{i}", 0.0, R0 * d[1], 180.0, LEG, {"type": "revolute", "minDeg": 0, "maxDeg": 65}, t(f"Stand {i}: leg {key.upper()}, hinged at the sleeve", f"Pult {i}: Bein {key.upper()}, an der Muffe angelenkt"), z=R0 * d[2], twist=theta + 180.0)
            RIG.bone(f"strut-{i}-{key}", f"stand-{i}", 0.0, R0 * d[1], 0.0, STRUT, {"type": "revolute", "minDeg": 0, "maxDeg": 65}, t(f"Stand {i}: strut {key.upper()} from the tube end to the middle of its leg", f"Pult {i}: Strebe {key.upper()} vom Rohrende zur Mitte ihres Beins"), z=R0 * d[2], twist=-theta)


class Part:
    """🧩️ One solid of one scale in world coordinates of the stored pose, with its list memberships, its drawing and its mass."""

    def __init__(self, pid, bone, mat, role, tone, region, geo, **kw):
        """🏗️ A part: geo is a box, a cylinder, a capsule or a ball in world metres."""
        self.id, self.bone, self.mat, self.role, self.tone, self.region, self.geo = pid, bone, mat, role, tone, region, geo
        self.slender = kw.get("slender", False)
        self.sheet = kw.get("sheet", False)
        self.texture = kw.get("texture", False)
        self.only = kw.get("only", None)
        self.member = None if self.texture else kw.get("member", bone)
        self.members = kw.get("members", None)
        self.thermal = not self.texture and self.only is None
        self.mf = kw.get("mf", 1.0)
        self.corner = kw.get("corner", None)
        self.glued = kw.get("glued", None)

    def solid(self):
        """💡️ The bone-local volume solid."""
        g = self.geo
        s = {"id": self.id, "bone": self.bone, "material": self.mat, "role": self.role, "tone": self.tone}
        if g["t"] == "cyl":
            ax = v_sub(g["p1"], g["p0"])
            length = v_len(ax)
            s.update({"kind": "revolve", "profile": [[0.0, 0.0], [0.0, rd(g["r"])], [rd(length), rd(g["r"])], [rd(length), 0.0]], "axis": [rd(c, 6) for c in RIG.local_dir(self.bone, v_unit(ax))], "origin": [rd(c) for c in RIG.local(self.bone, g["p0"])]})
        elif g["t"] == "box":
            s.update({"kind": "box", "size": [rd(c) for c in g["s"]], "transform": {"rotation": RIG.rel_rot(self.bone, g["ax"]), "translation": [rd(c) for c in RIG.local(self.bone, g["c"])]}})
            if self.corner:
                s["cornerRadius"] = self.corner
        elif g["t"] == "caps":
            s.update({"kind": "capsule", "p0": [rd(c) for c in RIG.local(self.bone, g["p0"])], "p1": [rd(c) for c in RIG.local(self.bone, g["p1"])], "r0": rd(g["r"]), "r1": rd(g["r"])})
        else:
            s.update({"kind": "ellipsoid", "radii": [rd(g["r"])] * 3, "transform": {"translation": [rd(c) for c in RIG.local(self.bone, g["c"])]}})
        for flag in ("slender", "sheet", "texture"):
            if getattr(self, flag):
                s[flag] = True
        return s

    def points(self):
        """☁️ World sample points of the convex part."""
        g = self.geo
        if g["t"] == "box":
            return [v_add(g["c"], v_add(v_add(v_mul(g["ax"][0], sx * g["s"][0] / 2), v_mul(g["ax"][1], sy * g["s"][1] / 2)), v_mul(g["ax"][2], sz * g["s"][2] / 2))) for sx in (-1, 1) for sy in (-1, 1) for sz in (-1, 1)]
        if g["t"] == "cyl":
            ax = v_sub(g["p1"], g["p0"])
            return ring(g["p0"], ax, g["r"]) + ring(g["p1"], ax, g["r"])
        w = self.frame()[0][2]
        centres = (g["p0"], g["p1"]) if g["t"] == "caps" else (g["c"],)
        return [q for c in centres for q in ring(v_add(c, v_mul(w, g["r"])), w, g["r"]) + ring(v_sub(c, v_mul(w, g["r"])), w, g["r"])]

    def frame(self):
        """🧭️ The rest frame of the bone of the part."""
        return RIG.frames[self.bone]

    def profile(self):
        """✏️ The outline of the part in the (u, v) plane of its bone."""
        return hull2([RIG.local(self.bone, p)[:2] for p in self.points()])

    def span(self):
        """↔️ The lateral span of the part along the w of its bone, as rest positions in asset coordinates."""
        ws = [RIG.local(self.bone, p)[2] for p in self.points()]
        z = self.frame()[1][2]
        return rd(z + min(ws)), rd(z + max(ws))

    def depth(self):
        """🔭️ Painting keys per view: the nearest point to the viewer (elevation from -z, front from +x, plan from +y)."""
        pts = self.points()
        return {"elevation": -min(p[2] for p in pts), "front": max(p[0] for p in pts), "plan": max(p[1] for p in pts)}

    def mass(self):
        """⚖️ Mass in kg and world centre of mass, from the section share and the density of the material."""
        g = self.geo
        rho = DENSITY[self.mat] * self.mf
        if g["t"] == "box":
            return g["s"][0] * g["s"][1] * g["s"][2] * rho, g["c"]
        if g["t"] == "ball":
            return 4 / 3 * math.pi * g["r"] ** 3 * rho, g["c"]
        return math.pi * g["r"] ** 2 * v_len(v_sub(g["p1"], g["p0"])) * rho, v_mul(v_add(g["p0"], g["p1"]), 0.5)

    def area(self):
        """🧴️ Outer surface in m², the first estimate of the region areas."""
        g = self.geo
        if g["t"] == "box":
            a, b, c = g["s"]
            return 2 * (a * b + b * c + a * c)
        if g["t"] == "ball":
            return 4 * math.pi * g["r"] ** 2
        return 2 * math.pi * g["r"] * v_len(v_sub(g["p1"], g["p0"])) + 2 * math.pi * g["r"] ** 2

    def shape(self, view, z, role):
        """🖊️ The filled 2D shape of the part: its bone-plane outline, in front and plan swept along the w of its bone."""
        sh = {"id": self.id, "bone": self.bone, "role": "texture" if self.texture else role, "z": z, "filled": True, "tone": self.tone, "region": self.region, "material": self.mat, "kind": "poly", "points": [[rd(a), rd(b)] for a, b in self.profile()], "closed": True}
        if view != "elevation":
            z0, z1 = self.span()
            sh["solid"] = {"kind": "extruded", "sweep": "w", "z0": z0, "z1": z1}
        return sh


def cyl(pid, bone, mat, role, tone, region, p0, p1, r, **kw):
    """🥢️ A round bar or tube between two world points."""
    return Part(pid, bone, mat, role, tone, region, {"t": "cyl", "p0": p0, "p1": p1, "r": r}, **kw)


def caps(pid, bone, mat, role, tone, region, p0, p1, r, **kw):
    """💊️ A round bar with rounded ends between two world points."""
    return Part(pid, bone, mat, role, tone, region, {"t": "caps", "p0": p0, "p1": p1, "r": r}, **kw)


def box(pid, bone, mat, role, tone, region, c, s, ax=(EX, EY, EZ), **kw):
    """📦️ A box of the size s along the axes ax about the world centre c."""
    return Part(pid, bone, mat, role, tone, region, {"t": "box", "c": c, "s": s, "ax": ax}, **kw)


def ball(pid, bone, mat, role, tone, region, c, r, **kw):
    """⚽️ A ball about a world centre: the rounded bend of a tube."""
    return Part(pid, bone, mat, role, tone, region, {"t": "ball", "c": c, "r": r}, **kw)


UB = v_unit((TOP[0] - XB, TOP[1] - RAIL_Y, 0.0))
NB = (UB[1], -UB[0], 0.0)
BACK_C = (XB + UB[0] * 0.33, RAIL_Y + UB[1] * 0.33)
STEEL = ("painted-steel", "body", 0.2, "chair-frame")
NICKEL = ("nickel-steel", "detail", 0.72, "stand-frame")
SIDES = (("l", 1), ("r", -1))


def chair_tubes(k, w, foot_y, slender):
    """🪑️ The six bent frame tubes of chair k that every scale keeps at their true 20 mm section: two front legs, two back legs and two back uprights."""
    b = f"chair-{k}"
    out = []
    for side, sg in SIDES:
        z = sg * ZL
        out.append(cyl(f"front-leg-{k}-{side}", b, *STEEL, w(FOOT_F, foot_y, z), w(XF, RAIL_Y, z), TUBE, mf=TF, slender=slender))
        out.append(cyl(f"back-leg-{k}-{side}", b, *STEEL, w(FOOT_B, foot_y, z), w(XB, RAIL_Y, z), TUBE, mf=TF, slender=slender))
        out.append(cyl(f"upright-{k}-{side}", b, *STEEL, w(XB, RAIL_Y, z), w(TOP[0], TOP[1], z), TUBE, mf=TF, slender=slender))
    return out


def chair_w(k):
    """📍️ The function that places a chair-local point (x ahead, y up, z left) of chair k in the stack."""
    ox, oy = chair_origin(k)
    return lambda x, y, z: (ox + x, oy + y, z)


def chair_50(k):
    """🪑️ Chair k at 1:50: every tube, bend, glide and buffer, the plywood boards and the two pads, and what use left on them."""
    b, w = f"chair-{k}", chair_w(k)
    out = chair_tubes(k, w, 0.006, False)
    for side, sg in SIDES:
        z = sg * ZL
        out.append(ball(f"knee-{k}-{side}", b, *STEEL, w(XF, RAIL_Y, z), TUBE, mf=TF))
        out.append(ball(f"bend-{k}-{side}", b, *STEEL, w(XB, RAIL_Y, z), TUBE, mf=TF))
        out.append(ball(f"plug-{k}-{side}", b, "black-plastic", "detail", 0.12, "chair-frame", w(TOP[0], TOP[1], z), TUBE, member=None))
        out.append(cyl(f"front-glide-{k}-{side}", b, "black-plastic", "detail", 0.12, "chair-frame", w(FOOT_F, 0.0, z), w(FOOT_F, 0.012, z), 0.013))
        out.append(cyl(f"back-glide-{k}-{side}", b, "black-plastic", "detail", 0.12, "chair-frame", w(FOOT_B, 0.0, z), w(FOOT_B, 0.012, z), 0.013))
        out.append(cyl(f"stretcher-{k}-{side}", b, *STEEL, w(XB, RAIL_Y, sg * 0.15), w(XF, RAIL_Y, sg * 0.15), TUBE, mf=TF))
        for end, x in (("f", 0.10), ("b", -0.10)):
            out.append(box(f"buffer-{k}-{side}-{end}", b, "black-plastic", "detail", 0.12, "chair-frame", w(x, 0.395, sg * 0.15), (0.03, 0.010, 0.024)))
    out.append(cyl(f"front-rail-{k}", b, *STEEL, w(XF, RAIL_Y, -ZL), w(XF, RAIL_Y, ZL), TUBE, mf=TF))
    out.append(cyl(f"back-rail-{k}", b, *STEEL, w(XB, RAIL_Y, -ZL), w(XB, RAIL_Y, ZL), TUBE, mf=TF))
    out.append(box(f"seat-board-{k}", b, "beech-plywood", "body", 0.7, "plywood", w(0.0, 0.425, 0.0), (0.42, 0.010, 0.41), glued="+u"))
    out.append(box(f"seat-pad-{k}", b, "upholstery", "body", 0.36, "upholstery", w(0.0, 0.45, 0.0), (0.42, 0.040, 0.41), corner=0.012, glued="-u"))
    c = w(BACK_C[0], BACK_C[1], 0.0)
    out.append(box(f"back-board-{k}", b, "beech-plywood", "body", 0.7, "plywood", c, (0.010, 0.21, 0.43), (NB, UB, EZ), glued="-v"))
    out.append(box(f"back-pad-{k}", b, "upholstery", "body", 0.36, "upholstery", v_add(c, v_mul(NB, 0.0175)), (0.025, 0.19, 0.40), (NB, UB, EZ), corner=0.008, glued="+v", member=None))
    out.append(box(f"seat-wear-{k}", b, "upholstery", "texture", 0.55, "upholstery", w(0.13, SEAT_H + 0.0004, 0.03 * (-1) ** k), (0.12, 0.0008, 0.26), texture=True))
    out.append(box(f"label-{k}", b, "paper", "texture", 0.95, "plywood", v_add(c, v_add(v_mul(NB, -0.0054), v_mul(EZ, 0.12))), (0.0008, 0.03, 0.06), (NB, UB, EZ), texture=True))
    return out


def chair_100(k):
    """🪑️ Chair k at 1:100: the frame tubes to the floor with their bends and rails, the stretchers with their buffers as two bars, the two boards as 10 mm sheets and the two pads as plain blocks."""
    b, w = f"chair-{k}", chair_w(k)
    out = chair_tubes(k, w, 0.0, False)
    for side, sg in SIDES:
        out.append(ball(f"knee-{k}-{side}", b, *STEEL, w(XF, RAIL_Y, sg * ZL), TUBE, mf=TF))
        out.append(ball(f"bend-{k}-{side}", b, *STEEL, w(XB, RAIL_Y, sg * ZL), TUBE, mf=TF))
        out.append(box(f"stretcher-{k}-{side}", b, *STEEL, w(0.0, 0.405, sg * 0.15), (0.34, 0.030, 0.020), mf=0.2))
    out.append(cyl(f"front-rail-{k}", b, *STEEL, w(XF, RAIL_Y, -ZL), w(XF, RAIL_Y, ZL), TUBE, mf=TF))
    out.append(cyl(f"back-rail-{k}", b, *STEEL, w(XB, RAIL_Y, -ZL), w(XB, RAIL_Y, ZL), TUBE, mf=TF))
    c = w(BACK_C[0], BACK_C[1], 0.0)
    out.append(box(f"seat-board-{k}", b, "beech-plywood", "body", 0.7, "plywood", w(0.0, 0.425, 0.0), (0.42, 0.010, 0.41), glued="+u", sheet=True))
    out.append(box(f"seat-pad-{k}", b, "upholstery", "body", 0.36, "upholstery", w(0.0, 0.45, 0.0), (0.42, 0.040, 0.41), glued="-u"))
    out.append(box(f"back-board-{k}", b, "beech-plywood", "body", 0.7, "plywood", c, (0.010, 0.21, 0.43), (NB, UB, EZ), glued="-v", sheet=True))
    out.append(box(f"back-pad-{k}", b, "upholstery", "body", 0.36, "upholstery", v_add(c, v_mul(NB, 0.0175)), (0.025, 0.21, 0.43), (NB, UB, EZ), glued="+v", member=None))
    return out


def chair_200(k):
    """🪑️ Chair k at 1:200: the six tubes at their true section, the seat with its rails as one 80 mm block that rests on the seat below, the back as one 35 mm block."""
    b, w = f"chair-{k}", chair_w(k)
    out = chair_tubes(k, w, 0.0, True)
    out.append(box(f"seat-{k}", b, "upholstery", "body", 0.36, "upholstery", w(0.0, 0.43, 0.0), (0.42, 0.080, 0.47)))
    out.append(box(f"back-{k}", b, "beech-plywood", "body", 0.5, "plywood", v_add(w(BACK_C[0], BACK_C[1], 0.0), v_mul(NB, 0.0125)), (0.035, 0.21, 0.47), (NB, UB, EZ)))
    return out


def chair_500(k):
    """🪑️ Chair k at 1:500: the six tubes as lines of their true section, the seat as a 75 mm slab and the back widened to a 75 mm slab."""
    b, w = f"chair-{k}", chair_w(k)
    out = chair_tubes(k, w, 0.0, True)
    out.append(box(f"seat-{k}", b, "upholstery", "body", 0.36, "upholstery", w(0.0, 0.4325, 0.0), (0.44, 0.075, 0.47)))
    out.append(box(f"back-{k}", b, "beech-plywood", "body", 0.5, "plywood", v_add(w(BACK_C[0], BACK_C[1], 0.0), v_mul(NB, 0.0275)), (0.075, 0.22, 0.47), (NB, UB, EZ)))
    return out


def stand_legs(i, tip, capsule):
    """🦵️ The three legs of stand i, folded along the tube: 10 mm channel sections from the sleeve to the foot."""
    out = []
    for key, theta in LEGS:
        d = leg_dir(theta)
        p0, p1 = stand_point(i, 2 * STRUT, R0 * d[1], R0 * d[2]), stand_point(i, 2 * STRUT - tip, R0 * d[1], R0 * d[2])
        out.append((caps if capsule else cyl)(f"leg-{i}-{key}", f"leg-{i}-{key}", *NICKEL, p0, p1, 0.005, mf=0.3, slender=True))
    return out


def desk_sheets(i, bent):
    """📄️ The desk plate of stand i as steel sheets: the plate below the hinge, the strip above it, and the corners that were bent back by at least the angle `bent`."""
    d, desk = f"desk-{i}", ("lacquered-steel", "detail", 0.24, "desk")
    out = [box(f"plate-{i}", d, *desk, stand_point(i, 0.40, 0.0205), (0.29, 0.001, 0.48), sheet=True, mf=0.7)]
    left, right = EARS[i]
    z0 = -0.24 if right < bent else -0.04
    z1 = 0.24 if left < bent else 0.04
    out.append(box(f"top-strip-{i}", d, *desk, stand_point(i, 0.565, 0.0205, (z0 + z1) / 2), (0.04, 0.001, z1 - z0), sheet=True, mf=0.7))
    for side, sg, beta in (("l", 1, left), ("r", -1, right)):
        if beta >= bent:
            a = math.radians(beta)
            u, v = (math.cos(a), -math.sin(a), 0.0), (math.sin(a), math.cos(a), 0.0)
            c = v_add(stand_point(i, 0.545, 0.0205, sg * 0.14), v_mul(u, 0.02))
            out.append(box(f"ear-{i}-{side}", d, *desk, c, (0.04, 0.001, 0.20), (u, v, EZ), sheet=True, mf=0.7))
    return out


def booklet(i, **kw):
    """📖️ The part booklet of stand i: an open A4 booklet, 420 by 297 mm, lying on the desk plate."""
    return box(f"booklet-{i}", f"desk-{i}", "paper", "detail", 0.95, "paper", stand_point(i, 0.4055, 0.0225), (0.297, 0.003, 0.42), sheet=True, member=None, **kw)


def stand_50(i):
    """🎼️ Stand i at 1:50: both tubes, end piece, clamp with wing screw, head, sleeve, three legs with struts and foot caps, the desk sheets with their bent corners, the ledge and the booklet."""
    st, inner = f"stand-{i}", f"inner-{i}"
    sp = lambda a, n=0.0, z=0.0: stand_point(i, a, n, z)
    out = [cyl(f"outer-{i}", st, *NICKEL, sp(0.0), sp(0.5), 0.008, mf=0.234)]
    out.append(cyl(f"end-piece-{i}", st, *NICKEL, sp(-0.005), sp(0.02), 0.012, mf=0.4))
    out.append(cyl(f"clamp-{i}", st, *NICKEL, sp(0.47), sp(0.50), 0.012, mf=0.4, member=None))
    out.append(box(f"wing-{i}", st, "black-plastic", "detail", 0.12, "stand-frame", sp(0.485, 0.0, 0.024), (0.012, 0.008, 0.024), member=None))
    out.append(cyl(f"inner-{i}", inner, *NICKEL, sp(0.02), sp(0.52), 0.006, mf=0.306))
    out.append(box(f"head-{i}", inner, *NICKEL, sp(0.54, 0.002), (0.04, 0.036, 0.03), mf=0.4))
    out.append(cyl(f"sleeve-{i}", f"sleeve-{i}", *NICKEL, sp(0.265), sp(0.295), 0.012, mf=0.4))
    out += stand_legs(i, LEG, False)
    for key, theta in LEGS:
        d = leg_dir(theta)
        out.append(cyl(f"foot-{i}-{key}", f"leg-{i}-{key}", "black-plastic", "detail", 0.12, "stand-frame", sp(2 * STRUT - LEG + 0.002, R0 * d[1], R0 * d[2]), sp(2 * STRUT - LEG - 0.012, R0 * d[1], R0 * d[2]), 0.006))
        out.append(cyl(f"strut-{i}-{key}", f"strut-{i}-{key}", "nickel-steel", "detail", 0.72, "stand-frame", sp(0.0, R0 * d[1], R0 * d[2]), sp(STRUT, R0 * d[1], R0 * d[2]), 0.004, mf=0.5))
    out += desk_sheets(i, 1.0)
    out.append(booklet(i))
    out.append(box(f"ledge-{i}", f"ledge-{i}", "lacquered-steel", "detail", 0.24, "desk", sp(0.2725, 0.0245), (0.035, 0.001, 0.48), sheet=True, member=None))
    return out


def stand_100(i):
    """🎼️ Stand i at 1:100: tubes, clamp, head and sleeve, the legs as rounded bars, the desk with only the corners bent by 25 degrees or more, the ledge and the booklet; the struts stay in the structure alone."""
    st = f"stand-{i}"
    sp = lambda a, n=0.0, z=0.0: stand_point(i, a, n, z)
    out = [cyl(f"outer-{i}", st, *NICKEL, sp(0.0), sp(0.5), 0.008, mf=0.234)]
    out.append(cyl(f"clamp-{i}", st, *NICKEL, sp(0.47), sp(0.50), 0.012, mf=0.4, member=None))
    out.append(cyl(f"inner-{i}", f"inner-{i}", *NICKEL, sp(0.02), sp(0.52), 0.006, mf=0.306, slender=True))
    out.append(box(f"head-{i}", f"inner-{i}", *NICKEL, sp(0.54, 0.002), (0.04, 0.036, 0.03), mf=0.4))
    out.append(cyl(f"sleeve-{i}", f"sleeve-{i}", *NICKEL, sp(0.265), sp(0.295), 0.012, mf=0.4))
    out += stand_legs(i, LEG + 0.005, True)
    out += desk_sheets(i, 25.0)
    out.append(booklet(i))
    out.append(box(f"ledge-{i}", f"ledge-{i}", "lacquered-steel", "detail", 0.24, "desk", sp(0.2725, 0.0245), (0.035, 0.001, 0.48), sheet=True, member=None))
    out += struts_only(i)
    return out


def struts_only(i):
    """📐️ The three struts of stand i as members of the structure alone, hidden in their legs while folded."""
    out = []
    for key, theta in LEGS:
        d = leg_dir(theta)
        out.append(cyl(f"strut-{i}-{key}", f"strut-{i}-{key}", "nickel-steel", "detail", 0.72, "stand-frame", stand_point(i, 0.0, R0 * d[1], R0 * d[2]), stand_point(i, STRUT, R0 * d[1], R0 * d[2]), 0.004, slender=True, only="structure"))
    return out


def stand_200(i):
    """🎼️ Stand i at 1:200: the two tubes and the three legs at their true section, the head, the whole desk as one flat sheet with its ledge, and the booklet."""
    sp = lambda a, n=0.0, z=0.0: stand_point(i, a, n, z)
    out = [cyl(f"outer-{i}", f"stand-{i}", *NICKEL, sp(-0.005), sp(0.5), 0.008, mf=0.234, slender=True)]
    out.append(cyl(f"inner-{i}", f"inner-{i}", *NICKEL, sp(0.02), sp(0.52), 0.006, mf=0.306, slender=True))
    out.append(box(f"head-{i}", f"inner-{i}", *NICKEL, sp(0.54, 0.002), (0.04, 0.036, 0.03), mf=0.4))
    out += stand_legs(i, LEG + 0.007, True)
    out.append(box(f"plate-{i}", f"desk-{i}", "lacquered-steel", "detail", 0.24, "desk", sp(0.42, 0.0205), (0.33, 0.001, 0.48), sheet=True, mf=0.7))
    out.append(booklet(i))
    out.append(box(f"ledge-{i}", f"ledge-{i}", "lacquered-steel", "detail", 0.24, "desk", sp(0.2725, 0.0245), (0.035, 0.001, 0.48), sheet=True, member=None))
    out += struts_only(i)
    return out


def stand_500(i):
    """🎼️ Stand i at 1:500: the tube, the inner tube and the legs as lines of their true section and the desk sheet lengthened by its ledge, and the booklet on it."""
    sp = lambda a, n=0.0, z=0.0: stand_point(i, a, n, z)
    keys = [f"strut-{i}-{key}" for key, _ in LEGS] + [f"sleeve-{i}"]
    out = [cyl(f"outer-{i}", f"stand-{i}", *NICKEL, sp(-0.005), sp(0.5), 0.008, mf=0.234, slender=True, members=keys)]
    out.append(cyl(f"inner-{i}", f"inner-{i}", *NICKEL, sp(0.02), sp(0.545), 0.006, mf=0.306, slender=True))
    out += stand_legs(i, LEG + 0.007, True)
    out.append(box(f"desk-{i}", f"desk-{i}", "lacquered-steel", "detail", 0.24, "desk", sp(0.4025, 0.0205), (0.365, 0.001, 0.48), sheet=True, mf=0.7))
    out.append(booklet(i))
    return out


CHAIRS = {50: chair_50, 100: chair_100, 200: chair_200, 500: chair_500}
STANDS = {50: stand_50, 100: stand_100, 200: stand_200, 500: stand_500}


def parts(s):
    """🧰️ All parts of the set at the scale 1:s."""
    return [p for k in (1, 2, 3, 4) for p in CHAIRS[s](k)] + [p for i in (1, 2, 3, 4) for p in STANDS[s](i)]


def bounds(ps):
    """📦️ World bounding box (min, max) of the body parts."""
    pts = [q for p in ps if not p.texture and p.only is None for q in p.points()]
    return tuple(min(q[i] for q in pts) for i in range(3)), tuple(max(q[i] for q in pts) for i in range(3))


build_rig()
FINE = parts(50)
LO, HI = bounds(FINE)


def bone_masses():
    """⚖️ Bone masses from the 1:50 parts (section share times density), with their world centres of mass."""
    acc = {}
    for p in FINE:
        if p.texture:
            continue
        m, c = p.mass()
        e = acc.setdefault(p.bone, [0.0, (0.0, 0.0, 0.0)])
        e[0] += m
        e[1] = v_add(e[1], v_mul(c, m))
    return {b: (m, v_mul(mc, 1 / m)) for b, (m, mc) in acc.items()}


MASSES = bone_masses()
for bone in RIG.bones:
    if bone["id"] in MASSES:
        m, c = MASSES[bone["id"]]
        lc = RIG.local(bone["id"], c)
        bone["mass"] = {"kg": rd(m, 3), "comX": rd(lc[0], 4), "comY": rd(lc[1], 4), "distribution": "point", "source": "authored-estimate", "reference": "catalogue-typical"}
TOTAL_KG = sum(m for m, _ in MASSES.values())
CHAIR_KG = sum(m for b, (m, _) in MASSES.items() if b == "chair-1")
STAND_KG = sum(m for b, (m, _) in MASSES.items() if b.endswith("-1") or "-1-" in b) - CHAIR_KG


def place_of(i):
    """📍️ The forward position of the chair that stand i serves when the set is laid out: the top stand of the pile goes to the bottom chair."""
    return (4 - i) * PLACE


def played_offsets(lower=None):
    """🎻️ The bone offsets of the laid-out set: four chairs one behind the other, each with its stand unfolded 0.68 m ahead of the seat centre."""
    c = math.cos(math.radians(PHI))
    out = {}
    for k in (2, 3, 4):
        ox, oy = chair_origin(k)
        out[f"chair-{k}-lift"] = {"dy": -oy}
        out[f"chair-{k}"] = {"dx": (k - 1) * PLACE - ox}
    for i in (1, 2, 3, 4):
        out[f"stand-{i}-lift"] = {"dy": 0.0 if lower is None else lower[i]}
        out[f"stand-{i}-slide"] = {"dx": place_of(i) + STAND_AHEAD - X_E}
        out[f"stand-{i}"] = {"angleDeg": 90.0}
        out[f"inner-{i}"] = {"dx": EXTEND}
        out[f"desk-{i}"] = {"angleDeg": -TILT}
        out[f"ledge-{i}"] = {"angleDeg": 90.0}
        out[f"sleeve-{i}"] = {"dx": -2 * STRUT * (1 - c)}
        for key, _ in LEGS:
            out[f"leg-{i}-{key}"] = {"angleDeg": PHI}
            out[f"strut-{i}-{key}"] = {"angleDeg": PHI}
    return out


def foot_local(frames, bid):
    """🦶️ The lowest point of the foot cap of a leg in a posed frame, in the coordinates of the leg."""
    down = m_apply_t(frames[bid][0], (0.0, -1.0, 0.0))
    side = v_unit((0.0, down[1], down[2]))
    return (LEG + 0.012, 0.006 * side[1], 0.006 * side[2])


def world_of(frames, bid, local):
    """🌍️ The world point of a bone-local point in posed frames."""
    return v_add(frames[bid][1], m_apply(frames[bid][0], local))


FRAMES_UP = RIG.posed(played_offsets())
LOWER = {i: -min(world_of(FRAMES_UP, f"leg-{i}-{key}", foot_local(FRAMES_UP, f"leg-{i}-{key}"))[1] for key, _ in LEGS) for i in (1, 2, 3, 4)}
PLAYED = played_offsets(LOWER)
FRAMES_PLAYED = RIG.posed(PLAYED)
for i in (1, 2, 3, 4):
    for key, _ in LEGS:
        fl = world_of(FRAMES_PLAYED, f"leg-{i}-{key}", foot_local(FRAMES_PLAYED, f"leg-{i}-{key}"))
        assert abs(fl[1]) < 1e-9, fl
        gap = v_len(v_sub(world_of(FRAMES_PLAYED, f"leg-{i}-{key}", (STRUT, 0.0, 0.0)), world_of(FRAMES_PLAYED, f"strut-{i}-{key}", (STRUT, 0.0, 0.0))))
        assert gap < 1e-9, gap
    assert FRAMES_PLAYED[f"ledge-{i}"][0][0][0] < -0.9 and FRAMES_PLAYED[f"desk-{i}"][0][0][1] < -0.9


def feet():
    """👣️ The sixteen chair feet as (anchor id, chair, chair-local point)."""
    return [(f"foot-{k}-{end}{side}", k, (x, 0.0, sg * ZL)) for k in (1, 2, 3, 4) for end, x in (("f", FOOT_F), ("b", FOOT_B)) for side, sg in SIDES]


def anchors():
    """📍️ Chair feet, seats, the two grips under the bottom seat and the feet of the stands."""
    out = []
    for aid, k, (x, y, z) in feet():
        lc = RIG.local(f"chair-{k}", chair_w(k)(x, y, z))
        out.append({"id": aid, "bone": f"chair-{k}", "x": rd(lc[0]), "y": rd(lc[1]), "z": rd(lc[2]), "kind": "contact", "title": t(f"Glide of chair {k} on the floor ({'front' if '-f' in aid else 'back'}, {'left' if aid.endswith('l') else 'right'})", f"Gleiter von Stuhl {k} auf dem Boden ({'vorn' if '-f' in aid else 'hinten'}, {'links' if aid.endswith('l') else 'rechts'})"), "support": "contact", "footprintLengthM": 0.026, "footprintWidthM": 0.026, "frictionCoefficient": 0.4})
    for k in (1, 2, 3, 4):
        lc = RIG.local(f"chair-{k}", chair_w(k)(0.0, SEAT_H, 0.0))
        out.append({"id": f"seat-{k}", "bone": f"chair-{k}", "x": rd(lc[0]), "y": rd(lc[1]), "kind": "load", "title": t(f"Sitter on the seat of chair {k}", f"Sitzende Person auf dem Sitz von Stuhl {k}")})
    for aid, x, kind, en, de in (("grip-front", XF, "pin", "Hands under the front rail of the bottom chair", "Hände unter der vorderen Zarge des untersten Stuhls"), ("grip-back", XB, "roller", "Hands under the back rail of the bottom chair", "Hände unter der hinteren Zarge des untersten Stuhls")):
        lc = RIG.local("chair-1", (x, RAIL_Y - TUBE, 0.0))
        out.append({"id": aid, "bone": "chair-1", "x": rd(lc[0]), "y": rd(lc[1]), "kind": "support", "title": t(en, de), "support": kind})
    for i in (1, 2, 3, 4):
        for key, _ in LEGS:
            lc = foot_local(FRAMES_PLAYED, f"leg-{i}-{key}")
            out.append({"id": f"stand-foot-{i}-{key}", "bone": f"leg-{i}-{key}", "x": rd(lc[0]), "y": rd(lc[1]), "z": rd(lc[2]), "kind": "contact", "title": t(f"Foot cap {key.upper()} of stand {i} on the floor", f"Fußkappe {key.upper()} von Pult {i} auf dem Boden"), "support": "contact", "footprintLengthM": 0.012, "footprintWidthM": 0.012, "frictionCoefficient": 0.6})
    return out


def marker(sid, bone, world, r, member, part):
    """🔘️ A joint or mass marker of the structure list at a world point."""
    return {"id": sid, "kind": "ellipsoid", "bone": bone, "material": "nickel-steel", "role": "detail", "tone": 0.5, "radii": [rd(r)] * 3, "transform": {"translation": [rd(c) for c in RIG.local(bone, world)]}, "member": member, "part": part}


def structure_extra(s):
    """🏗️ Joints and masses of the structure list at 1:s: the desk hinge of every stand, at 1:50 the leg hinges, and one mass per chair and per stand."""
    r = FEATURE[s] / 2 + 0.0005
    out = []
    for i in (1, 2, 3, 4):
        out.append(marker(f"joint-desk-{i}", f"inner-{i}", stand_point(i, 0.545, 0.012 if s < 500 else 0.0), max(r, 0.008), f"desk-{i}", "joint"))
        if s == 50:
            for key, theta in LEGS:
                d = leg_dir(theta)
                out.append(marker(f"joint-leg-{i}-{key}", f"sleeve-{i}", stand_point(i, 2 * STRUT, R0 * d[1], R0 * d[2]), 0.005, f"leg-{i}-{key}", "joint"))
        out.append(marker(f"mass-stand-{i}", f"stand-{i}", stand_point(i, 0.33, 0.0), r, f"stand-{i}", "mass"))
    for k in (1, 2, 3, 4):
        out.append(marker(f"mass-chair-{k}", f"chair-{k}", MASSES[f"chair-{k}"][1], r, f"chair-{k}", "mass"))
    return out


PENS = {50: {"body": 0.35, "detail": 0.2, "texture": 0.13, "glazing": None, "ground": 0.7}, 100: {"body": 0.25, "detail": 0.13, "texture": None, "glazing": None, "ground": 0.35}, 200: {"body": 0.18, "detail": 0.13, "texture": None, "glazing": None, "ground": 0.25}, 500: {"body": 0.13, "detail": None, "texture": None, "glazing": None, "ground": 0.18}}
RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}


def seams(s):
    """🪡️ The piping seam round every seat pad, drawn at 1:50 as a line in the side and the front elevation."""
    out = {"elevation": [], "front": [], "plan": []}
    if s != 50:
        return out
    for k in (1, 2, 3, 4):
        b, w = f"chair-{k}", chair_w(k)
        line = [RIG.local(b, w(-0.205, 0.452, 0.0))[:2], RIG.local(b, w(0.205, 0.452, 0.0))[:2]]
        base = {"id": f"seam-{k}", "bone": b, "role": "detail", "filled": False, "tone": 0.15, "region": "upholstery", "kind": "poly", "points": [[rd(a), rd(c)] for a, c in line], "closed": False}
        out["elevation"].append((0.2051, base))
        out["front"].append(((k - 1) * SHIFT + 0.2101, {**base, "points": [[-0.2, rd(w(0, 0.452, 0)[1])], [0.2, rd(w(0, 0.452, 0)[1])]]}))
    return out


def representation(s, ps):
    """🗺️ The authored representation of 1:s: every part as a filled outline in its painting order, plus the seams."""
    geo = {"elevation": [], "front": [], "plan": []}
    lines = seams(s)
    drawn = [p for p in ps if p.only is None and not (p.texture and PENS[s]["texture"] is None)]
    for view in geo:
        keyed = sorted([(p.depth()[view], n, p) for n, p in enumerate(drawn)] + [(key, 10000 + n, sh) for n, (key, sh) in enumerate(lines[view])], key=lambda e: (e[0], e[1]))
        for n, (_, _, item) in enumerate(keyed):
            z = rd(1.0 + n * 0.01, 4)
            sh = item.shape(view, z, "body" if s == 500 else item.role) if isinstance(item, Part) else {**item, "z": z}
            if s > 50 and sh["filled"] and (PENS[s][sh["role"]] or 0) < 0.2:
                sh["penMm"] = 0.2
            geo[view].append(sh)
    return {"status": "authored", "denominator": s, "validRange": {"minDenominator": RANGES[s][0], "maxDenominator": RANGES[s][1]}, "pens": PENS[s], "hatches": [], "geometry": geo, "decisions": REP_DECISIONS[s]}


def volume(s, ps):
    """🧊️ The authored volume of 1:s: body solids, the thermal surfaces by region and the structure of members, joints and masses."""
    body = [p.solid() for p in ps if p.only is None]
    thermal = [{"id": f"th-{p.id}", "of": p.id, "region": p.region, **({"sectionFaces": [p.glued]} if p.glued else {})} for p in ps if p.thermal]
    structure = []
    for p in ps:
        if not p.member:
            continue
        entry = {"id": f"st-{p.id}", "of": p.id} if p.only is None else {**p.solid(), "id": f"st-{p.id}"}
        entry.update({"member": p.member, "part": "member"})
        if p.members:
            entry["members"] = p.members
        structure.append(entry)
    return {"status": "authored", "denominator": s, "body": body, "thermal": thermal, "structure": structure + structure_extra(s), "decisions": VOL_DECISIONS[s]}


TITLE = t("Used Music Stands and Orchestra Chairs", "Gebrauchte Notenpulte und Orchesterstühle")
SUMMARY = t(
    "A stack of four second-hand orchestra chairs (20 mm steel tube, plywood and worn upholstery) with four folded steel music stands laid across the top seat, their desk plates bent at the corners and a part booklet still under each ledge, as the depot of a music school keeps them; laid out, the chairs stand one behind the other and each stand is unfolded in front of its chair with the booklet open on the desk.",
    "Ein Stapel aus vier gebrauchten Orchesterstühlen (20-mm-Stahlrohr, Sperrholz und abgewetztes Polster) mit vier zusammengeklappten Stahl-Notenpulten quer auf dem obersten Sitz, die Pultplatten an den Ecken verbogen und unter jeder Klappleiste noch ein Stimmheft, wie sie das Lager einer Musikschule aufbewahrt; aufgestellt stehen die Stühle hintereinander und vor jedem Stuhl ein aufgeklapptes Pult mit dem offenen Heft auf der Platte.",
)
REFERENCES = [
    {"id": "retail-orchestra-chair", "citation": "Retailer listing of a stackable four-legged orchestra chair with upholstered seat and back, seen on 2026-12-23 only through its search summary, page not opened: https://www.thomann.co.uk/km_13430_orchestra_chair.htm (seat height 480 mm, weight 6 kg, stacking bars); together with the search summary of the maker's data sheets of the same chair family (seat 420 by 420 mm at 470 mm and 440 by 440 mm at 490 mm, four-legged tubular steel frame). Used as orientation for seat height, seat size and chair mass (modelled 470 mm and 5.44 kg); the type is modelled without maker, name or logo."},
    {"id": "retail-orchestra-stand", "citation": "Retailer listing of a folding steel orchestra music stand, seen on 2026-12-23 only through its search summary, page not opened: https://www.thomannmusic.com/thomann_orchestra_stand_premium.htm (desk 470 by 345 by 50 mm, height range 640 to 1140 mm, weight 2.8 kg, folded length 610 mm). Used as orientation for desk size and height range; folded length and mass deviate (modelled 0.66 m and 2.16 kg); the type is modelled without maker, name or logo."},
    {"id": "catalogue-typical", "citation": "Authored compilation of recalled catalogue-typical data of school and orchestra seating and folding music stands (no maker, not looked up in this session): 20 by 1.5 mm frame tube, 10 mm beech plywood boards, 40 mm seat and 25 mm back upholstery, stack pitch 80 mm up and 40 mm ahead; stand tubes of 16 and 12 mm, three 340 mm legs with 140 mm struts on a sliding sleeve, 1 mm perforated desk sheet with a 35 mm folding ledge. Every value taken from it is an authored estimate."},
    {"id": "din-33402-2", "citation": "DIN 33402-2 Ergonomie - Körpermaße des Menschen - Teil 2: Werte (recalled, not opened in this session: popliteal height and eye height of the seated adult, used for the seat height and the height of the desk; share of the body weight carried by a seat)."},
    {"id": "iso-216", "citation": "ISO 216 Writing paper and certain classes of printed matter - Trimmed sizes - A and B series (recalled: A4 is 210 by 297 mm, the open part booklet 420 by 297 mm)."},
    {"id": "incropera-2018", "citation": "Incropera, F. P., DeWitt, D. P., Bergman, T. L., Lavine, A. S. (2018). Fundamentals of Heat and Mass Transfer, 8th ed., Wiley (recalled property tables: steel, wood, paper, polymers, foam and fabric; emissivities of painted, plated and oxidised metal)."},
]
NOTES = t(
    "Music stands and chairs are no instruments and have no Hornbostel-Sachs class; they are the equipment a used-instrument dealer or the depot of a music school offers with the instruments. The chair is the stackable four-legged orchestra type: two front legs, two back legs that run on as back uprights, two cross rails and two stretchers of 20 by 1.5 mm steel tube under a 10 mm beech plywood board with a 40 mm pad, seat 420 by 410 mm at 0.47 m, back board 430 by 210 mm with a 25 mm pad, 0.85 m high, about 5.5 kg. The legs stand outside the seat, so the next chair stacks 80 mm higher and 40 mm further ahead on four buffers. The stand is the folding steel type with a plate desk: a 16 mm outer and a 12 mm inner tube, three 340 mm legs hinged to a sliding sleeve and held by 140 mm struts from the tube end, a 480 by 330 mm desk sheet hinged at the head with a 35 mm folding ledge, about 2.4 kg, 0.66 m long when folded. Traces of use are geometry where the scale can show them: the top corners of the desk plates bent back by 4 to 30 degrees, each one differently, the booklet left under the folded ledge; worn fabric at the front of the seats and inventory labels on the back boards are texture at 1:50. Dimensions and masses follow the two retailer listings cited and recalled catalogue-typical data; nothing is measured.",
    "Notenpulte und Stühle sind keine Instrumente und haben keine Hornbostel-Sachs-Klasse; sie sind die Ausstattung, die ein Gebrauchtinstrumentenhandel oder das Lager einer Musikschule mit den Instrumenten anbietet. Der Stuhl ist der stapelbare vierbeinige Orchesterstuhl: zwei Vorderbeine, zwei Hinterbeine, die als Lehnenholme weiterlaufen, zwei Querzargen und zwei Längsstreben aus Stahlrohr 20 x 1,5 mm unter einer 10-mm-Buchensperrholzplatte mit 40-mm-Polster, Sitz 420 x 410 mm in 0,47 m Höhe, Lehnenbrett 430 x 210 mm mit 25-mm-Polster, 0,85 m hoch, etwa 5,5 kg. Die Beine stehen außerhalb des Sitzes, daher stapelt der nächste Stuhl 80 mm höher und 40 mm weiter vorn auf vier Puffern. Das Pult ist das klappbare Stahlpult mit Plattenauflage: 16-mm-Außen- und 12-mm-Innenrohr, drei 340-mm-Beine an einer Schiebemuffe, gehalten von 140-mm-Streben vom Rohrende, eine am Kopf angelenkte Pultplatte 480 x 330 mm mit 35-mm-Klappleiste, etwa 2,4 kg, gefaltet 0,66 m lang. Gebrauchsspuren sind Geometrie, wo der Maßstab sie zeigen kann: die oberen Ecken der Pultplatten um 4 bis 30 Grad nach hinten verbogen, jede anders, das Heft noch unter der eingeklappten Leiste; abgewetzter Stoff an der Sitzvorderkante und Inventaretiketten auf den Lehnenbrettern sind Textur bei 1:50. Maße und Massen folgen den beiden zitierten Händlerangaben und erinnerten katalogtypischen Daten; nichts ist gemessen.",
)
ASSUMPTIONS_THERMAL = [
    t("Chairs and stands draw no power: the element is rated passive with 0 W (stated on the chair frames). The depot is unheated at 18 degC with still air and no sun; every surface follows the room by radiation and natural convection.", "Stühle und Pulte nehmen keine Leistung auf: das Element ist passiv mit 0 W bemessen (an den Stuhlgestellen angegeben). Das Lager ist unbeheizt bei 18 °C, mit ruhender Luft und ohne Sonne; jede Oberfläche folgt dem Raum über Strahlung und freie Konvektion."),
    t("Aged surfaces differ from new ones (authored estimates): the dulled nickel plating of the stands radiates with about 0.25 instead of 0.1 when bright, the chipped black enamel of the chair frames stays near 0.9, the worn wool fabric near 0.9.", "Gealterte Oberflächen unterscheiden sich von neuen (Schätzwerte): die matte Vernickelung der Pulte strahlt mit etwa 0,25 statt 0,1 im Neuzustand, der abgeplatzte schwarze Lack der Stuhlgestelle bleibt bei etwa 0,9, der abgewetzte Wollstoff bei etwa 0,9."),
    t("Laid out, a sitter covers a little over half of each seat and back pad at about 34 degC skin and clothing temperature (contact share 0.55); the sitters are no part of the asset and there is no emitter.", "Aufgestellt bedeckt eine sitzende Person gut die Hälfte jedes Sitz- und Lehnenpolsters bei etwa 34 °C Haut- und Kleidungstemperatur (Kontaktanteil 0,55); die Sitzenden gehören nicht zum Asset, und es gibt keinen Emitter."),
]
ASSUMPTIONS_STRUCT = [
    t("Stored, the bottom chair stands on its four glides (friction 0.4) and carries the three chairs above through their buffers on its seat pad and the pile of stands on the top seat; carried, two people hold the stack under the front and the back rail of the bottom chair; laid out, every chair stands on its four glides and every stand on its three foot caps. Quasi-static, gravity 9.81 m/s2.", "Gelagert steht der unterste Stuhl auf seinen vier Gleitern (Reibung 0,4) und trägt die drei Stühle darüber über deren Puffer auf seinem Sitzpolster sowie den Pultstoß auf dem obersten Sitz; getragen halten zwei Personen den Stapel unter der vorderen und der hinteren Zarge des untersten Stuhls; aufgestellt steht jeder Stuhl auf seinen vier Gleitern und jedes Pult auf seinen drei Fußkappen. Quasistatisch, Erdbeschleunigung 9,81 m/s2."),
    t("Laid out, each seat carries a sitter with 552 N (75 % of 75 kg; the feet carry the rest). The stands carry only themselves and their booklet. Masses are the sections of the 1:50 parts times the density of their material, tubes and castings with their wall share. The structure lists hold the load path alone: frame tubes, seat boards, seat pads and buffers through which the stack bears, back boards, stand tubes, heads, sleeves, legs, struts and desk sheets; back pads, plugs, clamps, ledges and booklets carry nothing and are left out.", "Aufgestellt trägt jeder Sitz eine sitzende Person mit 552 N (75 % von 75 kg; den Rest tragen die Füße). Die Pulte tragen nur sich selbst und ihr Heft. Die Massen sind die Querschnitte der Teile von 1:50 mal der Dichte ihres Werkstoffs, Rohre und Gussteile mit ihrem Wandanteil. Die Strukturlisten enthalten allein den Lastpfad: Gestellrohre, Sitzbretter, Sitzpolster und Puffer, über die der Stapel trägt, Lehnenbretter, Pultrohre, Köpfe, Muffen, Beine, Streben und Pultbleche; Lehnenpolster, Stopfen, Klemmen, Leisten und Hefte tragen nichts und fehlen dort."),
    t("Each leg of a stand, its strut and the sleeve form an isosceles linkage (140 mm from sleeve hinge to strut pin, 140 mm strut): leg and strut open by the same angle and the sleeve sinks by 280 mm times one minus the cosine of that angle, here 58 degrees and 132 mm.", "Jedes Pultbein, seine Strebe und die Muffe bilden ein gleichschenkliges Getriebe (140 mm vom Muffengelenk zum Strebenbolzen, 140 mm Strebe): Bein und Strebe öffnen um denselben Winkel, und die Muffe sinkt um 280 mm mal eins minus Kosinus dieses Winkels, hier 58 Grad und 132 mm."),
]


def rep(silhouette, retained, merged, omitted, thin, styles):
    """🗺️ The eight decisions of one representation."""
    return {"silhouette": silhouette, "retained": retained, "merged": merged, "omitted": omitted, "thinElements": thin,
            "hatching": t("None: steel, plywood, fabric and paper read by tone.", "Keine: Stahl, Sperrholz, Stoff und Papier lesen sich über den Ton."), "styles": styles,
            "overlays": t("Six regions: chair frames, plywood boards, upholstery, stand frames, desk plates and paper; every shape names its region.", "Sechs Regionen: Stuhlgestelle, Sperrholzbretter, Polster, Pultgestelle, Pultplatten und Papier; jede Form nennt ihre Region.")}


STYLES = t("One drawing for all views: every part is the outline of its solid in the plane of its bone, swept across in front and plan, so the three views stay one body in every pose.", "Eine Zeichnung für alle Ansichten: jedes Teil ist der Umriss seines Körpers in der Ebene seines Knochens, in Vorderansicht und Grundriss quer ausgezogen, sodass die drei Ansichten in jeder Pose ein Körper bleiben.")
REP_DECISIONS = {
    50: rep(
        t("The stack at 1:50: four chairs nested 80 mm up and 40 mm ahead, the raked back uprights fanning out behind, and the pile of four folded stands on the top seat, overhanging its front edge by 0.23 m.", "Der Stapel bei 1:50: vier Stühle, je 80 mm höher und 40 mm weiter vorn ineinandergestellt, die geneigten Lehnenholme hinten aufgefächert, und der Stoß aus vier gefalteten Pulten auf dem obersten Sitz, 0,23 m über dessen Vorderkante hinaus."),
        t("Every tube with its bends, glides, plugs and buffers, boards and pads apart, the stands with clamp, wing screw, head, sleeve, legs, foot caps, the desk sheets with each bent corner, ledge and booklet; the piping seam of the seat pads as a line, worn fabric and inventory labels as texture.", "Jedes Rohr mit Biegungen, Gleitern, Stopfen und Puffern, Bretter und Polster getrennt, die Pulte mit Klemme, Flügelschraube, Kopf, Muffe, Beinen, Fußkappen, die Pultbleche mit jeder verbogenen Ecke, Leiste und Heft; der Keder der Sitzpolster als Linie, abgewetzter Stoff und Inventaretiketten als Textur."),
        t("The struts lie inside the channel of their legs while folded and share their outline.", "Die Streben liegen gefaltet im Profil ihrer Beine und teilen deren Umriss."),
        t("Screws, rivets, the perforation of the desk sheets and the print of the booklets.", "Schrauben, Niete, die Lochung der Pultbleche und der Druck der Hefte."),
        t("Desk sheets and ledges (1 mm) and booklets (3 mm) are drawn at their true thickness with the 0.2 mm detail pen, the chairs with a 0.35 mm body pen so that the stack stays open; legs of 10 mm and struts of 8 mm are filled strips.", "Pultbleche und Leisten (1 mm) und Hefte (3 mm) sind in wahrer Dicke mit dem 0,2-mm-Detailstift gezeichnet, die Stühle mit einem 0,35-mm-Körperstift, damit der Stapel offen bleibt; Beine von 10 mm und Streben von 8 mm sind gefüllte Streifen."),
        STYLES),
    100: rep(
        t("The same stack at 1:100, redrawn for 15 mm: frame tubes down to the floor, board and pad of seat and back as plain blocks, the pile of stands as tubes, desk sheets and booklets.", "Derselbe Stapel bei 1:100, für 15 mm neu gezeichnet: Gestellrohre bis zum Boden, Brett und Polster von Sitz und Lehne als schlichte Blöcke, der Pultstoß als Rohre, Pultbleche und Hefte."),
        t("Tubes, bends and rails of the chairs, the clamp, head and sleeve of the stands, their legs as rounded bars, and of the bent corners only those turned by 25 degrees or more (stand 2 right, stand 4 left).", "Rohre, Biegungen und Zargen der Stühle, Klemme, Kopf und Muffe der Pulte, ihre Beine als gerundete Stäbe und von den verbogenen Ecken nur die um 25 Grad und mehr gedrehten (Pult 2 rechts, Pult 4 links)."),
        t("The pads lose their rounded edges and the back pad is as large as its board; stretcher and buffers are one 30 mm bar; the flatter bent corners lie in the plane of the desk.", "Die Polster verlieren ihre gerundeten Kanten, und das Lehnenpolster ist so groß wie sein Brett; Längsstrebe und Puffer sind ein 30-mm-Stab; die flacher verbogenen Ecken liegen in der Plattenebene."),
        t("Glides, plugs, wing screws, end pieces, foot caps, the struts, seams and all texture.", "Gleiter, Stopfen, Flügelschrauben, Endstücke, Fußkappen, die Streben, Nähte und alle Textur."),
        t("Sheets and booklets keep their true thickness and are drawn with a 0.2 mm pen; inner tubes (12 mm) and legs (10 mm) keep their true section as filled strips with a 0.2 mm pen.", "Bleche und Hefte behalten ihre wahre Dicke und sind mit einem 0,2-mm-Stift gezeichnet; Innenrohre (12 mm) und Beine (10 mm) behalten ihren wahren Querschnitt als gefüllte Streifen mit 0,2-mm-Stift."),
        STYLES),
    200: rep(
        t("The stack at 1:200, redrawn for 30 mm: four seat blocks lying on each other, four backs, the legs and uprights as lines, the pile of stands as four desk sheets over their tubes.", "Der Stapel bei 1:200, für 30 mm neu gezeichnet: vier aufeinanderliegende Sitzblöcke, vier Lehnen, Beine und Holme als Linien, der Pultstoß als vier Pultbleche über ihren Rohren."),
        t("Six frame tubes per chair, seat block and back; per stand the two tubes, the head, three legs, the desk sheet with ledge and the booklet.", "Sechs Gestellrohre je Stuhl, Sitzblock und Lehne; je Pult die zwei Rohre, der Kopf, drei Beine, das Pultblech mit Leiste und das Heft."),
        t("Rails, stretchers, buffers, board and pad are one 80 mm seat block as wide as the frame; the desk is one flat sheet, all bent corners straightened.", "Zargen, Längsstreben, Puffer, Brett und Polster sind ein 80-mm-Sitzblock in Gestellbreite; das Pult ist ein ebenes Blech, alle verbogenen Ecken geglättet."),
        t("Bends, clamps, sleeves, struts and everything smaller.", "Biegungen, Klemmen, Muffen, Streben und alles Kleinere."),
        t("Tubes of 20, 16 and 12 mm and legs of 10 mm keep their true section and are drawn as filled strips with a 0.2 mm pen (40 mm at this scale); sheets and booklets likewise.", "Rohre von 20, 16 und 12 mm und Beine von 10 mm behalten ihren wahren Querschnitt und sind als gefüllte Streifen mit 0,2-mm-Stift gezeichnet (40 mm in diesem Maßstab); Bleche und Hefte ebenso."),
        STYLES),
    500: rep(
        t("The stack at 1:500 is 1.7 by 2.2 mm on paper: four seat slabs, four back slabs and the fan of legs and uprights give the stepped outline of stacked chairs, the pile of stands a dark bar across the top that overhangs ahead.", "Der Stapel ist bei 1:500 auf dem Papier 1,7 x 2,2 mm groß: vier Sitzplatten, vier Lehnenplatten und der Fächer aus Beinen und Holmen geben den gestuften Umriss gestapelter Stühle, der Pultstoß einen dunklen Balken quer obenauf, der nach vorn übersteht."),
        t("Per chair a seat slab, a back slab and six tubes; per stand its tube, inner tube, three legs, the desk sheet and the booklet.", "Je Stuhl eine Sitzplatte, eine Lehnenplatte und sechs Rohre; je Pult sein Rohr, Innenrohr, drei Beine, das Pultblech und das Heft."),
        t("The seat is a slab 75 mm thick and 20 mm longer than the pad, the back is widened from 35 to 75 mm and from 210 to 220 mm; the ledge is unfolded into the plane of the desk sheet, which is 35 mm longer for it; the head and the sleeve are part of the tube.", "Der Sitz ist eine 75 mm dicke Platte, 20 mm länger als das Polster, die Lehne ist von 35 auf 75 mm und von 210 auf 220 mm verbreitert; die Leiste ist in die Ebene des Pultblechs geklappt, das dafür 35 mm länger ist; Kopf und Muffe gehören zum Rohr."),
        t("Everything below 75 mm except the tubes and sheets that carry the outline.", "Alles unter 75 mm außer den Rohren und Blechen, die den Umriss tragen."),
        t("Every tube, leg and sheet is drawn as a filled strip of its true section with a 0.2 mm pen, which widens it to 100 mm at this scale: the widening that keeps chairs and stands printable.", "Jedes Rohr, Bein und Blech ist als gefüllter Streifen in wahrem Querschnitt mit 0,2-mm-Stift gezeichnet, der es in diesem Maßstab auf 100 mm verbreitert: die Verbreiterung, die Stühle und Pulte druckbar hält."),
        STYLES),
}
VOL_DECISIONS = {
    50: [t("1:50 (feature 7.5 mm) models the set as built: per chair six raked 20 mm tubes with balls at their bends, two cross rails, two stretchers with four 10 mm buffers that rest on the pad below, four glides, two plugs, a 10 mm seat board with a 40 mm pad and a 10 mm back board with a 25 mm pad; per stand the 16 mm outer tube with end piece, clamp and wing screw, the 12 mm inner tube with the head, the sleeve, three 10 mm legs with foot caps and 8 mm struts, the 1 mm desk as plate, top strip and two corners bent back by their own angle, the 1 mm ledge folded over the 3 mm booklet. Each folded stand rests with its head on the plate and with two legs on the ledge of the stand below (pitch 37 mm).", "1:50 (Merkmal 7,5 mm) modelliert den Satz wie gebaut: je Stuhl sechs geneigte 20-mm-Rohre mit Kugeln an den Biegungen, zwei Querzargen, zwei Längsstreben mit vier 10-mm-Puffern, die auf dem Polster darunter aufliegen, vier Gleiter, zwei Stopfen, ein 10-mm-Sitzbrett mit 40-mm-Polster und ein 10-mm-Lehnenbrett mit 25-mm-Polster; je Pult das 16-mm-Außenrohr mit Endstück, Klemme und Flügelschraube, das 12-mm-Innenrohr mit Kopf, die Muffe, drei 10-mm-Beine mit Fußkappen und 8-mm-Streben, das 1-mm-Pult als Platte, oberer Streifen und zwei um ihren eigenen Winkel nach hinten verbogene Ecken, die 1-mm-Leiste über das 3-mm-Heft geklappt. Jedes gefaltete Pult ruht mit dem Kopf auf der Platte und mit zwei Beinen auf der Leiste des Pults darunter (Abstand 37 mm).")],
    100: [t("1:100 (feature 15 mm) is its own model: the tubes run to the floor without glides, the 10 mm boards stay as declared sheets under plain pad blocks, the back pad as large as its board, each stretcher with its buffers one 30 by 20 mm bar that rests on the pad below. The stands keep clamp, head and sleeve; legs are rounded bars, declared slender like the inner tubes; of the bent corners only the two of 25 and 30 degrees remain; the struts are members of the structure list only.", "1:100 (Merkmal 15 mm) ist ein eigenes Modell: die Rohre laufen ohne Gleiter bis zum Boden, die 10-mm-Bretter bleiben als deklarierte Platten unter schlichten Polsterblöcken, das Lehnenpolster so groß wie sein Brett, jede Längsstrebe mit ihren Puffern ein Stab 30 x 20 mm, der auf dem Polster darunter aufliegt. Die Pulte behalten Klemme, Kopf und Muffe; die Beine sind gerundete Stäbe, wie die Innenrohre als schlank deklariert; von den verbogenen Ecken bleiben nur die zwei mit 25 und 30 Grad; die Streben sind nur Stäbe der Strukturliste.")],
    200: [t("1:200 (feature 30 mm): each chair is six slender tubes at their true 20 mm section, an 80 mm seat block (rails, stretchers, buffers, board and pad) as wide as the frame that lies on the block below, and a 35 mm back. Each stand is its two tubes and three legs at true section (slender), the head, one flat desk sheet, the ledge and the booklet (sheets).", "1:200 (Merkmal 30 mm): jeder Stuhl ist sechs schlanke Rohre im wahren 20-mm-Querschnitt, ein 80-mm-Sitzblock (Zargen, Längsstreben, Puffer, Brett und Polster) in Gestellbreite, der auf dem Block darunter liegt, und eine 35-mm-Lehne. Jedes Pult ist seine zwei Rohre und drei Beine im wahren Querschnitt (schlank), der Kopf, ein ebenes Pultblech, die Leiste und das Heft (Bleche).")],
    500: [t("1:500 (feature 75 mm) is minimal: per chair a 75 mm seat slab, a back slab widened to 75 mm and six slender tubes at their true section; per stand the tube, the inner tube run up to the hinge, three legs, one desk sheet lengthened by the ledge and the booklet on it; struts and sleeve are spanned by the member solid of the tube.", "1:500 (Merkmal 75 mm) ist minimal: je Stuhl eine 75-mm-Sitzplatte, eine auf 75 mm verbreiterte Lehnenplatte und sechs schlanke Rohre im wahren Querschnitt; je Pult das Rohr, das bis zum Gelenk geführte Innenrohr, drei Beine, ein um die Leiste verlängertes Pultblech und das Heft darauf; Streben und Muffe überspannt der Stabkörper des Rohrs.")],
}
MATERIALS = [
    {"id": "painted-steel", "title": t("Steel tube 20 x 1.5 mm, black enamel, chipped", "Stahlrohr 20 x 1,5 mm, schwarz lackiert, abgeplatzt"), "emissivity": 0.9, "solarAbsorptivity": 0.9, "densityKgM3": 7850, "conductivityWmK": 50, "specificHeatJKgK": 470, "elasticModulusPa": 2.1e11, "strengthPa": 2.35e8, "source": "authored-estimate", "reference": "incropera-2018"},
    {"id": "beech-plywood", "title": t("Beech plywood 10 mm, lacquer worn at the edges", "Buchensperrholz 10 mm, Lack an den Kanten abgenutzt"), "emissivity": 0.9, "solarAbsorptivity": 0.6, "densityKgM3": 700, "conductivityWmK": 0.17, "specificHeatJKgK": 1600, "elasticModulusPa": 1.0e10, "strengthPa": 4.0e7, "source": "authored-estimate", "reference": "incropera-2018"},
    {"id": "upholstery", "title": t("Wool-blend fabric over polyurethane foam, worn", "Wollmischgewebe über Polyurethanschaum, abgewetzt"), "emissivity": 0.9, "solarAbsorptivity": 0.8, "densityKgM3": 80, "conductivityWmK": 0.04, "specificHeatJKgK": 1500, "source": "authored-estimate", "reference": "incropera-2018"},
    {"id": "black-plastic", "title": t("Black polyethylene and rubber", "Schwarzes Polyethylen und Gummi"), "emissivity": 0.92, "solarAbsorptivity": 0.9, "densityKgM3": 950, "conductivityWmK": 0.4, "specificHeatJKgK": 1900, "source": "authored-estimate", "reference": "incropera-2018"},
    {"id": "nickel-steel", "title": t("Nickel-plated steel, dulled", "Vernickelter Stahl, matt geworden"), "emissivity": 0.25, "solarAbsorptivity": 0.4, "densityKgM3": 7850, "conductivityWmK": 50, "specificHeatJKgK": 470, "elasticModulusPa": 2.1e11, "strengthPa": 2.35e8, "source": "authored-estimate", "reference": "incropera-2018"},
    {"id": "lacquered-steel", "title": t("Perforated sheet steel 1 mm, black lacquer, scratched", "Stahllochblech 1 mm, schwarz lackiert, zerkratzt"), "emissivity": 0.88, "solarAbsorptivity": 0.9, "densityKgM3": 7850, "conductivityWmK": 50, "specificHeatJKgK": 470, "elasticModulusPa": 2.1e11, "strengthPa": 2.35e8, "source": "authored-estimate", "reference": "incropera-2018"},
    {"id": "paper", "title": t("Printed paper, yellowed", "Bedrucktes Papier, vergilbt"), "emissivity": 0.92, "solarAbsorptivity": 0.35, "densityKgM3": 800, "conductivityWmK": 0.18, "specificHeatJKgK": 1340, "source": "authored-estimate", "reference": "incropera-2018"},
]
REGIONS = [
    ("chair-frame", "Chair frames with glides and buffers", "Stuhlgestelle mit Gleitern und Puffern", "painted-steel", 0.02, "cylinder", "metal", 0.0015, "Enamelled steel tube, wall 1.5 mm.", "Lackiertes Stahlrohr, Wand 1,5 mm."),
    ("plywood", "Seat and back boards", "Sitz- und Lehnenbretter", "beech-plywood", 0.42, "horizontal-plate-down", "timber", 0.010, "Beech plywood 10 mm.", "Buchensperrholz 10 mm."),
    ("upholstery", "Seat and back pads", "Sitz- und Lehnenpolster", "upholstery", 0.42, "horizontal-plate-up", "insulation", 0.040, "Fabric over 40 mm foam.", "Stoff über 40 mm Schaum."),
    ("stand-frame", "Stand tubes, legs, heads and sleeves", "Pultrohre, Beine, Köpfe und Muffen", "nickel-steel", 0.016, "cylinder", "metal", 0.001, "Nickel-plated steel tube, wall 1 mm.", "Vernickeltes Stahlrohr, Wand 1 mm."),
    ("desk", "Desk plates and ledges", "Pultplatten und Leisten", "lacquered-steel", 0.33, "vertical-plate", "metal", 0.001, "Lacquered sheet steel 1 mm.", "Lackiertes Stahlblech 1 mm."),
    ("paper", "Part booklets", "Stimmhefte", "paper", 0.3, "vertical-plate", "polymer", 0.003, "Sixteen leaves of printed paper, 3 mm.", "Sechzehn Blatt bedrucktes Papier, 3 mm."),
]
AREAS = {"plywood": 1.168, "upholstery": 1.291, "stand-frame": 0.249}


def thermal_model():
    """🌡️ The passive thermal model of the depot: six regions with material data, no emitters, 0 W stated on the chair frames."""
    areas = {}
    for p in FINE:
        if p.thermal:
            areas[p.region] = areas.get(p.region, 0.0) + p.area()
    regions = []
    for rid, en, de, mat, length, geom, kind, thick, layer_en, layer_de in REGIONS:
        m = next(x for x in MATERIALS if x["id"] == mat)
        cap = rd(m["densityKgM3"] * m["specificHeatJKgK"] * thick, 1)
        reg = {"id": rid, "title": t(en, de), "kind": "surface", "model": "passive", "material": mat, "areaM2": rd(AREAS.get(rid, areas[rid]), 4), "characteristicLengthM": length, "geometry": geom, "skyViewFactor": 0.5,
               "layers": [{"id": f"{rid}-skin", "title": t(layer_en, layer_de), "kind": kind, "material": mat, "resistanceM2KW": rd(thick / m["conductivityWmK"], 6), "heatCapacityJM2K": cap, "source": "authored-estimate", "reference": "incropera-2018"}],
               "heatCapacityJM2K": cap, "source": "authored-estimate", "reference": "incropera-2018"}
        if rid == "chair-frame":
            reg.update({"ratedPowerW": 0, "ratedPowerBasis": "passive"})
        regions.append(reg)
    return {"environment": {"airTempC": 18, "meanRadiantTempC": 18, "relativeHumidity": 0.5, "windMS": 0.1, "windDirectionDeg": 0, "solarWM2": 0, "diffuseFraction": 0, "pressurePa": 101325}, "passengers": [], "operating": [], "regions": regions, "emitters": [], "assumptions": ASSUMPTIONS_THERMAL}


def binding(state):
    """🌬️ The region binding of a pose: stacked surfaces shade each other, hands warm the rails when carried, sitters cover the pads when laid out."""
    out, hand, sat = state == "played", state == "carried", state == "played"
    return {"regions": {
        "chair-frame": {"exposedFraction": 1.0 if out else 0.9, "sunlitFraction": 0, "contact": {"fraction": 0.02, "tempC": 33 if hand else 18}},
        "plywood": {"exposedFraction": 0.9 if out else 0.6, "sunlitFraction": 0},
        "upholstery": {"exposedFraction": 0.45 if out else 0.6, "sunlitFraction": 0, **({"contact": {"fraction": 0.55, "tempC": 34}} if sat else {})},
        "stand-frame": {"exposedFraction": 1.0 if out else 0.6, "sunlitFraction": 0},
        "desk": {"exposedFraction": 0.6 if out else 0.5, "sunlitFraction": 0},
        "paper": {"exposedFraction": 0.5 if out else 0.3, "sunlitFraction": 0},
    }, "emitters": {}}


CHAIR_1 = [aid for aid, k, _ in feet() if k == 1]
ALL_FEET = [aid for aid, _, _ in feet()] + [f"stand-foot-{i}-{key}" for i in (1, 2, 3, 4) for key, _ in LEGS]


def poses():
    """🧍️ Stored (default), carried by two people and laid out for playing."""
    sitters = [{"id": f"sitter-{k}", "kind": "occupant", "title": t(f"Sitter on chair {k} (75 % of 75 kg)", f"Sitzende Person auf Stuhl {k} (75 % von 75 kg)"), "anchor": f"seat-{k}", "fxN": 0, "fyN": -551.6, "source": "authored-estimate", "reference": "din-33402-2"} for k in (1, 2, 3, 4)]
    return [
        {"id": "stored", "title": t("Stored", "Gelagert"), "description": t("The four chairs are stacked on the bottom chair, each 80 mm higher and 40 mm further ahead; the four folded stands lie across the top seat, feet towards the back, each with its booklet under the folded ledge.", "Die vier Stühle sind auf dem untersten gestapelt, je 80 mm höher und 40 mm weiter vorn; die vier gefalteten Pulte liegen quer auf dem obersten Sitz, die Füße zur Lehne, jedes mit seinem Heft unter der eingeklappten Leiste."), "bones": {}, "ground": "authored", "contacts": CHAIR_1, "thermal": binding("stored"), "loads": []},
        {"id": "carried", "title": t("Carried", "Getragen"), "description": t("Two people lift the whole stack 0.12 m off the floor by the front and the back rail of the bottom chair and carry it 0.6 m ahead, the pile of stands riding on the top seat.", "Zwei Personen heben den ganzen Stapel an der vorderen und der hinteren Zarge des untersten Stuhls 0,12 m vom Boden und tragen ihn 0,6 m nach vorn, der Pultstoß fährt auf dem obersten Sitz mit."), "bones": {}, "root": {"x": 0.6, "y": 0.12}, "ground": "authored", "contacts": ["grip-front", "grip-back"], "thermal": binding("carried"), "loads": []},
        {"id": "played", "title": t("Laid out for playing", "Zum Spielen aufgestellt"), "description": t("The chairs stand one behind the other 1.25 m apart like the desks of a section; 0.68 m ahead of each seat centre a stand is unfolded: legs spread by 58 degrees, the inner tube drawn out by 0.38 m, the desk tilted back by 15 degrees with its lower edge 0.69 m above the floor, the ledge folded out and the booklet open on it.", "Die Stühle stehen im Abstand von 1,25 m hintereinander wie die Pulte einer Stimmgruppe; 0,68 m vor jeder Sitzmitte ist ein Pult aufgeklappt: die Beine um 58 Grad gespreizt, das Innenrohr um 0,38 m ausgezogen, die Platte um 15 Grad zurückgeneigt mit der Unterkante 0,69 m über dem Boden, die Leiste ausgeklappt und das Heft offen darauf."), "bones": {b: {k: rd(v, 6) for k, v in o.items()} for b, o in PLAYED.items()}, "ground": "authored", "contacts": ALL_FEET, "thermal": binding("played"), "loads": sitters},
    ]


def unfold_keys():
    """🎬️ The keys of unfolding the top stand: lift it off the pile, carry it ahead and turn it upright, spread the legs, set it down, draw out the tube, tilt the desk and fold out the ledge."""
    i = 4
    travel = PLAYED[f"stand-{i}-slide"]["dx"]

    def state(lift, moved, phi, inner, desk):
        """🧷️ The offsets of the stand in one key."""
        c = math.cos(math.radians(phi))
        out = {f"stand-{i}-lift": {"dy": rd(lift, 6)}, f"stand-{i}-slide": {"dx": rd(travel * moved, 6)}, f"stand-{i}": {"angleDeg": 90.0 * moved}, f"sleeve-{i}": {"dx": rd(-2 * STRUT * (1 - c), 6)}, f"inner-{i}": {"dx": inner}, f"desk-{i}": {"angleDeg": -TILT * desk}, f"ledge-{i}": {"angleDeg": 90.0 * desk}}
        for key, _ in LEGS:
            out[f"leg-{i}-{key}"] = {"angleDeg": phi}
            out[f"strut-{i}-{key}"] = {"angleDeg": phi}
        return out

    down = LOWER[i]
    rows = [(0.0, state(0, 0, 0, 0, 0)), (0.8, state(0.12, 0, 0, 0, 0)), (2.0, state(0.12, 1, 0, 0, 0))]
    rows += [(2.0 + 0.3 * n, state(0.12, 1, PHI * n / 4, 0, 0)) for n in (1, 2, 3, 4)]
    rows += [(4.0, state(down, 1, PHI, 0, 0)), (5.0, state(down, 1, PHI, EXTEND, 0)), (5.8, state(down, 1, PHI, EXTEND, 1)), (6.5, state(down, 1, PHI, EXTEND, 1))]
    eases = {3.2: "out", 4.0: "linear"}
    return [{"t": tt, "pose": "stored", "ease": eases.get(rd(tt, 6), "smooth"), "bones": bones} for tt, bones in rows]


def clips():
    """🎞️ Carrying the stack away, and unfolding the top stand in front of the stack."""
    stand_feet = [f"stand-foot-4-{key}" for key, _ in LEGS]
    return [
        {"id": "carry", "title": t("Carrying the stack", "Den Stapel tragen"), "description": t("Two people take hold under the rails of the bottom chair, lift the stack with the stands on top and carry it 0.6 m ahead.", "Zwei Personen greifen unter die Zargen des untersten Stuhls, heben den Stapel mit den Pulten obenauf an und tragen ihn 0,6 m nach vorn."), "durationS": 3.0, "fps": 25, "loop": False, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "stored", "ease": "linear"}, {"t": 0.8, "pose": "stored", "ease": "smooth"}, {"t": 2.2, "pose": "carried", "ease": "linear"}, {"t": 3.0, "pose": "carried", "ease": "linear"}],
         "contacts": [{"anchor": a, "fromS": 0, "toS": 0.85} for a in CHAIR_1] + [{"anchor": a, "fromS": 0.6, "toS": 3.0} for a in ("grip-front", "grip-back")],
         "phases": [{"id": "grip", "fromS": 0, "toS": 0.8, "title": t("Taking hold", "Zugreifen")}, {"id": "lift", "fromS": 0.8, "toS": 2.2, "title": t("Lifting and carrying", "Anheben und Tragen")}, {"id": "hold", "fromS": 2.2, "toS": 3.0, "title": t("Holding", "Halten")}],
         "events": [{"t": 0.6, "kind": "contact-on", "title": t("Hands take hold", "Hände greifen zu"), "target": "grip-front"}, {"t": 0.85, "kind": "contact-off", "title": t("Glides leave the floor", "Gleiter verlassen den Boden"), "target": CHAIR_1[0]}], "tracks": []},
        {"id": "unfold", "title": t("Unfolding a stand", "Ein Pult aufklappen"), "description": t("The top stand is lifted off the pile, carried ahead of the stack and turned upright; the sleeve is pushed down so that legs and struts spread, the stand is set on the floor, the inner tube drawn out, the desk tilted back and the ledge folded out under the booklet.", "Das oberste Pult wird vom Stoß gehoben, vor den Stapel getragen und aufgerichtet; die Muffe wird nach unten geschoben, sodass Beine und Streben spreizen, das Pult wird auf den Boden gestellt, das Innenrohr ausgezogen, die Platte zurückgeneigt und die Leiste unter dem Heft ausgeklappt."), "durationS": 6.5, "fps": 25, "loop": False, "rootMotion": "none",
         "keys": unfold_keys(),
         "contacts": [{"anchor": a, "fromS": 0, "toS": 6.5} for a in CHAIR_1] + [{"anchor": a, "fromS": 4.0, "toS": 6.5} for a in stand_feet],
         "phases": [{"id": "take", "fromS": 0, "toS": 2.0, "title": t("Taking the stand off the pile and turning it upright", "Pult vom Stoß nehmen und aufrichten")}, {"id": "legs", "fromS": 2.0, "toS": 4.0, "title": t("Spreading the legs and setting it down", "Beine spreizen und abstellen")}, {"id": "desk", "fromS": 4.0, "toS": 6.5, "title": t("Drawing out the tube and opening the desk", "Rohr ausziehen und Pult öffnen")}],
         "events": [{"t": 4.0, "kind": "contact-on", "title": t("Foot caps touch the floor", "Fußkappen berühren den Boden"), "target": stand_feet[0]}], "tracks": []},
    ]


TAGS = [("used", "used", "gebraucht"), ("instrument", "instrument", "Instrument"), ("music", "music", "Musik"), ("second-hand", "second-hand", "Second-Hand"), ("stage", "stage", "Bühne"), ("orchestra", "orchestra", "Orchester"), ("chair", "chair", "Stuhl"), ("seating", "seating", "Sitzmöbel"), ("music-stand", "music stand", "Notenpult"), ("sheet-music", "sheet music", "Noten"), ("stack", "stack", "Stapel"), ("stacked", "stacked", "gestapelt"), ("stackable", "stackable", "stapelbar"), ("folding", "folding", "klappbar"), ("tripod", "tripod", "Stativ"), ("steel-tube", "steel tube", "Stahlrohr"), ("sheet-steel", "sheet steel", "Stahlblech"), ("plywood", "plywood", "Sperrholz"), ("upholstery", "upholstery", "Polster"), ("school", "school", "Schule")]


def document():
    """📄️ The whole asset document."""
    reps, vols = {}, {}
    for s in SCALES:
        ps = parts(s)
        reps[str(s)] = representation(s, ps)
        vols[str(s)] = volume(s, ps)
    return {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": {
        "id": "used-music-stands-and-chairs", "category": "objects", "title": TITLE, "summary": SUMMARY,
        "tags": [{"id": tid, "title": t(en, de)} for tid, en, de in TAGS],
        "provenance": {"author": "Semio staffage content (used and reclaimed completion)", "method": "handcrafted", "created": "2026-12-23", "references": REFERENCES, "notes": NOTES},
        "dimensions": {"heightM": rd(HI[1] - LO[1], 3), "widthM": rd(HI[0] - LO[0], 3), "depthM": rd(HI[2] - LO[2], 3), "massKg": rd(TOTAL_KG, 2)},
        "materials": MATERIALS, "rig": {"kind": "mechanical", "root": "set", "bones": RIG.bones}, "volumes": vols, "anchors": anchors(), "representations": reps, "symbols": [],
        "poses": poses(), "clips": clips(), "thermal": thermal_model(),
        "structure": {"gravityMS2": 9.80665, "dynamics": "quasi-static", "supports": [], "assumptions": ASSUMPTIONS_STRUCT, "clinical": False},
        "presentation": {"defaultPose": "stored", "defaultClip": "unfold", "defaultScale": 50},
        "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"], "completion": "authored"}}


if __name__ == "__main__":
    doc = document()
    with open(OUT, "w", encoding="utf-8") as fh:
        json.dump(doc, fh, ensure_ascii=False, separators=(",", ":"))
    print(f"[DEBUG] wrote {OUT}: dims {doc['asset']['dimensions']}, bounds {LO} {HI}")
    print(f"[DEBUG] chair {CHAIR_KG:.2f} kg, stand {STAND_KG:.2f} kg, lower {LOWER}")
    for s in SCALES:
        v = doc["asset"]["volumes"][str(s)]
        print(f"[DEBUG] 1:{s} body {len(v['body'])} thermal {len(v['thermal'])} structure {len(v['structure'])}")
