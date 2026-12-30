"""🛖️ Authoritative generator of the used park pavilion (octagonal timber gazebo) asset document.

Every number of the asset is stated here by hand and written to `🔣️.json` next to this file:
`python3 author-used-park-pavilion.py` (re-run after every change; it prints masses, extents and counts).
`python3 author-used-park-pavilion.py --probe` writes every region with 1000 m2 so that the validator reports the measured outer areas.

@see ../../brief.md — the brief of the used and reclaimed completion
@see ../../../../../../🌙️11/☀️22/USED-PARK-OBJECTS-STAFFAGE-COLLECTION/brief.md — the content brief of the used park objects
@see ../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/README.md — the staffage contract
"""
import heapq
import json
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
T225 = math.tan(math.radians(22.5))
C225 = math.cos(math.radians(22.5))
PITCH = 35.0
TANP = math.tan(math.radians(PITCH))
COSP = math.cos(math.radians(PITCH))
A_SLAB = 2.20
SLAB_TOP = 0.10
A_POST = 1.93
R_POST = A_POST / C225
POST = 0.14
POST_FOOT = 0.15
PLATE_Y = 2.30
BEAM_TOP = 2.48
A_EAVE = 2.45
Y_EAVE = 2.377
Y_APEX = Y_EAVE + A_EAVE * TANP
SHINGLE_V = 0.030 / COSP
BOARD_V = 0.024 / COSP
RAFTER_V = 0.160 / COSP
HIP_V = 0.200
SEAT_TOP = 0.55
G = 9.80665
SIDES = list(range(8))
BENCHES = list(range(1, 8))
FEATURE = {"50": 0.0075, "100": 0.015, "200": 0.03, "500": 0.075}
DENSITY = {"larch-weathered": 590.0, "larch-sheltered": 590.0, "larch-worn": 590.0, "shingle-weathered": 590.0, "shingle-fresh": 590.0, "moss": 250.0, "zinc-weathered": 7140.0, "steel-galvanised": 7850.0, "concrete-weathered": 2300.0}
TONE = {"larch-weathered": 0.56, "larch-sheltered": 0.48, "larch-worn": 0.64, "shingle-weathered": 0.42, "shingle-fresh": 0.72, "moss": 0.3, "zinc-weathered": 0.5, "steel-galvanised": 0.46, "concrete-weathered": 0.78}
REGION = {"larch-weathered": "timber-frame", "larch-sheltered": "roof-underside", "larch-worn": "seat-boards", "shingle-weathered": "roof-shingles", "shingle-fresh": "fresh-shingles", "moss": "roof-moss", "zinc-weathered": "metal-fittings", "steel-galvanised": "metal-fittings", "concrete-weathered": "plinth"}
AREAS = {"roof-shingles": 50.622, "fresh-shingles": 1.154, "roof-moss": 3.779, "roof-underside": 63.573, "timber-frame": 38.06, "seat-boards": 9.606, "metal-fittings": 1.275, "plinth": 33.535}


def with_source_statement(provenance):
    """🪶️ The provenance with the statement in its notes that the cited documents were not opened."""
    notes = provenance.get("notes")
    if notes and "general knowledge" in notes["en"]:
        return provenance
    return {**provenance, "notes": {language: f"{notes[language]} {sentence}" if notes else sentence for language, sentence in (("en", "Standards and literature are cited from general knowledge; the documents were not opened for this model."), ("de", "Normen und Literatur sind aus allgemeiner Kenntnis zitiert; die Dokumente wurden für dieses Modell nicht geöffnet."))}}


def t(en, de):
    """🗣️ A bilingual text, English first."""
    return {"en": en, "de": de}


def r5(v):
    """✂️ Rounds a metre value to 0.01 mm."""
    return round(v + 0.0, 5)


def az(deg, a, s, y):
    """🧭️ World point at apothem a along the azimuth (from +x towards +z), tangential offset s and height y."""
    c, sn = math.cos(math.radians(deg)), math.sin(math.radians(deg))
    return (a * c - s * sn, y, a * sn + s * c)


def ys(a):
    """🏔️ Height of the shingle surface at apothem a of a roof side."""
    return Y_EAVE + (A_EAVE - a) * TANP


def yh(r):
    """⛰️ Height of the shingle surface on a hip line at radius r."""
    return Y_EAVE + (A_EAVE - r * C225) * TANP


def volume(verts, tris):
    """🧮️ Signed volume of a closed triangle mesh."""
    v = 0.0
    for i, j, k in tris:
        a, b, c = verts[i], verts[j], verts[k]
        v += a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0])
    return v / 6.0


def outward(verts, tris):
    """🔄️ The mesh with outward triangles."""
    return (verts, tris) if volume(verts, tris) > 0 else (verts, [(a, c, b) for a, b, c in tris])


def prism(ring_a, ring_b):
    """🧱️ The convex prism between two corresponding planar rings."""
    n = len(ring_a)
    tris = [(0, i + 1, i) for i in range(1, n - 1)] + [(n, n + i, n + i + 1) for i in range(1, n - 1)]
    for i in range(n):
        j = (i + 1) % n
        tris += [(i, j, n + j), (i, n + j, n + i)]
    return outward(list(ring_a) + list(ring_b), tris)


def band(k, a0, a1, y0, y1, gap=0.0, lo=None, hi=None):
    """📏️ A bar along side k between two apothems, its ends on the corner bisectors set back by gap, or cut square at lo / hi."""
    def ring(y):
        return [az(45 * k, a, s, y) for a, s in [(a0, -(a0 * T225 - gap / C225) if lo is None else lo), (a1, -(a1 * T225 - gap / C225) if lo is None else lo), (a1, a1 * T225 - gap / C225 if hi is None else hi), (a0, a0 * T225 - gap / C225 if hi is None else hi)]]
    return prism(ring(y0), ring(y1))


def block(k, a0, a1, s0, s1, y0, y1):
    """⬛️ A rectangular block on side k."""
    def ring(y):
        return [az(45 * k, a0, s0, y), az(45 * k, a1, s0, y), az(45 * k, a1, s1, y), az(45 * k, a0, s1, y)]
    return prism(ring(y0), ring(y1))


def radial(deg, profile, s0, s1):
    """📐️ A profile of the vertical plane through the axis at an azimuth, given as (radius, height), swept tangentially."""
    return prism([az(deg, a, s0, y) for a, y in profile], [az(deg, a, s1, y) for a, y in profile])


def inplane(k, profile, a0, a1):
    """🪚️ A profile of the vertical plane of side k, given as (tangential, height), swept radially."""
    return prism([az(45 * k, a0, s, y) for s, y in profile], [az(45 * k, a1, s, y) for s, y in profile])


def roofslab(k, outline, d0, d1):
    """🏠️ A slab on roof side k over a plan outline (apothem, tangential) between two vertical offsets from the shingle surface."""
    return prism([az(45 * k, a, s, ys(a) + d0) for a, s in outline], [az(45 * k, a, s, ys(a) + d1) for a, s in outline])


def post(j, half, y0, y1):
    """🪵️ A square post on corner j, its faces square to the corner bisector."""
    def ring(y):
        return [az(22.5 + 45 * j, R_POST + da, ds, y) for da, ds in [(-half, -half), (half, -half), (half, half), (-half, half)]]
    return prism(ring(y0), ring(y1))


def octa(apothem, y0, y1):
    """🛑️ An octagonal prism about the axis."""
    return prism([az(22.5 + 45 * j, apothem / C225, 0, y0) for j in SIDES], [az(22.5 + 45 * j, apothem / C225, 0, y1) for j in SIDES])


def turned(y0, profile, n=16):
    """🏺️ The mesh of a turned part about the vertical axis: profile (height above y0, radius), closed through the axis."""
    verts, rings = [], []
    for h, r in profile:
        if r <= 0:
            rings.append([len(verts)])
            verts.append((0.0, y0 + h, 0.0))
        else:
            rings.append(list(range(len(verts), len(verts) + n)))
            verts += [(r * math.cos(2 * math.pi * i / n), y0 + h, r * math.sin(2 * math.pi * i / n)) for i in range(n)]
    for end in (0, -1):
        if len(rings[end]) > 1:
            cap = [len(verts)]
            verts.append((0.0, y0 + profile[end][0], 0.0))
            rings.insert(0, cap) if end == 0 else rings.append(cap)
    tris = []
    for a, b in zip(rings, rings[1:]):
        for i in range(n):
            j = (i + 1) % n
            if len(a) == 1:
                tris.append((a[0], b[i], b[j]))
            elif len(b) == 1:
                tris.append((a[i], b[0], a[j]))
            else:
                tris += [(a[i], b[i], b[j]), (a[i], b[j], a[j])]
    return outward(verts, tris)


class Bone:
    """🦴️ A rig bone under an unrotated parent, with its world rest frame."""

    def __init__(self, bid, parent, title, origin, angle=0, length=0.0, joint=None, section=None):
        self.id, self.parent, self.title, self.o, self.angle, self.length = bid, parent, title, origin, angle, length
        self.joint, self.section, self.mass = joint or {"type": "fixed"}, section, None
        c, s = math.cos(math.radians(angle)), math.sin(math.radians(angle))
        self.u, self.v, self.w = (c, s, 0.0), (-s, c, 0.0), (0.0, 0.0, 1.0)

    def local(self, p):
        """🔁️ A world point in this bone's (u, v, w)."""
        d = [p[i] - self.o[i] for i in range(3)]
        return tuple(sum(d[i] * axis[i] for i in range(3)) for axis in (self.u, self.v, self.w))

    def turn(self, d):
        """↪️ A world direction in this bone's (u, v, w)."""
        return tuple(sum(d[i] * axis[i] for i in range(3)) for axis in (self.u, self.v, self.w))

    def json(self):
        """🧾️ The schema form of the bone."""
        out = {"id": self.id, "parent": self.parent, "title": self.title, "x": r5(self.o[0]), "y": r5(self.o[1])}
        if abs(self.o[2]) > 1e-9:
            out["z"] = r5(self.o[2])
        out.update({"angleDeg": self.angle, "lengthM": r5(self.length), "joint": self.joint})
        if self.mass:
            out["mass"] = self.mass
        if self.section:
            out["section"] = self.section
        return out


BONES = {}


def bone(*args, **kw):
    """➕️ Adds a bone."""
    b = Bone(*args, **kw)
    BONES[b.id] = b
    return b


def build_rig():
    """🦴️ The rig: ground, plinth, eight posts, eight plate beams, eight roof sides, king post, lifting finial, seven benches with their rails and baluster rows."""
    bone("ground", None, t("Ground reference", "Bodenbezug"), (0.0, 0.0, 0.0))
    bone("slab", "ground", t("Octagonal concrete plinth", "Achteckige Betonplatte"), (0.0, 0.0, 0.0))
    for j in SIDES:
        bone(f"post-{j}", "slab", t(f"Post {j + 1} with its galvanised shoe", f"Pfosten {j + 1} mit verzinktem Pfostenschuh"), az(22.5 + 45 * j, R_POST, 0, POST_FOOT), angle=90, length=PLATE_Y - POST_FOOT,
             section={"areaM2": r5(POST ** 2), "secondMomentM4": round(POST ** 4 / 12, 9), "extremeFibreM": POST / 2, "material": "larch-weathered", "title": t("Larch post 140 x 140 mm, C24", "Lärchenpfosten 140 x 140 mm, C24")})
    for k in SIDES:
        bone(f"beam-{k}", "slab", t(f"Wall plate of side {k + 1} with its two knee braces", f"Rähm der Seite {k + 1} mit seinen zwei Kopfbändern"), az(45 * k, A_POST, 0, 2.39))
    for k in SIDES:
        bone(f"roof-{k}", "slab", t(f"Roof side {k + 1}: rafters, boarding, shingles and hip", f"Dachseite {k + 1}: Sparren, Schalung, Schindeln und Grat"), az(45 * k, 1.6, 0, ys(1.6)))
    bone("king", "slab", t("King post under the apex", "Kaiserstiel unter der Spitze"), (0.0, 3.3, 0.0), angle=90, length=0.65,
         section={"areaM2": r5(8 * 0.11 ** 2 * T225), "secondMomentM4": round(0.05474 * 0.22 ** 4, 9), "extremeFibreM": r5(0.11 / C225), "material": "larch-sheltered", "title": t("Octagonal larch king post 220 mm across flats", "Achteckiger Kaiserstiel aus Lärche, Schlüsselweite 220 mm")})
    bone("finial", "slab", t("Zinc apex cap with turned finial, lifts off", "Zinkhaube mit gedrechselter Spitze, abnehmbar"), (0.0, Y_APEX, 0.0), joint={"type": "prismatic", "axisDeg": 90, "minM": 0.0, "maxM": 0.6})
    for k in BENCHES:
        bone(f"bench-{k}", "slab", t(f"Bench of side {k + 1}", f"Bank der Seite {k + 1}"), az(45 * k, 1.6, 0, SEAT_TOP))
        bone(f"rail-{k}", "slab", t(f"Back rails of side {k + 1}", f"Brüstungsriegel der Seite {k + 1}"), az(45 * k, A_POST, 0, 1.04))
        bone(f"balusters-{k}", "slab", t(f"Baluster row of side {k + 1}", f"Stabreihe der Seite {k + 1}"), az(45 * k, A_POST, 0, 0.69))


class Part:
    """🧩️ One physical part of one scale: a mesh in world coordinates on a bone, with what the drawings and the three lists say about it."""

    def __init__(self, pid, bone_id, material, mesh, role="body", st="member", flags=None, rep=None, hatch=None, top=False, revolve=None, lists=("body", "thermal", "structure"), region=None, tone=None, kg=None):
        self.id, self.bone, self.material, self.role, self.st, self.kg = pid, bone_id, material, role, st, kg
        self.verts, self.tris = mesh
        self.flags, self.rep, self.hatch, self.top, self.revolve, self.lists = flags or {}, rep, hatch or {}, top, revolve, lists
        self.region = region or REGION[material]
        self.tone = TONE[material] if tone is None else tone

    def copies(self):
        """👯️ The vertex lists of every copy of a repeat."""
        if not self.rep:
            return [self.verts]
        n, step = self.rep
        return [[(p[0] + i * step[0], p[1] + i * step[1], p[2] + i * step[2]) for p in self.verts] for i in range(n)]

    def volume(self):
        """⚖️ The volume of all copies."""
        return volume(self.verts, self.tris) * (self.rep[0] if self.rep else 1)

    def centre(self):
        """🎯️ The mean point of all copies."""
        pts = [p for c in self.copies() for p in c]
        return tuple(sum(p[i] for p in pts) / len(pts) for i in range(3))

    def solid(self):
        """🧊️ The body solid in the frame of its bone."""
        b = BONES[self.bone]
        out = {"id": self.id, "bone": self.bone, "material": self.material, "role": self.role, "tone": self.tone}
        if self.revolve:
            y0, profile = self.revolve
            out.update({"kind": "revolve", "profile": [[r5(h), r5(r)] for h, r in profile], "axis": [r5(c) for c in b.turn((0.0, 1.0, 0.0))], "origin": [r5(c) for c in b.local((0.0, y0, 0.0))]})
        else:
            out.update({"kind": "polyhedron", "vertices": [[r5(c) for c in b.local(p)] for p in self.verts], "triangles": [list(tri) for tri in self.tris]})
        out.update(self.flags)
        if self.rep:
            out["repeat"] = {"count": self.rep[0], "translation": [r5(c) for c in b.turn(self.rep[1])]}
        return out


COURSES = {"elevation": "courses", "front": "courses"}


def course(k):
    """🪶️ The hatches of the shingle courses of roof side k in the three views."""
    return {"elevation": "courses", "front": "courses", "plan": f"courses-{(90 + 45 * k) % 180}"}


def roof_triangle(a_eave):
    """🔺️ The plan outline of a whole roof side down to an eave apothem."""
    return [(0.0, 0.0), (a_eave, -a_eave * T225), (a_eave, a_eave * T225)]


def hip_profile(r0, r1, top, bottom):
    """📉️ The side profile of a bar along a hip between two radii and two vertical offsets from the hip line."""
    return [(r1, yh(r1) + top), (r0, yh(r0) + top), (r0, yh(r0) + bottom), (r1, yh(r1) + bottom)]


def rafter_profile(a0, a1, top, bottom):
    """📈️ The side profile of a bar along the fall line of a roof side."""
    return [(a1, ys(a1) + top), (a0, ys(a0) + top), (a0, ys(a0) + bottom), (a1, ys(a1) + bottom)]


def brace(k, sign, s_post, s_beam, y_low, half, a0, a1):
    """🪜️ A knee brace of side k from the post up to the wall plate at 45 degrees."""
    d = half * math.sqrt(2.0)
    return inplane(k, [(sign * s_post, y_low - d), (sign * s_post, y_low + d), (sign * (s_beam + d), PLATE_Y), (sign * (s_beam - d), PLATE_Y)], a0, a1)


MOSS_50 = {2: [(2.42, 0.5), (2.42, 0.95), (2.1, 0.75)], 3: [(2.42, -0.2), (2.42, 0.8), (2.0, 0.6), (1.8, 0.2)], 4: [(2.4, -0.6), (2.4, 0.5), (1.9, 0.35), (1.6, 0.0), (1.85, -0.45)], 5: [(2.42, -0.85), (2.42, 0.1), (1.95, -0.1), (1.75, -0.5)]}
PATCH = [(1.3, -0.35), (2.0, -0.35), (2.0, 0.3), (1.3, 0.3)]
PATCH_SIDE = 7


def model_50():
    """🔬️ The 1:50 model, part by part for a smallest feature of 7.5 mm."""
    parts = [Part("slab", "slab", "concrete-weathered", octa(A_SLAB, 0.0, SLAB_TOP))]
    for j in SIDES:
        parts.append(Part(f"shoe-plate-{j}", f"post-{j}", "steel-galvanised", post(j, 0.08, SLAB_TOP, 0.11), role="detail", st="joint"))
        parts.append(Part(f"shoe-stem-{j}", f"post-{j}", "steel-galvanised", post(j, 0.03, 0.11, POST_FOOT), role="detail", st="joint"))
        parts.append(Part(f"post-{j}", f"post-{j}", "larch-weathered", post(j, POST / 2, POST_FOOT, PLATE_Y)))
    for k in SIDES:
        parts.append(Part(f"beam-{k}", f"beam-{k}", "larch-weathered", band(k, 1.86, 2.00, PLATE_Y, BEAM_TOP)))
        parts.append(Part(f"brace-{k}-a", f"beam-{k}", "larch-weathered", brace(k, -1, 0.74, 0.14, 1.70, 0.05, 1.89, 1.97)))
        parts.append(Part(f"brace-{k}-b", f"beam-{k}", "larch-weathered", brace(k, 1, 0.74, 0.14, 1.70, 0.05, 1.89, 1.97)))
    parts.append(Part("king", "king", "larch-sheltered", octa(0.11, 3.30, 3.95)))
    parts.append(Part("king-pendant", "king", "larch-sheltered", turned(3.14, [(0.0, 0.0), (0.03, 0.045), (0.07, 0.06), (0.11, 0.045), (0.13, 0.03), (0.16, 0.08)]), role="detail", st=None, revolve=(3.14, [(0.0, 0.0), (0.03, 0.045), (0.07, 0.06), (0.11, 0.045), (0.13, 0.03), (0.16, 0.08)])))
    for k in SIDES:
        top = -(SHINGLE_V + BOARD_V)
        parts.append(Part(f"rafter-{k}", f"roof-{k}", "larch-sheltered", radial(45 * k, rafter_profile(0.10, 2.42, top, top - RAFTER_V), -0.04, 0.04)))
        parts.append(Part(f"hip-{k}", f"roof-{k}", "larch-sheltered", radial(22.5 + 45 * k, hip_profile(0.108, 2.619, top, top - HIP_V), -0.04, 0.04)))
        parts.append(Part(f"boarding-{k}", f"roof-{k}", "larch-sheltered", roofslab(k, roof_triangle(2.42), top, -SHINGLE_V), st=None))
        parts.append(Part(f"shingles-{k}", f"roof-{k}", "shingle-weathered", roofslab(k, roof_triangle(A_EAVE), -SHINGLE_V, 0.0), st=None, hatch=course(k), top=True))
        parts.append(Part(f"hip-cap-{k}", f"roof-{k}", "shingle-weathered", radial(22.5 + 45 * k, hip_profile(0.33, 2.62, 0.025, -0.02), -0.075, 0.075), st=None, top=True, tone=0.38))
    for k, outline in MOSS_50.items():
        parts.append(Part(f"moss-{k}", f"roof-{k}", "moss", roofslab(k, outline, -0.005, 0.02), role="detail", st=None, hatch={"elevation": "moss", "front": "moss", "plan": "moss"}, top=True))
    parts.append(Part("fresh-patch", f"roof-{PATCH_SIDE}", "shingle-fresh", roofslab(PATCH_SIDE, PATCH, -0.004, 0.012), role="detail", st=None, hatch=course(PATCH_SIDE), top=True))
    cap = [(0.0, 0.32), (0.274, 0.0)]
    parts.append(Part("apex-cap", "finial", "zinc-weathered", turned(Y_APEX - 0.194, cap), st=None, top=True, revolve=(Y_APEX - 0.194, cap), kg=2.2))
    spike = [(0.03, 0.06), (0.10, 0.045), (0.14, 0.03), (0.18, 0.07), (0.24, 0.09), (0.30, 0.07), (0.34, 0.03), (0.41, 0.0)]
    parts.append(Part("finial", "finial", "larch-weathered", turned(Y_APEX, spike), st=None, top=True, revolve=(Y_APEX, spike)))
    for k in BENCHES:
        lo = -0.68 if k == 1 else None
        hi = 0.68 if k == 7 else None
        for i, (a0, a1) in enumerate([(1.40, 1.525), (1.54, 1.665), (1.68, 1.805)]):
            parts.append(Part(f"seat-{k}-{i + 1}", f"bench-{k}", "larch-worn", band(k, a0, a1, 0.505, SEAT_TOP, gap=0.012, lo=lo, hi=hi), st=None))
        for tag, s in (("a", -0.42), ("b", 0.42)):
            parts.append(Part(f"bearer-{k}-{tag}", f"bench-{k}", "larch-weathered", block(k, 1.40, 1.87, s - 0.03, s + 0.03, 0.405, 0.505)))
            parts.append(Part(f"leg-{k}-{tag}", f"bench-{k}", "larch-weathered", block(k, 1.42, 1.50, s - 0.04, s + 0.04, SLAB_TOP, 0.405)))
        parts.append(Part(f"ledger-{k}", f"bench-{k}", "larch-weathered", band(k, 1.86, 1.92, 0.405, 0.505, gap=0.06)))
        parts.append(Part(f"rail-low-{k}", f"rail-{k}", "larch-weathered", band(k, 1.905, 1.955, 0.62, 0.69, gap=0.06)))
        parts.append(Part(f"rail-top-{k}", f"rail-{k}", "larch-weathered", band(k, 1.87, 1.99, 0.98, 1.04, gap=0.06)))
        parts.append(Part(f"baluster-{k}", f"balusters-{k}", "larch-weathered", block(k, 1.9125, 1.9475, -0.6175, -0.5825, 0.69, 0.98), rep=(11, az(45 * k, 0, 0.12, 0))))
    return parts


def model_100():
    """🔎️ The 1:100 model for a smallest feature of 15 mm: shoes as one block, seats as one board, three moss cushions."""
    parts = [Part("slab", "slab", "concrete-weathered", octa(A_SLAB, 0.0, SLAB_TOP))]
    for j in SIDES:
        parts.append(Part(f"shoe-{j}", f"post-{j}", "steel-galvanised", post(j, 0.05, SLAB_TOP, 0.16), role="detail", st="joint"))
        parts.append(Part(f"post-{j}", f"post-{j}", "larch-weathered", post(j, POST / 2, 0.16, PLATE_Y)))
    for k in SIDES:
        parts.append(Part(f"beam-{k}", f"beam-{k}", "larch-weathered", band(k, 1.86, 2.00, PLATE_Y, BEAM_TOP)))
        parts.append(Part(f"brace-{k}-a", f"beam-{k}", "larch-weathered", brace(k, -1, 0.735, 0.135, 1.70, 0.05, 1.89, 1.97)))
        parts.append(Part(f"brace-{k}-b", f"beam-{k}", "larch-weathered", brace(k, 1, 0.735, 0.135, 1.70, 0.05, 1.89, 1.97)))
    parts.append(Part("king", "king", "larch-sheltered", octa(0.11, 3.20, 3.95)))
    for k in SIDES:
        top = -(SHINGLE_V + BOARD_V)
        parts.append(Part(f"rafter-{k}", f"roof-{k}", "larch-sheltered", radial(45 * k, rafter_profile(0.10, 2.40, top, top - 0.195), -0.04, 0.04)))
        parts.append(Part(f"hip-{k}", f"roof-{k}", "larch-sheltered", radial(22.5 + 45 * k, hip_profile(0.108, 2.60, top, top - HIP_V), -0.04, 0.04)))
        parts.append(Part(f"boarding-{k}", f"roof-{k}", "larch-sheltered", roofslab(k, roof_triangle(2.42), top, -SHINGLE_V), st=None))
        parts.append(Part(f"shingles-{k}", f"roof-{k}", "shingle-weathered", roofslab(k, roof_triangle(A_EAVE), -SHINGLE_V, 0.0), st=None, hatch=course(k), top=True))
        parts.append(Part(f"hip-cap-{k}", f"roof-{k}", "shingle-weathered", radial(22.5 + 45 * k, hip_profile(0.33, 2.62, 0.03, -0.02), -0.08, 0.08), st=None, top=True, tone=0.38))
    for k, outline in {3: [(2.42, -0.2), (2.42, 0.8), (2.0, 0.6), (1.8, 0.2)], 4: [(2.4, -0.6), (2.4, 0.5), (1.75, 0.2), (1.75, -0.3)], 5: [(2.42, -0.85), (2.42, 0.1), (1.95, -0.1), (1.75, -0.5)]}.items():
        parts.append(Part(f"moss-{k}", f"roof-{k}", "moss", roofslab(k, outline, -0.005, 0.02), role="detail", st=None, top=True))
    parts.append(Part("fresh-patch", f"roof-{PATCH_SIDE}", "shingle-fresh", roofslab(PATCH_SIDE, PATCH, -0.004, 0.012), role="detail", st=None, flags={"sheet": True}, top=True))
    cap = [(0.0, 0.32), (0.274, 0.0)]
    parts.append(Part("apex-cap", "finial", "zinc-weathered", turned(Y_APEX - 0.194, cap), st=None, top=True, revolve=(Y_APEX - 0.194, cap), kg=2.2))
    spike = [(0.03, 0.06), (0.13, 0.035), (0.18, 0.07), (0.24, 0.09), (0.30, 0.07), (0.41, 0.0)]
    parts.append(Part("finial", "finial", "larch-weathered", turned(Y_APEX, spike), st=None, top=True, revolve=(Y_APEX, spike)))
    for k in BENCHES:
        lo = -0.68 if k == 1 else None
        hi = 0.68 if k == 7 else None
        parts.append(Part(f"seat-{k}", f"bench-{k}", "larch-worn", band(k, 1.40, 1.805, 0.505, SEAT_TOP, gap=0.012, lo=lo, hi=hi), st=None))
        for tag, s in (("a", -0.42), ("b", 0.42)):
            parts.append(Part(f"bearer-{k}-{tag}", f"bench-{k}", "larch-weathered", block(k, 1.40, 1.87, s - 0.03, s + 0.03, 0.405, 0.505)))
            parts.append(Part(f"leg-{k}-{tag}", f"bench-{k}", "larch-weathered", block(k, 1.42, 1.50, s - 0.04, s + 0.04, SLAB_TOP, 0.405)))
        parts.append(Part(f"ledger-{k}", f"bench-{k}", "larch-weathered", band(k, 1.86, 1.92, 0.405, 0.505, gap=0.06)))
        parts.append(Part(f"rail-low-{k}", f"rail-{k}", "larch-weathered", band(k, 1.905, 1.955, 0.62, 0.69, gap=0.06)))
        parts.append(Part(f"rail-top-{k}", f"rail-{k}", "larch-weathered", band(k, 1.87, 1.99, 0.98, 1.04, gap=0.06)))
        parts.append(Part(f"baluster-{k}", f"balusters-{k}", "larch-weathered", block(k, 1.9125, 1.9475, -0.6175, -0.5825, 0.69, 0.98), rep=(11, az(45 * k, 0, 0.12, 0))))
    return parts


def model_200():
    """🔭️ The 1:200 model for a smallest feature of 30 mm: posts down to the plinth, one roof slab per side on its hip, seat on two legs and a ledger, six typified balusters per side."""
    parts = [Part("slab", "slab", "concrete-weathered", octa(A_SLAB, 0.0, SLAB_TOP))]
    for j in SIDES:
        parts.append(Part(f"post-{j}", f"post-{j}", "larch-weathered", post(j, POST / 2, SLAB_TOP, PLATE_Y)))
    for k in SIDES:
        parts.append(Part(f"beam-{k}", f"beam-{k}", "larch-weathered", band(k, 1.86, 2.00, PLATE_Y, BEAM_TOP)))
        parts.append(Part(f"brace-{k}-a", f"beam-{k}", "larch-weathered", brace(k, -1, 0.73, 0.13, 1.70, 0.05, 1.89, 1.97)))
        parts.append(Part(f"brace-{k}-b", f"beam-{k}", "larch-weathered", brace(k, 1, 0.73, 0.13, 1.70, 0.05, 1.89, 1.97)))
    parts.append(Part("king", "king", "larch-sheltered", octa(0.11, 3.20, 3.94)))
    for k in SIDES:
        parts.append(Part(f"hip-{k}", f"roof-{k}", "larch-sheltered", radial(22.5 + 45 * k, hip_profile(0.11, 2.58, -0.10, -0.30), -0.04, 0.04)))
        parts.append(Part(f"roof-{k}", f"roof-{k}", "shingle-weathered", roofslab(k, roof_triangle(A_EAVE), -0.10, 0.0), st=None, top=True))
        parts.append(Part(f"lining-{k}", f"roof-{k}", "larch-sheltered", roofslab(k, roof_triangle(2.42), -0.10 - BOARD_V, -0.10), st=None, flags={"sheet": True}, lists=("thermal",)))
        parts.append(Part(f"hip-cap-{k}", f"roof-{k}", "shingle-weathered", radial(22.5 + 45 * k, hip_profile(0.33, 2.62, 0.03, -0.02), -0.08, 0.08), st=None, top=True, tone=0.38))
    parts.append(Part("moss-4", "roof-4", "moss", roofslab(4, [(2.42, -0.9), (2.42, 0.9), (1.8, 0.4), (1.8, -0.4)], -0.005, 0.02), role="detail", st=None, flags={"sheet": True}, top=True))
    parts.append(Part("moss-3", "roof-3", "moss", roofslab(3, [(2.42, -0.2), (2.42, 0.9), (1.9, 0.4)], -0.005, 0.02), role="detail", st=None, flags={"sheet": True}, top=True))
    parts.append(Part("fresh-patch", f"roof-{PATCH_SIDE}", "shingle-fresh", roofslab(PATCH_SIDE, PATCH, -0.004, 0.012), role="detail", st=None, flags={"sheet": True}, top=True))
    cap = [(0.0, 0.32), (0.274, 0.0)]
    parts.append(Part("apex-cap", "finial", "zinc-weathered", turned(Y_APEX - 0.194, cap, n=12), st=None, top=True, revolve=(Y_APEX - 0.194, cap), kg=2.2))
    spike = [(0.03, 0.06), (0.15, 0.04), (0.24, 0.09), (0.33, 0.04), (0.41, 0.0)]
    parts.append(Part("finial", "finial", "larch-weathered", turned(Y_APEX, spike, n=12), st=None, top=True, revolve=(Y_APEX, spike)))
    for k in BENCHES:
        lo = -0.68 if k == 1 else None
        hi = 0.68 if k == 7 else None
        parts.append(Part(f"seat-{k}", f"bench-{k}", "larch-worn", band(k, 1.40, 1.81, 0.50, SEAT_TOP, gap=0.015, lo=lo, hi=hi), st=None))
        for tag, s in (("a", -0.42), ("b", 0.42)):
            parts.append(Part(f"leg-{k}-{tag}", f"bench-{k}", "larch-weathered", block(k, 1.40, 1.52, s - 0.06, s + 0.06, SLAB_TOP, 0.50)))
        parts.append(Part(f"ledger-{k}", f"bench-{k}", "larch-weathered", band(k, 1.81, 1.92, 0.40, 0.50, gap=0.06)))
        parts.append(Part(f"rail-low-{k}", f"rail-{k}", "larch-weathered", band(k, 1.905, 1.955, 0.62, 0.69, gap=0.06)))
        parts.append(Part(f"rail-top-{k}", f"rail-{k}", "larch-weathered", band(k, 1.87, 1.99, 0.98, 1.04, gap=0.06)))
        parts.append(Part(f"baluster-{k}", f"balusters-{k}", "larch-weathered", block(k, 1.9075, 1.9525, -0.6225, -0.5775, 0.69, 0.98), flags={"envelope": True}, rep=(6, az(45 * k, 0, 0.24, 0))))
    return parts


def model_500():
    """🛰️ The 1:500 model for a smallest feature of 75 mm: posts and plates widened to 150 mm, one 80 mm roof slab per side, seat boards on two legs, 75 mm rails with four typified pales."""
    parts = [Part("slab", "slab", "concrete-weathered", octa(A_SLAB, 0.0, SLAB_TOP))]
    for j in SIDES:
        parts.append(Part(f"post-{j}", f"post-{j}", "larch-weathered", post(j, 0.075, SLAB_TOP, PLATE_Y)))
    for k in SIDES:
        parts.append(Part(f"beam-{k}", f"beam-{k}", "larch-weathered", band(k, 1.855, 2.005, PLATE_Y, BEAM_TOP)))
        parts.append(Part(f"brace-{k}-a", f"beam-{k}", "larch-weathered", brace(k, -1, 0.725, 0.125, 1.70, 0.05, 1.89, 1.97)))
        parts.append(Part(f"brace-{k}-b", f"beam-{k}", "larch-weathered", brace(k, 1, 0.725, 0.125, 1.70, 0.05, 1.89, 1.97)))
    parts.append(Part("king", "king", "larch-sheltered", octa(0.11, 3.20, 3.95)))
    for k in SIDES:
        parts.append(Part(f"hip-{k}", f"roof-{k}", "larch-sheltered", radial(22.5 + 45 * k, hip_profile(0.12, 2.55, -0.098, -0.298), -0.04, 0.04)))
        parts.append(Part(f"roof-{k}", f"roof-{k}", "shingle-weathered", roofslab(k, roof_triangle(A_EAVE), -0.098, 0.0), st=None, top=True))
        parts.append(Part(f"lining-{k}", f"roof-{k}", "larch-sheltered", roofslab(k, roof_triangle(2.42), -0.098 - BOARD_V, -0.098), st=None, flags={"sheet": True}, lists=("thermal",)))
    parts.append(Part("moss-4", "roof-4", "moss", roofslab(4, [(2.42, -0.95), (2.42, 0.95), (1.8, 0.5), (1.8, -0.5)], -0.005, 0.02), role="detail", st=None, flags={"sheet": True}, top=True))
    parts.append(Part("fresh-patch", f"roof-{PATCH_SIDE}", "shingle-fresh", roofslab(PATCH_SIDE, [(1.25, -0.4), (2.05, -0.4), (2.05, 0.35), (1.25, 0.35)], -0.004, 0.012), role="detail", st=None, flags={"sheet": True}, top=True))
    cap = [(0.0, 0.32), (0.274, 0.0)]
    parts.append(Part("apex-cap", "finial", "zinc-weathered", turned(Y_APEX - 0.194, cap, n=8), st=None, top=True, revolve=(Y_APEX - 0.194, cap), kg=2.2))
    spike = [(0.03, 0.06), (0.16, 0.05), (0.24, 0.09), (0.32, 0.05), (0.41, 0.0)]
    parts.append(Part("finial", "finial", "larch-weathered", turned(Y_APEX, spike, n=8), st=None, top=True, revolve=(Y_APEX, spike)))
    for k in BENCHES:
        lo = -0.68 if k == 1 else None
        hi = 0.68 if k == 7 else None
        parts.append(Part(f"seat-{k}", f"bench-{k}", "larch-worn", band(k, 1.40, 1.86, 0.475, SEAT_TOP, gap=0.02, lo=lo, hi=hi), st=None))
        for tag, s in (("a", -0.42), ("b", 0.42)):
            parts.append(Part(f"leg-{k}-{tag}", f"bench-{k}", "larch-weathered", block(k, 1.42, 1.50, s - 0.04, s + 0.04, SLAB_TOP, 0.475)))
        parts.append(Part(f"rail-low-{k}", f"rail-{k}", "larch-weathered", band(k, 1.89, 1.97, 0.62, 0.70, gap=0.06)))
        parts.append(Part(f"rail-top-{k}", f"rail-{k}", "larch-weathered", band(k, 1.87, 1.99, 0.965, 1.04, gap=0.06)))
        parts.append(Part(f"baluster-{k}", f"balusters-{k}", "larch-weathered", block(k, 1.89, 1.97, -0.58, -0.50, 0.70, 0.965), flags={"envelope": True}, rep=(4, az(45 * k, 0, 0.36, 0))))
    return parts


VIEWS = {"elevation": (lambda p: (p[0], p[1]), lambda p: -p[2]), "front": (lambda p: (p[2], p[1]), lambda p: p[0]), "plan": (lambda p: (p[0], p[2]), lambda p: p[1])}


def hull(points):
    """🎁️ The convex hull of plane points, counter-clockwise."""
    pts = sorted(set((round(x, 6), round(y, 6)) for x, y in points))
    if len(pts) < 3:
        return pts

    def half(seq):
        out = []
        for p in seq:
            while len(out) >= 2 and (out[-1][0] - out[-2][0]) * (p[1] - out[-2][1]) - (out[-1][1] - out[-2][1]) * (p[0] - out[-2][0]) <= 1e-12:
                out.pop()
            out.append(p)
        return out[:-1]
    return half(pts) + half(reversed(pts))


def clip(subject, clipper):
    """✂️ The intersection of two convex polygons (counter-clockwise)."""
    out = list(subject)
    for i in range(len(clipper)):
        a, b = clipper[i], clipper[(i + 1) % len(clipper)]
        inside = lambda p: (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]) >= -1e-12
        src, out = out, []
        for j in range(len(src)):
            p, q = src[j], src[(j + 1) % len(src)]
            ip, iq = inside(p), inside(q)
            if ip:
                out.append(p)
            if ip != iq:
                d1 = (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])
                d2 = (b[0] - a[0]) * (q[1] - a[1]) - (b[1] - a[1]) * (q[0] - a[0])
                f = d1 / (d1 - d2)
                out.append((p[0] + f * (q[0] - p[0]), p[1] + f * (q[1] - p[1])))
        if len(out) < 3:
            return []
    return out


def area(poly):
    """➗️ Signed area of a plane polygon."""
    return sum(poly[i][0] * poly[(i + 1) % len(poly)][1] - poly[(i + 1) % len(poly)][0] * poly[i][1] for i in range(len(poly))) / 2.0


def nearest(verts, tris, view, point):
    """📷️ How near the mesh is to the viewer on the sight line through a paper point, or None when the line misses it."""
    proj, near = VIEWS[view]
    best = None
    for tri in tris:
        a, b, c = (verts[i] for i in tri)
        (ax, ay), (bx, by), (cx, cy) = proj(a), proj(b), proj(c)
        d = (by - cy) * (ax - cx) + (cx - bx) * (ay - cy)
        if abs(d) < 1e-14:
            continue
        l1 = ((by - cy) * (point[0] - cx) + (cx - bx) * (point[1] - cy)) / d
        l2 = ((cy - ay) * (point[0] - cx) + (ax - cx) * (point[1] - cy)) / d
        l3 = 1 - l1 - l2
        if min(l1, l2, l3) < -1e-9:
            continue
        n = l1 * near(a) + l2 * near(b) + l3 * near(c)
        best = n if best is None else max(best, n)
    return best


def paint_order(items, view):
    """🎨️ The items in paint order, farthest first, from pairwise sight-line tests of their meshes."""
    proj, near = VIEWS[view]
    hulls = [hull([proj(p) for p in verts]) for _, verts, _ in items]
    boxes = [(min(p[0] for p in h), min(p[1] for p in h), max(p[0] for p in h), max(p[1] for p in h)) for h in hulls]
    key = [sum(near(p) for p in verts) / len(verts) for _, verts, _ in items]
    above = [[] for _ in items]
    waiting = [0] * len(items)
    for i in range(len(items)):
        for j in range(i + 1, len(items)):
            bi, bj = boxes[i], boxes[j]
            if bi[2] <= bj[0] or bj[2] <= bi[0] or bi[3] <= bj[1] or bj[3] <= bi[1]:
                continue
            common = clip(hulls[i], hulls[j])
            if len(common) < 3 or abs(area(common)) < 1e-7:
                continue
            point = (sum(p[0] for p in common) / len(common), sum(p[1] for p in common) / len(common))
            di, dj = nearest(items[i][1], items[i][2], view, point), nearest(items[j][1], items[j][2], view, point)
            if di is None or dj is None or abs(di - dj) < 1e-6:
                continue
            lower, upper = (j, i) if di > dj else (i, j)
            above[lower].append(upper)
            waiting[upper] += 1
    heap = [(key[i], i) for i in range(len(items)) if waiting[i] == 0]
    heapq.heapify(heap)
    done, order = set(), []
    while len(order) < len(items):
        if not heap:
            rest = min((key[i], i) for i in range(len(items)) if i not in done)
            heap = [rest]
        _, i = heapq.heappop(heap)
        if i in done:
            continue
        done.add(i)
        order.append(i)
        for j in above[i]:
            waiting[j] -= 1
            if waiting[j] == 0:
                heapq.heappush(heap, (key[j], j))
    return order


def to_shape(view, bone_id, points):
    """🗺️ Paper points of a view in the coordinates the shapes of that view are authored in."""
    if view != "elevation":
        return [[r5(x), r5(y)] for x, y in points]
    b = BONES[bone_id]
    return [[r5(c) for c in b.local((x, y, b.o[2]))[:2]] for x, y in points]


def shapes_of(parts, view, pen):
    """✏️ The filled shapes of a view: the outline of every part as its mesh casts it, in paint order."""
    proj, _ = VIEWS[view]
    items = []
    for p in parts:
        if "body" not in p.lists or (view == "plan" and not p.top):
            continue
        for i, verts in enumerate(p.copies()):
            items.append(((p, i), verts, p.tris))
    shapes = []
    for rank, index in enumerate(paint_order(items, view)):
        (p, i), verts, _ = items[index]
        shape = {"id": p.id if not p.rep else f"{p.id}-{i + 1}", "bone": p.bone, "role": p.role, "z": round(10 + rank * 0.01, 2), "filled": True, "tone": p.tone, "region": p.region, "material": p.material, "penMm": pen}
        if view in p.hatch:
            shape["hatch"] = p.hatch[view]
        if p.revolve and view == "plan":
            shape.update({"kind": "ellipse", "cx": 0.0, "cy": 0.0, "rx": max(r for _, r in p.revolve[1]), "ry": max(r for _, r in p.revolve[1])})
        elif p.revolve:
            y0, profile = p.revolve
            right = [(r, y0 + h) for h, r in profile]
            left = [(-r, y) for r, y in reversed(right) if r > 0]
            shape.update({"kind": "poly", "points": to_shape(view, p.bone, right + left), "closed": True})
        else:
            shape.update({"kind": "poly", "points": to_shape(view, p.bone, hull([proj(q) for q in verts])), "closed": True})
        shapes.append(shape)
    return shapes


def stroke(view, sid, bone_id, points, region, material, role="texture", pen=0.13, tone=0.15, z=80):
    """🖋️ An open stroke of a view, given in paper coordinates of that view."""
    out = {"id": sid, "bone": bone_id, "role": role, "z": z, "filled": False, "tone": tone, "kind": "poly", "points": to_shape(view, bone_id, points), "closed": False, "penMm": pen}
    if region:
        out.update({"region": region, "material": material})
    return out


def ground_line(view, half):
    """🌍️ The ground line of an elevation."""
    return {"id": "ground-line", "bone": "slab", "role": "ground", "z": 0.1, "filled": False, "tone": 0.5, "kind": "poly", "points": [[-half, 0.0], [half, 0.0]], "closed": False}


def crack(x, y0, y1, lean):
    """⚡️ A drying check running up a timber face."""
    return [(x, y0), (x + lean, y0 + (y1 - y0) * 0.35), (x - lean * 0.6, y0 + (y1 - y0) * 0.7), (x + lean * 0.4, y1)]


def traces(scale, view):
    """🪧️ The traces of use drawn as strokes: carved initials, checks, a tag, dowel heads and the worn hollow at the entrance."""
    out = []
    if scale not in ("50", "100"):
        return out
    wood = ("timber-frame", "larch-weathered")
    if view == "elevation":
        px6, px5 = az(292.5, R_POST, 0, 0)[0], az(247.5, R_POST, 0, 0)[0]
        out.append(stroke(view, "check-post-6", "post-6", crack(px6 - 0.03, 0.5, 1.15, 0.012), *wood))
        out.append(stroke(view, "check-post-5", "post-5", crack(px5 + 0.025, 1.2, 2.1, -0.012), *wood))
        out.append(stroke(view, "carved-a", "post-6", [(px6 - 0.045, 1.30), (px6 - 0.025, 1.42), (px6 - 0.005, 1.30)], *wood))
        out.append(stroke(view, "carved-l", "post-6", [(px6 + 0.015, 1.42), (px6 + 0.015, 1.30), (px6 + 0.045, 1.30)], *wood))
        if scale == "50":
            out.append(stroke(view, "carved-a-bar", "post-6", [(px6 - 0.037, 1.35), (px6 - 0.013, 1.35)], *wood))
            out.append(stroke(view, "carved-year", "post-6", [(px6 - 0.04, 1.24), (px6 - 0.02, 1.27), (px6, 1.24), (px6 + 0.02, 1.27), (px6 + 0.04, 1.24)], *wood))
            out.append(stroke(view, "tag-post-5", "post-5", [(px5 - 0.05, 1.52), (px5 - 0.02, 1.70), (px5, 1.55), (px5 + 0.025, 1.72), (px5 + 0.05, 1.58), (px5 + 0.02, 1.50), (px5 - 0.04, 1.47)], *wood, tone=0.25))
            out.append(stroke(view, "check-rail-6", "rail-6", [(-0.5, 1.012), (-0.2, 1.018), (0.15, 1.008)], *wood))
            out.append(stroke(view, "split-seat-6", "bench-6", [(0.3, 0.53), (0.62, 0.525)], "seat-boards", "larch-worn"))
        out.append(stroke(view, "worn-hollow", "slab", [(2.2, 0.0), (2.45, -0.025), (2.95, -0.03), (3.25, 0.0)], None, None, role="ground", pen=0.25, tone=0.45, z=0.2))
    if view == "front":
        pz0, pz7 = az(22.5, R_POST, 0, 0)[2], az(337.5, R_POST, 0, 0)[2]
        out.append(stroke(view, "check-post-0", "post-0", crack(pz0 + 0.02, 0.4, 1.0, 0.012), *wood))
        out.append(stroke(view, "check-post-7", "post-7", crack(pz7 - 0.02, 1.3, 2.15, -0.012), *wood))
        out.append(stroke(view, "carved-m", "post-0", [(pz0 - 0.045, 1.30), (pz0 - 0.045, 1.42), (pz0 - 0.025, 1.34), (pz0 - 0.005, 1.42), (pz0 - 0.005, 1.30)], *wood))
        out.append(stroke(view, "carved-k", "post-0", [(pz0 + 0.015, 1.42), (pz0 + 0.015, 1.30), (pz0 + 0.015, 1.36), (pz0 + 0.045, 1.42), (pz0 + 0.015, 1.36), (pz0 + 0.045, 1.30)], *wood))
        if scale == "50":
            out.append(stroke(view, "carved-heart", "post-0", [(pz0, 1.18), (pz0 - 0.035, 1.225), (pz0 - 0.018, 1.25), (pz0, 1.232), (pz0 + 0.018, 1.25), (pz0 + 0.035, 1.225), (pz0, 1.18)], *wood))
            out.append(stroke(view, "worn-post-7", "post-7", [(pz7 + 0.03, 0.95), (pz7 + 0.045, 1.05), (pz7 + 0.03, 1.15)], *wood))
        out.append(stroke(view, "worn-hollow", "slab", [(-0.6, 0.0), (-0.35, -0.03), (0.35, -0.03), (0.6, 0.0)], None, None, role="ground", pen=0.25, tone=0.45, z=0.2))
    if view == "plan":
        out.append(stroke(view, "worn-hollow", "slab", [(2.5, -0.55), (2.75, -0.62), (3.1, -0.4), (3.2, 0.0), (3.1, 0.4), (2.75, 0.62), (2.5, 0.55)], None, None, role="ground", pen=0.25, tone=0.45, z=0.2))
        if scale == "50":
            out.append(stroke(view, "worn-hollow-inner", "slab", [(2.5, -0.3), (2.8, -0.2), (2.85, 0.15), (2.5, 0.3)], None, None, role="ground", pen=0.18, tone=0.55, z=0.2))
    return out


def hatches(scale):
    """▤️ The hatches of a representation."""
    if scale in ("200", "500"):
        return []
    spacing = 2.0 if scale == "50" else 1.0
    out = [{"id": "courses", "title": t("Shingle courses, 100 mm exposure", "Schindelreihen, 100 mm Reihenabstand"), "pattern": "lines", "angleDeg": 0, "spacingMm": spacing, "penMm": 0.1}]
    for angle in (0, 45, 90, 135):
        out.append({"id": f"courses-{angle}", "title": t(f"Shingle courses in plan, parallel to the eave at {angle} degrees", f"Schindelreihen im Grundriss, parallel zur Traufe unter {angle} Grad"), "pattern": "lines", "angleDeg": angle, "spacingMm": spacing, "penMm": 0.1})
    if scale == "50":
        out.append({"id": "moss", "title": t("Moss cushions on the north sides", "Moospolster auf den Nordseiten"), "pattern": "stipple", "angleDeg": 0, "spacingMm": 0.5, "penMm": 0.13})
    return out


PENS = {"50": {"body": 0.35, "detail": 0.18, "texture": 0.13, "glazing": None, "ground": 0.5}, "100": {"body": 0.25, "detail": 0.13, "texture": 0.13, "glazing": None, "ground": 0.35}, "200": {"body": 0.18, "detail": 0.13, "texture": None, "glazing": None, "ground": 0.25}, "500": {"body": 0.13, "detail": None, "texture": None, "glazing": None, "ground": 0.18}}
SHAPE_PEN = {"50": 0.25, "100": 0.18, "200": 0.13, "500": 0.13}
RANGES = {"50": (20, 75), "100": (75, 150), "200": (150, 350), "500": (350, 1000)}



SUMMARY = t(
    "An octagonal park pavilion of solid larch, 4.0 m across the wall plates and 4.9 m across the eaves, 4.5 m to the tip of its finial: eight posts 14/14 cm on galvanised shoes on a concrete plinth, wall plates with sixteen knee braces, a 35 degree roof of hip and common rafters on a king post, boarded and covered with three layers of larch shingles under a zinc cap, and benches with a balustrade on seven sides. After some twenty-five years the shingles are silver-grey, moss sits on the north sides, a patch of fresh shingles shines on the south-west, initials are carved into the posts and the plinth is worn at the entrance; the depot lifts the cap for the roof inspection, visitors sit out a shower.",
    "Ein achteckiger Parkpavillon aus massiver Lärche, 4,0 m über die Rähme und 4,9 m über die Traufen, 4,5 m bis zur Spitze: acht Pfosten 14/14 cm auf verzinkten Pfostenschuhen auf einer Betonplatte, Rähme mit sechzehn Kopfbändern, ein 35 Grad steiles Dach aus Grat- und Mittelsparren am Kaiserstiel, geschalt und dreilagig mit Lärchenschindeln gedeckt unter einer Zinkhaube, dazu Bänke mit Brüstung an sieben Seiten. Nach etwa fünfundzwanzig Jahren sind die Schindeln silbergrau, auf den Nordseiten sitzt Moos, im Südwesten leuchtet ein Flicken frischer Schindeln, in die Pfosten sind Initialen geritzt und die Platte ist am Eingang abgelaufen; der Bauhof hebt zur Dachkontrolle die Haube ab, Besucher warten einen Schauer ab.")

NOTES = t(
    "Construction after catalogue types of German municipal larch pavilions and the carpentry rules for shingle roofs (DIN 68119, ZVDH): octagon of 4.00 m across the outer faces of the wall plates, posts 140 x 140 mm on height-adjustable galvanised shoes 50 mm clear of a 100 mm plinth, wall plates 140 x 180 mm with their top at 2.48 m, knee braces 80 x 100 mm with 0.6 m legs, hip rafters 80 x 164 mm and common rafters 80 x 160 mm notched over the plates and tenoned into an octagonal king post of 220 mm, 24 mm boarding, 30 mm of shingles, eaves 0.45 m outside the plates, seat 0.45 m over the plinth, top rail 0.94 m over the plinth. The entrance (side 1) faces ahead (+x) and south; the moss sits on the sides 3 to 6 at the back. Masses from the modelled volumes and densities (larch 590, concrete 2300, steel 7850, zinc 7140, moist moss 250 kg/m3). Ladder, workers and visitors are loads, never geometry. Nothing is measured.",
    "Konstruktion nach Katalogtypen kommunaler Lärchenpavillons und den Zimmerer- und Dachdeckerregeln für Schindeldächer (DIN 68119, ZVDH): Achteck von 4,00 m über die Außenflächen der Rähme, Pfosten 140 x 140 mm auf höhenverstellbaren verzinkten Pfostenschuhen 50 mm über einer 100 mm hohen Platte, Rähme 140 x 180 mm mit Oberkante bei 2,48 m, Kopfbänder 80 x 100 mm mit 0,6 m Schenkellänge, Gratsparren 80 x 164 mm und Mittelsparren 80 x 160 mm auf die Rähme geklaut und in einen achteckigen Kaiserstiel von 220 mm gezapft, 24 mm Schalung, 30 mm Schindeln, Traufe 0,45 m vor den Rähmen, Sitz 0,45 m über der Platte, oberer Riegel 0,94 m über der Platte. Der Eingang (Seite 1) zeigt nach vorn (+x) und nach Süden; das Moos sitzt auf den Seiten 3 bis 6 hinten. Massen aus den modellierten Volumen und Dichten (Lärche 590, Beton 2300, Stahl 7850, Zink 7140, feuchtes Moos 250 kg/m3). Leiter, Arbeiter und Besucher sind Lasten, nie Geometrie. Nichts ist gemessen.")

THERMAL_ASSUMPTIONS = [
    t("Passive surfaces only: absorbed sun, long-wave exchange with sky and ground, convection and conduction with heat capacity; the pavilion draws no power (0 W) and has no emitters.", "Nur passive Flächen: absorbierte Sonne, Langwellenaustausch mit Himmel und Boden, Konvektion und Leitung mit Wärmekapazität; der Pavillon nimmt keine Leistung auf (0 W) und hat keine Emitter."),
    t("Weathering changes the optics: silver-grey, eroded shingles absorb about 0.76 of the sun against about 0.5 for the fresh patch, the greyed frame 0.72, the sheltered timber under the roof stays brown (0.6) and never sees the sun; moss is dark, moist and of high emissivity (authored from Feist and Hon 1984 and Oke et al. 2017, nothing measured).", "Verwitterung ändert die Optik: silbergraue, abgewitterte Schindeln absorbieren etwa 0,76 der Sonne gegen etwa 0,5 beim frischen Flicken, das vergraute Gerüst 0,72, das geschützte Holz unter dem Dach bleibt braun (0,6) und sieht nie Sonne; Moos ist dunkel, feucht und von hohem Emissionsgrad (nach Feist und Hon 1984 und Oke et al. 2017, nichts gemessen)."),
    t("The roof is the thermal story: the south sides reach the highest temperatures at noon while benches, rails and plinth lie in its shade; sunlit fractions are scenario data of each pose, and the shower clip wets the three roof regions.", "Das Dach ist die thermische Geschichte: die Südseiten erreichen mittags die höchsten Temperaturen, während Bänke, Riegel und Platte in seinem Schatten liegen; besonnte Anteile sind Szenariodaten jeder Pose, und der Schauerclip benetzt die drei Dachregionen."),
    t("Areal heat capacity is rho*cp*min(thickness, sqrt(alpha*3600 s)): 22 mm of the timber sections, 50 mm of the concrete, the whole zinc sheet and the whole moss cushion. The galvanised post shoes share the region of the zinc cap (both are weathered zinc surfaces). Region areas are the surfaces of the 1:50 solids as the product measures them (all faces of the solids of a region, so the two faces of a slab both count).", "Flächenbezogene Wärmekapazität ist rho*cp*min(Dicke, sqrt(alpha*3600 s)): 22 mm der Holzquerschnitte, 50 mm des Betons, das ganze Zinkblech und das ganze Moospolster. Die verzinkten Pfostenschuhe teilen die Region der Zinkhaube (beides verwitterte Zinkoberflächen). Die Regionsflächen sind die Oberflächen der 1:50-Körper, wie das Produkt sie misst (alle Flächen der Körper einer Region, beide Seiten einer Platte zählen also)."),
]

STRUCTURE_ASSUMPTIONS = [
    t("Load path: shingles and boarding span between hip and common rafters; the rafters are tenoned into the king post at the apex and notched over the wall plates, whose ring ties the thrust of the pyramid; the plates bear on the eight posts, stiffened in each side by two knee braces; each post stands on a galvanised shoe dowelled to the plinth, which bears on the frost-free sub-base (unilateral contact under the posts, friction 0.6).", "Lastpfad: Schindeln und Schalung spannen zwischen Grat- und Mittelsparren; die Sparren sind an der Spitze in den Kaiserstiel gezapft und auf die Rähme geklaut, deren Ring den Schub der Pyramide aufnimmt; die Rähme liegen auf den acht Pfosten, in jeder Seite durch zwei Kopfbänder ausgesteift; jeder Pfosten steht auf einem verzinkten Pfostenschuh, der in die Platte gedübelt ist, und die Platte trägt auf dem frostfreien Unterbau (einseitiger Kontakt unter den Pfosten, Reibung 0,6)."),
    t("Timber is larch of strength class C24 (DIN EN 338), mean density 590 kg/m3 (Holzatlas); masses are volume times density of the 1:50 solids and sum to the stated mass, of which the plinth is about two thirds. The rig is solved as one rigid body on eight contacts; no member stress, buckling or connection check is made here.", "Das Holz ist Lärche der Festigkeitsklasse C24 (DIN EN 338), mittlere Rohdichte 590 kg/m3 (Holzatlas); Massen sind Volumen mal Dichte der 1:50-Körper und summieren sich zur angegebenen Masse, wovon die Platte etwa zwei Drittel ausmacht. Das Rig wird als ein starrer Körper auf acht Kontakten gelöst; Spannungen, Knicken und Verbindungen werden hier nicht nachgewiesen."),
    t("In use five seated adults of 75 kg act at the seat middles (DIN EN 16139) and a leaning visitor pushes the top rail of side 4 outwards with 150 N, far below the 0.5 to 1.0 kN/m of DIN EN 1991-1-1 for barriers. In winter 0.567 kN/m2 of snow (zone 2, mu1 = 0.667 at 35 degrees) lie on each roof side of 2.49 m2 plan area.", "In Gebrauch wirken fünf sitzende Erwachsene von 75 kg in den Sitzmitten (DIN EN 16139), und ein lehnender Besucher drückt den oberen Riegel der Seite 4 mit 150 N nach außen, weit unter den 0,5 bis 1,0 kN/m der DIN EN 1991-1-1 für Absperrungen. Im Winter liegen 0,567 kN/m2 Schnee (Zone 2, mu1 = 0,667 bei 35 Grad) auf jeder Dachseite von 2,49 m2 Grundrissfläche."),
    t("In maintenance the ladder stands on the ground and leans smooth against the eave: with the 85 kg worker at three quarters of its length and 12 kg of ladder at 70 degrees the eave takes 249 N horizontally and 62 N of friction; the lifted cap and finial are carried by the worker, applied as his carrying force because supports of the archive are springs of equal stiffness that would share the weight of the whole pavilion with his hand.", "In der Wartung steht die Leiter auf dem Boden und lehnt glatt an der Traufe: mit dem 85 kg schweren Mitarbeiter auf drei Vierteln ihrer Länge und 12 kg Leiter unter 70 Grad nimmt die Traufe 249 N waagrecht und 62 N Reibung auf; die abgehobene Haube mit Spitze trägt der Mitarbeiter, angesetzt als seine Tragkraft, weil Auflager des Archivs gleich steife Federn sind, die das Gewicht des ganzen Pavillons mit seiner Hand teilen würden."),
]

VOLUME_DECISIONS = {
    "50": [t("Body for 7.5 mm: the plinth as an octagonal slab; every post with its shoe as a 10 mm base plate and a 60 mm stem; the eight wall plates mitred on the corner bisectors; sixteen knee braces with plumb and level cuts; eight common and eight hip rafters with plumb cuts at the eave and at the octagonal king post with its turned pendant; per roof side the 24 mm boarding and the 30 mm shingle covering as two slabs cut on the vertical hip planes, a hip shingle band on every hip, four moss cushions of 25 mm, the fresh patch standing 12 mm proud, the zinc cone and the turned finial; per bench three seat boards with 15 mm gaps on two bearers, two legs and a ledger; two rails and eleven balusters 35 x 35 mm per side as one repeated solid.", "Körper für 7,5 mm: die Platte als achteckige Scheibe; jeder Pfosten mit seinem Schuh als 10-mm-Fußplatte und 60-mm-Steg; die acht Rähme auf den Eckhalbierenden auf Gehrung; sechzehn Kopfbänder mit Lot- und Waageschnitt; acht Mittel- und acht Gratsparren mit Lotschnitten an Traufe und am achteckigen Kaiserstiel mit gedrechseltem Zapfen; je Dachseite die 24-mm-Schalung und die 30-mm-Schindeldeckung als zwei Platten, in den lotrechten Gratebenen geschnitten, ein Gratschindelband auf jedem Grat, vier Moospolster von 25 mm, der frische Flicken 12 mm überstehend, der Zinkkegel und die gedrechselte Spitze; je Bank drei Sitzbretter mit 15-mm-Fugen auf zwei Trägern, zwei Beinen und einer Streichleiste; zwei Riegel und elf Stäbe 35 x 35 mm je Seite als ein wiederholter Körper."),
           t("Thermal: every body solid is the surface of its region; the boarding covers the underside of the shingles, so the covering counts with its top and edges only. Structure: posts, plates, braces, rafters, king post, bench frames, rails and balusters as members, shoes and post heads as joints, eight contact supports in the plinth under the posts, one mass marker per bone except the baluster rows.", "Thermik: jeder Körper ist die Oberfläche seiner Region; die Schalung deckt die Unterseite der Schindeln ab, sodass die Deckung nur mit Oberseite und Kanten zählt. Tragwerk: Pfosten, Rähme, Kopfbänder, Sparren, Kaiserstiel, Bankgestelle, Riegel und Stäbe als Stäbe, Schuhe und Pfostenköpfe als Knoten, acht Kontaktauflager in der Platte unter den Pfosten, eine Massenmarke je Knochen außer den Stabreihen.")],
    "100": [t("Body for 15 mm: each shoe is one 100 mm block of 60 mm height, each seat one 45 mm board (the 15 mm gaps are at the feature), the pendant of the king post and the smallest moss cushion are left out, the finial is turned with six stations; hip shingles are a 50 mm band; boarding and shingles stay two slabs, rafters end 20 mm earlier at the eave; the fresh patch is a declared 16 mm sheet.", "Körper für 15 mm: jeder Schuh ist ein 100-mm-Block von 60 mm Höhe, jeder Sitz ein 45-mm-Brett (die 15-mm-Fugen liegen an der Strukturgröße), der Zapfen des Kaiserstiels und das kleinste Moospolster entfallen, die Spitze ist mit sechs Stationen gedrechselt; Gratschindeln sind ein 50-mm-Band; Schalung und Schindeln bleiben zwei Platten, die Sparren enden an der Traufe 20 mm früher; der frische Flicken ist ein deklariertes 16-mm-Blatt."),
            t("Thermal and structure follow the body as at 1:50; baluster rows carry no mass marker.", "Thermik und Tragwerk folgen dem Körper wie bei 1:50; die Stabreihen tragen keine Massenmarke.")],
    "200": [t("Body for 30 mm: posts run down to the plinth (shoes merged), boarding and shingles are one 82 mm slab per side on its hip rafter (common rafters merged into the slab), the seat is one board on two legs widened to 120 mm and a ledger of 110 mm that takes the bearers in, and the eleven balusters of a side are typified as six of 45 mm (envelope); two moss sheets and the fresh patch are declared sheets.", "Körper für 30 mm: die Pfosten laufen bis zur Platte (Schuhe verschmolzen), Schalung und Schindeln sind eine 82-mm-Platte je Seite auf ihrem Gratsparren (Mittelsparren in der Platte aufgegangen), der Sitz ist ein Brett auf zwei auf 120 mm verbreiterten Beinen und einer 110-mm-Streichleiste, die die Träger aufnimmt, und die elf Stäbe einer Seite sind zu sechs Stäben von 45 mm typisiert (Hülle); zwei Moosblätter und der frische Flicken sind deklarierte Blätter."),
            t("Thermal: a 24 mm lining sheet under every roof slab is the underside region, so the covering does not count its underside. Structure: members as the body, post heads as joints, mass markers for plinth, posts, plates, roof sides and king post.", "Thermik: ein 24-mm-Futterblatt unter jeder Dachplatte ist die Unterseitenregion, sodass die Deckung ihre Unterseite nicht zählt. Tragwerk: Stäbe wie der Körper, Pfostenköpfe als Knoten, Massenmarken für Platte, Pfosten, Rähme, Dachseiten und Kaiserstiel.")],
    "500": [t("Body for 75 mm: posts and wall plates are widened from 140 to 150 mm, each roof side is one 80 mm slab on its hip rafter that takes common rafters and hip shingles in, the seat is one 75 mm board reaching back to the rail line on two legs, the rails are 75 mm bars and the balusters four pales of 75 mm per side (envelope); one moss sheet and the fresh patch, widened by 50 mm all round, are declared sheets; cap and finial are turned with eight facets. The model is minimal for this scale.", "Körper für 75 mm: Pfosten und Rähme sind von 140 auf 150 mm verbreitert, jede Dachseite ist eine 80-mm-Platte auf ihrem Gratsparren, die Mittelsparren und Gratschindeln aufnimmt, der Sitz ist ein 75-mm-Brett bis zur Riegellinie auf zwei Beinen, die Riegel sind 75-mm-Stäbe und die Stäbe vier Latten von 75 mm je Seite (Hülle); ein Moosblatt und der frische Flicken, rundum um 50 mm verbreitert, sind deklarierte Blätter; Haube und Spitze sind mit acht Facetten gedrechselt. Das Modell ist für diesen Maßstab minimal."),
            t("Thermal: lining sheets as at 1:200. Structure: the hip rafters are the members of the roof sides, mass markers for plinth, roof sides and king post.", "Thermik: Futterblätter wie bei 1:200. Tragwerk: die Gratsparren sind die Stäbe der Dachseiten, Massenmarken für Platte, Dachseiten und Kaiserstiel.")],
}


def decisions(silhouette, retained, merged, omitted, thin, hatching):
    """📝️ The eight decisions of a drawing."""
    return {"silhouette": silhouette, "retained": retained, "merged": merged, "omitted": omitted, "thinElements": thin, "hatching": hatching,
            "styles": t("Realistic line drawing; styles redraw the same rig by hand.", "Realistische Strichzeichnung; Stile zeichnen dasselbe Rig von Hand neu."),
            "overlays": t("Thermal and structural views colour the same shapes by region and by bone; loads act at the anchors.", "Thermische und statische Ansichten färben dieselben Formen nach Region und Knochen; Lasten greifen an den Ankern an.")}


DRAWING_DECISIONS = {
    "50": decisions(
        t("Octagonal pavilion 4.9 m across the eaves and 4.5 m high, drawn part by part as each part is cast in the view: plinth, shoes, posts, mitred plates, knee braces, rafter tails under the eave, boarding edge, shingle covering with hip bands, zinc cap and finial, benches with three boards each, rails and every baluster. The plan is the roof plan.", "Achteckiger Pavillon, 4,9 m über die Traufen und 4,5 m hoch, Teil für Teil gezeichnet, wie jedes Teil in der Ansicht erscheint: Platte, Schuhe, Pfosten, Rähme auf Gehrung, Kopfbänder, Sparrenköpfe unter der Traufe, Schalungskante, Schindeldeckung mit Gratbändern, Zinkhaube und Spitze, Bänke mit je drei Brettern, Riegel und jeder Stab. Der Grundriss ist die Dachaufsicht."),
        t("Eave, plate and seat heights, the 35 degree pitch, every post, brace, rail and baluster, the open entrance side, the moss cushions, the fresh patch, the carved initials, checks and the tag on the posts, the worn hollow in front of the entrance.", "Trauf-, Rähm- und Sitzhöhe, die 35 Grad Neigung, jeder Pfosten, jedes Kopfband, jeder Riegel und Stab, die offene Eingangsseite, die Moospolster, der frische Flicken, die geritzten Initialen, Risse und das Tag an den Pfosten, die ausgetretene Mulde vor dem Eingang."),
        t("Nothing is merged; hollow sections do not occur.", "Nichts ist verschmolzen; Hohlprofile kommen nicht vor."),
        t("Nails, dowels and the bevels of the hip rafters; in the plan everything under the roof.", "Nägel, Dübel und die Abgratung der Gratsparren; im Grundriss alles unter dem Dach."),
        t("Shoe plates of 10 mm and shingle edges are drawn at their true size; carved lines, checks and the tag are 0.13 mm strokes.", "Fußplatten von 10 mm und Schindelkanten sind in wahrer Größe gezeichnet; Ritzungen, Risse und das Tag sind 0,13-mm-Striche."),
        t("Shingle courses as lines at 2 mm (100 mm exposure), level in the elevations and parallel to each eave in the plan; moss as stipple.", "Schindelreihen als Linien im Abstand von 2 mm (100 mm Reihenabstand), waagrecht in den Ansichten und im Grundriss parallel zur jeweiligen Traufe; Moos als Punktierung.")),
    "100": decisions(
        t("The pavilion with one block per shoe, one board per seat and the same frame, roof and balustrade; the plan is the roof plan.", "Der Pavillon mit einem Block je Schuh, einem Brett je Sitz und demselben Gerüst, Dach und Geländer; der Grundriss ist die Dachaufsicht."),
        t("Heights, pitch, posts, braces, rails, all balusters, moss, fresh patch, the two carved initials per view and the worn hollow.", "Höhen, Neigung, Pfosten, Kopfbänder, Riegel, alle Stäbe, Moos, frischer Flicken, je Ansicht zwei geritzte Initialen und die ausgetretene Mulde."),
        t("Shoe plate and stem into one block, three seat boards into one, the pendant into the king post.", "Fußplatte und Steg zu einem Block, drei Sitzbretter zu einem, der Zapfen in den Kaiserstiel."),
        t("The smallest moss cushion, the tag, the year and the heart.", "Das kleinste Moospolster, das Tag, die Jahreszahl und das Herz."),
        t("Balusters of 35 mm print 0.35 mm wide with 0.85 mm gaps.", "Stäbe von 35 mm drucken 0,35 mm breit mit 0,85 mm Abstand."),
        t("Shingle courses as lines at 1 mm; no stipple.", "Schindelreihen als Linien im Abstand von 1 mm; keine Punktierung.")),
    "200": decisions(
        t("Posts down to the plinth, one roof slab per side with hips and hip bands, seat boards on legs and ledger, rails with six typified balusters per side; the plan is the roof plan.", "Pfosten bis zur Platte, eine Dachplatte je Seite mit Graten und Gratbändern, Sitzbretter auf Beinen und Streichleiste, Riegel mit sechs typisierten Stäben je Seite; der Grundriss ist die Dachaufsicht."),
        t("Overall size, eave and seat height, pitch, eight posts, sixteen braces, the open entrance, moss and fresh patch as tones.", "Gesamtgröße, Trauf- und Sitzhöhe, Neigung, acht Pfosten, sechzehn Kopfbänder, der offene Eingang, Moos und frischer Flicken als Tonwerte."),
        t("Shoes into the posts, boarding, shingles and common rafters into the roof slab, bearers into the ledger, eleven balusters into six.", "Schuhe in die Pfosten, Schalung, Schindeln und Mittelsparren in die Dachplatte, Träger in die Streichleiste, elf Stäbe zu sechs."),
        t("Every stroke of use and the pendant.", "Jeder Gebrauchsstrich und der Zapfen."),
        t("Typified balusters of 45 mm print 0.23 mm wide.", "Typisierte Stäbe von 45 mm drucken 0,23 mm breit."),
        t("No hatching.", "Keine Schraffur.")),
    "500": decisions(
        t("The pavilion as widened posts and plates, one roof slab per side, seat boards on two legs and rails with four pales per side under the cap and finial; the plan is the roof plan.", "Der Pavillon als verbreiterte Pfosten und Rähme, eine Dachplatte je Seite, Sitzbretter auf zwei Beinen und Riegel mit vier Latten je Seite unter Haube und Spitze; der Grundriss ist die Dachaufsicht."),
        t("Overall size, the octagon, the pitch, the open entrance, the benches, moss and patch as tones.", "Gesamtgröße, das Achteck, die Neigung, der offene Eingang, die Bänke, Moos und Flicken als Tonwerte."),
        t("Common rafters and hip bands into the roof slabs, ledger into the seat board, balusters into four pales; posts and plates widened from 140 to 150 mm, rails to 75 mm, the fresh patch by 50 mm all round.", "Mittelsparren und Gratbänder in die Dachplatten, Streichleiste in das Sitzbrett, Stäbe zu vier Latten; Pfosten und Rähme von 140 auf 150 mm verbreitert, Riegel auf 75 mm, der frische Flicken rundum um 50 mm."),
        t("Shoes, pendant and every trace of use below the scale.", "Schuhe, Zapfen und jede Gebrauchsspur unterhalb des Maßstabs."),
        t("Pales and rails of 75 mm print 0.15 mm wide.", "Latten und Riegel von 75 mm drucken 0,15 mm breit."),
        t("No hatching.", "Keine Schraffur.")),
}

REFERENCES = [
    ("din-en-1995-1-1", "DIN EN 1995-1-1:2010 Eurocode 5: Design of timber structures - Part 1-1: General - Common rules and rules for buildings, with DIN EN 1995-1-1/NA:2013 (posts, plates, knee braces, rafters; service class 3 for the exposed frame)."),
    ("din-en-338", "DIN EN 338:2016 Structural timber - Strength classes: softwood class C24 (bending strength 24 N/mm2, mean modulus of elasticity parallel 11 kN/mm2, characteristic density 350 kg/m3, mean density 420 kg/m3)."),
    ("holzatlas-laerche", "Wagenfuehr, R. and Wagenfuehr, A. (2022). Holzatlas, 7th ed., Hanser: Larix decidua, mean density 0.59 g/cm3 at 12 percent moisture, heartwood durability class 3-4 (DIN EN 350), the usual softwood of German shingles, park shelters and exposed carpentry."),
    ("din-68119", "DIN 68119:1996 Holzschindeln (wood shingles): sawn and split shingles of larch, lengths 150 to 800 mm, butt thickness 8 to 10 mm for 400 mm shingles, laid in three layers with an exposure of about a quarter to a third of the length; minimum roof pitch 22 degrees for a three-layer covering."),
    ("zvdh-schindeln", "Zentralverband des Deutschen Dachdeckerhandwerks (ZVDH). Regelwerk des Deutschen Dachdeckerhandwerks, Fachregel fuer Dachdeckungen mit Holzschindeln: three-layer covering on boarding of at least 24 mm, hips covered with hip shingles, apex closed with a metal cap."),
    ("din-en-1991-1-1", "DIN EN 1991-1-1:2010 Eurocode 1: Actions on structures - Part 1-1: Densities, self-weight, imposed loads, with DIN EN 1991-1-1/NA:2010 (concrete 23 to 24 kN/m3, softwood timber 4.2 to 6 kN/m3; horizontal loads on parapets and barriers 0.5 to 1.0 kN/m; roofs of category H, man load 1.0 kN)."),
    ("din-en-1991-1-3", "DIN EN 1991-1-3:2010 with DIN EN 1991-1-3/NA:2019 Snow loads: snow load zone 2 at low altitude sk = 0.85 kN/m2; shape coefficient mu1 = 0.8 (60 - alpha) / 30 for pitches between 30 and 60 degrees, 0.667 at 35 degrees, s = 0.567 kN/m2 of plan area."),
    ("din-en-1991-1-4", "DIN EN 1991-1-4:2010 with National Annex, Wind actions on structures (free-standing canopy roofs; noted, not posed)."),
    ("din-en-16139", "DIN EN 16139:2013 Furniture - Strength, durability and safety - Requirements for non-domestic seating, with the test loads of DIN EN 1728:2012; a seated adult is taken as 75 kg."),
    ("din-18040-3", "DIN 18040-3:2014 Barrier-free construction - Public circulation areas and open spaces: seat heights of 0.45 to 0.48 m, clear headroom of at least 2.25 m on paths (the wall plate stands 2.20 m over the plinth, the eave 2.02 m)."),
    ("din-18065", "DIN 18065:2020 Stairs in buildings and the Musterbauordnung, section 38: openings of railings at most 120 mm wide where children are expected (balusters 35 mm at 120 mm centres leave 85 mm)."),
    ("din-en-131-1", "DIN EN 131-1:2019 Ladders - Part 1: Terms, types, functional sizes (leaning ladder set at 65 to 75 degrees; user of 100 kg at most; a two-part aluminium ladder of 12 kg is assumed for the roof inspection)."),
    ("din-en-988", "DIN EN 988:1996 Zinc and zinc alloys - Specification for rolled flat products for building (titanium zinc sheet 0.7 mm, 7.14 kg/dm3, about 5 kg/m2) and DIN EN ISO 1461:2022 for the hot-dip galvanised post shoes."),
    ("din-en-206", "DIN EN 206:2021 Concrete - Specification, performance, production and conformity (C25/30, exposure class XF1 for an outdoor slab; plain concrete 2300 kg/m3)."),
    ("iso-10456-2007", "DIN EN ISO 10456:2010 Building materials and products - Hygrothermal properties (softwood timber 500 to 600 kg/m3: 0.13 W/(m K), 1600 J/(kg K); concrete 2300 kg/m3: 1.6 W/(m K), 1000 J/(kg K); zinc 7200 kg/m3, 110 W/(m K), 380 J/(kg K); steel 50 W/(m K), 450 J/(kg K))."),
    ("incropera-2018", "Incropera, F. P., DeWitt, D. P., Bergman, T. L., Lavine, A. S. (2018). Fundamentals of Heat and Mass Transfer, 8th ed., Wiley, appendix A: emissivities of wood (0.82 to 0.92), concrete (0.88 to 0.93) and weathered zinc and galvanised sheet (0.23 to 0.28), solar absorptivities of weathered galvanised metal (about 0.65 to 0.8)."),
    ("feist-hon-1984", "Feist, W. C. and Hon, D. N.-S. (1984). Chemistry of weathering and protection. In: Rowell, R. (ed.), The Chemistry of Solid Wood, Advances in Chemistry 207, American Chemical Society: unprotected wood greys within one to two years and erodes about 6 mm per century (softwood); the grey surface is darker and rougher than the fresh one."),
    ("oke-2017", "Oke, T. R., Mills, G., Christen, A., Voogt, J. A. (2017). Urban Climates, Cambridge University Press: albedo and emissivity of roofs, wood, concrete and vegetated surfaces (moss and short vegetation: albedo about 0.2, emissivity 0.95 to 0.98)."),
    ("pavilion-catalogue-typical", "Catalogue-typical data of German municipal park pavilions and gazebos of solid larch (types, not brands): octagonal plans of 3.5 to 5 m across the flats, eight posts 12/12 to 16/16 cm on galvanised post shoes, wall plates 14/18 cm with knee braces 8/10 cm, hip and common rafters 8/16 to 8/18 cm on a king post, 24 mm boarding, three-layer larch shingles at 30 to 40 degrees, benches 0.45 m high between the posts with a balustrade 0.9 to 1.0 m high; masses of 1.2 to 2 t without the foundation."),
]

MATERIALS = [
    {"id": "larch-weathered", "title": t("Weathered larch of the frame (greyed, checked)", "Verwitterte Lärche des Gerüsts (vergraut, rissig)"), "emissivity": 0.9, "solarAbsorptivity": 0.72, "densityKgM3": 590.0, "conductivityWmK": 0.13, "specificHeatJKgK": 1600, "elasticModulusPa": 11000000000, "strengthPa": 24000000, "source": "authored-estimate", "reference": "feist-hon-1984"},
    {"id": "larch-sheltered", "title": t("Sheltered larch under the roof (darkened, dry)", "Geschützte Lärche unter dem Dach (nachgedunkelt, trocken)"), "emissivity": 0.9, "solarAbsorptivity": 0.6, "densityKgM3": 590.0, "conductivityWmK": 0.13, "specificHeatJKgK": 1600, "elasticModulusPa": 11000000000, "strengthPa": 24000000, "source": "literature", "reference": "holzatlas-laerche"},
    {"id": "larch-worn", "title": t("Seat boards worn smooth by use", "Vom Gebrauch glatt gesessene Sitzbretter"), "emissivity": 0.88, "solarAbsorptivity": 0.62, "densityKgM3": 590.0, "conductivityWmK": 0.13, "specificHeatJKgK": 1600, "elasticModulusPa": 11000000000, "strengthPa": 24000000, "source": "authored-estimate", "reference": "feist-hon-1984"},
    {"id": "shingle-weathered", "title": t("Silver-grey larch shingles, eroded and cupped", "Silbergraue Lärchenschindeln, abgewittert und geschüsselt"), "emissivity": 0.9, "solarAbsorptivity": 0.76, "densityKgM3": 590.0, "conductivityWmK": 0.13, "specificHeatJKgK": 1600, "source": "authored-estimate", "reference": "feist-hon-1984"},
    {"id": "shingle-fresh", "title": t("Fresh larch shingles of the repair patch", "Frische Lärchenschindeln des Flickens"), "emissivity": 0.88, "solarAbsorptivity": 0.5, "densityKgM3": 590.0, "conductivityWmK": 0.13, "specificHeatJKgK": 1600, "source": "literature", "reference": "holzatlas-laerche"},
    {"id": "moss", "title": t("Moss cushions, moist", "Moospolster, feucht"), "emissivity": 0.96, "solarAbsorptivity": 0.8, "densityKgM3": 250.0, "conductivityWmK": 0.1, "specificHeatJKgK": 2500, "source": "authored-estimate", "reference": "oke-2017"},
    {"id": "zinc-weathered", "title": t("Titanium zinc with grey patina", "Titanzink mit grauer Patina"), "emissivity": 0.28, "solarAbsorptivity": 0.68, "densityKgM3": 7140.0, "conductivityWmK": 110, "specificHeatJKgK": 390, "source": "literature", "reference": "incropera-2018"},
    {"id": "steel-galvanised", "title": t("Hot-dip galvanised steel of the post shoes, dull", "Feuerverzinkter Stahl der Pfostenschuhe, matt"), "emissivity": 0.28, "solarAbsorptivity": 0.68, "densityKgM3": 7850.0, "conductivityWmK": 50, "specificHeatJKgK": 450, "elasticModulusPa": 210000000000, "strengthPa": 235000000, "source": "literature", "reference": "incropera-2018"},
    {"id": "concrete-weathered", "title": t("Weathered concrete of the plinth", "Verwitterter Beton der Bodenplatte"), "emissivity": 0.92, "solarAbsorptivity": 0.7, "densityKgM3": 2300.0, "conductivityWmK": 1.6, "specificHeatJKgK": 1000, "elasticModulusPa": 31000000000, "strengthPa": 25000000, "source": "literature", "reference": "iso-10456-2007"},
]

TAGS = [("used", "used", "gebraucht"), ("park", "park", "Park"), ("public-space", "public space", "öffentlicher Raum"), ("seating", "seating", "Sitzmöbel"), ("garden", "garden", "Garten"), ("shelter", "shelter", "Unterstand"), ("component", "component", "Bauteil"), ("structural", "structural", "tragend"),
        ("pavilion", "pavilion", "Pavillon"), ("octagonal", "octagonal", "achteckig"), ("timber", "timber", "Holz"), ("larch", "larch", "Lärche"), ("softwood", "softwood", "Nadelholz"), ("roof", "roof", "Dach"), ("shingle-roof", "shingle roof", "Schindeldach"), ("bench", "bench", "Bank"),
        ("concrete", "concrete", "Beton"), ("galvanised", "galvanised", "verzinkt"), ("weathered", "weathered", "verwittert"), ("moss", "moss", "Moos"), ("carved-initials", "carved initials", "eingeritzte Initialen"), ("graffiti", "graffiti", "Graffiti")]


def layer(lid, en, de, kind, material, thickness, conductivity, capacity, source="literature", reference="iso-10456-2007"):
    """🧅️ One thermal layer with its resistance from thickness and conductivity."""
    return {"id": lid, "title": t(en, de), "kind": kind, "material": material, "thicknessM": thickness, "resistanceM2KW": round(thickness / conductivity, 6), "heatCapacityJM2K": capacity, "source": source, "reference": reference}


def regions(probe):
    """🌡️ The thermal regions: every exposed surface with its material, layer and outer area."""
    def region(rid, en, de, material, length, geometry, sky, layers, capacity, source, reference, hidden=None):
        out = {"id": rid, "title": t(en, de), "kind": "surface", "model": "passive", "material": material, "areaM2": 1000.0 if probe else AREAS[rid], "characteristicLengthM": length, "geometry": geometry, "skyViewFactor": sky, "layers": layers, "heatCapacityJM2K": capacity, "source": source, "reference": reference}
        if hidden:
            out["hidden"] = hidden
        return out
    return [
        region("roof-shingles", "Weathered shingle covering with hip shingles", "Verwitterte Schindeldeckung mit Gratschindeln", "shingle-weathered", 2.9, "horizontal-plate-up", 0.85, [layer("shingle-covering", "Three-layer larch shingles, 30 mm", "Dreilagige Lärchenschindeln, 30 mm", "timber", "shingle-weathered", 0.03, 0.13, 21050)], 21050, "authored-estimate", "feist-hon-1984"),
        region("fresh-shingles", "Fresh shingle patch on the south-west side", "Frischer Schindelflicken auf der Südwestseite", "shingle-fresh", 0.65, "horizontal-plate-up", 0.85, [layer("fresh-shingle-covering", "Fresh larch shingles, 16 mm proud of the old covering", "Frische Lärchenschindeln, 16 mm über der alten Deckung", "timber", "shingle-fresh", 0.016, 0.13, 15104)], 15104, "literature", "din-68119"),
        region("roof-moss", "Moss cushions on the north sides", "Moospolster auf den Nordseiten", "moss", 0.8, "horizontal-plate-up", 0.85, [layer("moss-cushion", "Moist moss cushion, 25 mm", "Feuchtes Moospolster, 25 mm", "fur", "moss", 0.025, 0.1, 13500, "authored-estimate", "oke-2017")], 13500, "authored-estimate", "oke-2017"),
        region("roof-underside", "Boarding, rafters and king post seen from below", "Schalung, Sparren und Kaiserstiel von unten", "larch-sheltered", 2.5, "horizontal-plate-down", 0.0, [layer("boarding", "Larch boarding, 24 mm", "Lärchenschalung, 24 mm", "timber", "larch-sheltered", 0.024, 0.13, 21050)], 21050, "literature", "holzatlas-laerche"),
        region("timber-frame", "Greyed frame: posts, plates, braces, bench frames, rails, balusters, finial", "Vergrautes Gerüst: Pfosten, Rähme, Kopfbänder, Bankgestelle, Riegel, Stäbe, Spitze", "larch-weathered", 0.14, "vertical-plate", 0.3, [layer("frame-timber", "Solid larch, outer 22 mm active within an hour", "Massive Lärche, äußere 22 mm in einer Stunde aktiv", "timber", "larch-weathered", 0.035, 0.13, 21050)], 21050, "authored-estimate", "feist-hon-1984"),
        region("seat-boards", "Seat boards worn smooth", "Glatt gesessene Sitzbretter", "larch-worn", 0.4, "horizontal-plate-up", 0.1, [layer("seat-board", "Larch seat board, 45 mm", "Lärchen-Sitzbrett, 45 mm", "timber", "larch-worn", 0.045, 0.13, 21050)], 21050, "authored-estimate", "feist-hon-1984"),
        region("metal-fittings", "Zinc apex cap and galvanised post shoes", "Zinkhaube und verzinkte Pfostenschuhe", "zinc-weathered", 0.3, "vertical-plate", 0.6, [], 1949, "literature", "incropera-2018"),
        region("plinth", "Concrete plinth, worn at the entrance", "Betonplatte, am Eingang abgelaufen", "concrete-weathered", 4.4, "horizontal-plate-up", 0.1, [layer("plinth-concrete", "Plain concrete slab, 100 mm above ground", "Unbewehrte Betonplatte, 100 mm über Gelände", "masonry", "concrete-weathered", 0.1, 1.6, 115000)], 115000, "literature", "iso-10456-2007"),
    ]


FEET = [f"foot-{j}" for j in SIDES]


def binding(sun_roof, sun_frame, wet=None, seat_contact=None, snow=False):
    """🌤️ The region states of a pose."""
    out = {
        "roof-shingles": {"exposedFraction": 0.08 if snow else 1.0, "sunlitFraction": sun_roof},
        "fresh-shingles": {"exposedFraction": 0.08 if snow else 1.0, "sunlitFraction": min(1.0, sun_roof * 1.6)},
        "roof-moss": {"exposedFraction": 0.08 if snow else 1.0, "sunlitFraction": round(sun_roof * 0.2, 3)},
        "roof-underside": {"exposedFraction": 1.0, "sunlitFraction": 0.0},
        "timber-frame": {"exposedFraction": 1.0, "sunlitFraction": sun_frame},
        "seat-boards": {"exposedFraction": 1.0, "sunlitFraction": round(sun_frame * 0.5, 3)},
        "metal-fittings": {"exposedFraction": 0.9, "sunlitFraction": round(sun_roof * 0.8, 3), "contact": {"fraction": 0.1, "tempC": 2 if snow else 22}},
        "plinth": {"exposedFraction": 0.6, "sunlitFraction": round(sun_frame * 0.6, 3), "contact": {"fraction": 0.4, "tempC": 3 if snow else 18}},
    }
    if snow:
        for rid in ("roof-shingles", "fresh-shingles", "roof-moss"):
            out[rid]["contact"] = {"fraction": 0.92, "tempC": 0}
    if wet is not None:
        for rid in ("roof-shingles", "fresh-shingles", "roof-moss"):
            out[rid]["wettedness"] = wet
    if seat_contact:
        out["seat-boards"] = {"exposedFraction": 0.8, "sunlitFraction": 0.0, "contact": {"fraction": 0.2, "tempC": 30}}
    return {"regions": out, "emitters": {}}


SITTERS = [1, 2, 4, 5, 7]
SNOW_N = round(0.567 * 1000 * A_EAVE ** 2 * T225, 1)


def poses(finial_kg):
    """🧍️ The poses: in service, roof inspection, shelter with sitters, winter snow, and the key of the ladder set against the eave."""
    ladder = {"id": "ladder-lean", "kind": "equipment", "title": t("Depot ladder with a worker of 85 kg leaning on the eave of the entrance side", "Bauhofleiter mit einem 85 kg schweren Mitarbeiter, an die Traufe der Eingangsseite gelehnt"), "anchor": "ladder-rest", "fxN": -249.0, "fyN": -62.0, "source": "authored-estimate", "reference": "din-en-131-1"}
    carry = {"id": "cap-carry", "kind": "carried", "title": t("Worker carrying the lifted cap and finial", "Mitarbeiter trägt die abgehobene Haube mit Spitze"), "anchor": "cap-hold", "fxN": 0, "fyN": round(finial_kg * G, 1), "source": "authored-estimate"}
    sitters = [{"id": f"sitter-{k}", "kind": "occupant", "title": t(f"Seated adult on the bench of side {k + 1} (75 kg)", f"Sitzender Erwachsener auf der Bank der Seite {k + 1} (75 kg)"), "anchor": f"seat-{k}", "fxN": 0, "fyN": -735.5, "source": "authored-estimate", "reference": "din-en-16139"} for k in SITTERS]
    lean_n = az(45 * 3, 1.0, 0, 0)
    lean = {"id": "rail-lean", "kind": "occupant", "title": t("Visitor leaning back against the top rail of side 4", "Besucher lehnt sich an den oberen Riegel der Seite 4"), "anchor": "rail-hold", "fxN": round(150 * lean_n[0], 1), "fyN": -40.0, "fzN": round(150 * lean_n[2], 1), "source": "authored-estimate", "reference": "din-en-1991-1-1"}
    snow = [{"id": f"snow-{k}", "kind": "snow", "title": t(f"Snow on roof side {k + 1} (0.567 kN/m2 on 2.49 m2 of plan)", f"Schnee auf Dachseite {k + 1} (0,567 kN/m2 auf 2,49 m2 Grundriss)"), "bone": f"roof-{k}", "x": 0.0, "y": 0.0, "fxN": 0, "fyN": -SNOW_N, "source": "literature", "reference": "din-en-1991-1-3"} for k in SIDES]
    return [
        {"id": "in-service", "title": t("In service", "Im Betrieb"), "description": t("The empty pavilion on its plinth at a summer noon: the south sides of the shingle roof in full sun, the mossy north sides and everything under the roof in shade.", "Der leere Pavillon auf seiner Bodenplatte an einem Sommermittag: die Südseiten des Schindeldachs in voller Sonne, die bemoosten Nordseiten und alles unter dem Dach im Schatten."), "bones": {}, "ground": "authored", "contacts": FEET, "thermal": binding(0.55, 0.2), "loads": []},
        {"id": "maintenance", "title": t("Maintenance: roof inspection", "Wartung: Dachkontrolle"), "description": t("The municipal depot has set a ladder against the eave of the entrance side; the worker has climbed to the apex, drawn the two copper nails and lifted the zinc cap with its finial 0.4 m to look at the king post head and the hip shingles.", "Der Bauhof hat eine Leiter an die Traufe der Eingangsseite gestellt; der Mitarbeiter ist zur Spitze gestiegen, hat die zwei Kupfernägel gezogen und die Zinkhaube mit Spitze 0,4 m angehoben, um Kaiserstielkopf und Gratschindeln zu prüfen."), "bones": {"finial": {"dy": 0.4}}, "ground": "authored", "contacts": FEET, "thermal": binding(0.5, 0.2), "loads": [ladder, carry]},
        {"id": "in-use", "title": t("In use: shelter with sitters", "In Gebrauch: Unterstand mit Sitzenden"), "description": t("A summer shower: five adults sit on the benches under the dripping roof and a sixth visitor leans against the top rail of side 4.", "Ein Sommerschauer: fünf Erwachsene sitzen auf den Bänken unter dem tropfenden Dach und ein sechster Besucher lehnt am oberen Riegel der Seite 4."), "bones": {}, "ground": "authored", "contacts": FEET, "thermal": binding(0.0, 0.0, wet=1.0, seat_contact=True), "loads": sitters + [lean]},
        {"id": "winter-snow", "title": t("Winter: snow on the roof", "Winter: Schnee auf dem Dach"), "description": t("A snow cover of 0.567 kN/m2 of plan area (zone 2, 35 degrees) lies on the eight roof sides; overcast, no sun, nobody under the roof.", "Eine Schneedecke von 0,567 kN/m2 Grundrissfläche (Zone 2, 35 Grad) liegt auf den acht Dachseiten; bedeckt, keine Sonne, niemand unter dem Dach."), "bones": {}, "ground": "authored", "contacts": FEET, "thermal": binding(0.0, 0.0, snow=True), "loads": snow},
        {"id": "ladder-set", "key": True, "title": t("Ladder set against the eave", "Leiter an die Traufe gestellt"), "description": t("Key of the inspection clip: the ladder leans on the eave and carries the worker, the cap is still nailed down.", "Schlüssel des Kontrollclips: die Leiter lehnt an der Traufe und trägt den Mitarbeiter, die Haube ist noch aufgenagelt."), "bones": {}, "ground": "authored", "contacts": FEET, "thermal": binding(0.5, 0.2), "loads": [ladder]},
    ]


def clips():
    """🎞️ The clips: the roof inspection of the depot and a shower with visitors taking shelter."""
    spans = lambda d: [{"anchor": f, "fromS": 0, "toS": d} for f in FEET]
    wet = lambda rid: {"target": f"region:{rid}:wettedness", "ease": "smooth", "keys": [{"t": 0, "v": 0.0}, {"t": 6, "v": 0.0}, {"t": 12, "v": 1.0}, {"t": 30, "v": 1.0}]}
    return [
        {"id": "roof-inspection", "title": t("Roof inspection by the depot", "Dachkontrolle durch den Bauhof"), "description": t("The worker sets the ladder against the eave of the entrance side, climbs to the apex, draws the nails of the zinc cap and lifts it with the finial 0.4 m off the king post.", "Der Mitarbeiter stellt die Leiter an die Traufe der Eingangsseite, steigt zur Spitze, zieht die Nägel der Zinkhaube und hebt sie mit der Spitze 0,4 m vom Kaiserstiel."),
         "durationS": 24, "fps": 30, "loop": False, "rootMotion": "none", "keys": [{"t": 0, "pose": "in-service", "ease": "smooth"}, {"t": 4, "pose": "ladder-set", "ease": "smooth"}, {"t": 14, "pose": "ladder-set", "ease": "smooth"}, {"t": 20, "pose": "maintenance", "ease": "smooth"}, {"t": 24, "pose": "maintenance", "ease": "smooth"}],
         "contacts": spans(24), "phases": [{"id": "ladder", "fromS": 0, "toS": 4, "title": t("Ladder set", "Leiter gestellt")}, {"id": "climb", "fromS": 4, "toS": 14, "title": t("Climb and nails drawn", "Aufstieg und Nägel gezogen")}, {"id": "lift", "fromS": 14, "toS": 24, "title": t("Cap lifted", "Haube abgehoben")}],
         "events": [{"t": 4, "kind": "load-on", "title": t("Ladder leans on the eave", "Leiter lehnt an der Traufe"), "target": "ladder-lean"}, {"t": 14, "kind": "load-on", "title": t("Worker takes the cap", "Mitarbeiter fasst die Haube"), "target": "cap-carry"}, {"t": 20, "kind": "motion", "title": t("Cap clear of the king post", "Haube frei vom Kaiserstiel")}], "tracks": []},
        {"id": "shower-shelter", "title": t("Shelter from a summer shower", "Unterstand im Sommerschauer"), "description": t("Clouds cover the sun, the first drops darken the shingles and five visitors sit down on the benches one after the other while a sixth leans against the rail.", "Wolken verdecken die Sonne, die ersten Tropfen färben die Schindeln dunkel und fünf Besucher setzen sich nacheinander auf die Bänke, während ein sechster am Riegel lehnt."),
         "durationS": 30, "fps": 30, "loop": False, "rootMotion": "none", "keys": [{"t": 0, "pose": "in-service", "ease": "smooth"}, {"t": 6, "pose": "in-service", "ease": "smooth"}, {"t": 18, "pose": "in-use", "ease": "smooth"}, {"t": 30, "pose": "in-use", "ease": "smooth"}],
         "contacts": spans(30), "phases": [{"id": "clouding", "fromS": 0, "toS": 6, "title": t("Clouds gather", "Wolken ziehen auf")}, {"id": "rain", "fromS": 6, "toS": 30, "title": t("Rain, visitors take shelter", "Regen, Besucher stellen sich unter")}],
         "events": [{"t": 6, "kind": "thermal", "title": t("First drops on the shingles", "Erste Tropfen auf den Schindeln")}, {"t": 9, "kind": "load-on", "title": t("First visitor sits down", "Erster Besucher setzt sich"), "target": "sitter-1"}, {"t": 18, "kind": "load-on", "title": t("All five seated, one leaning", "Alle fünf sitzen, einer lehnt"), "target": "rail-lean"}],
         "tracks": [wet("roof-shingles"), wet("fresh-shingles"), wet("roof-moss")]},
    ]


def anchors():
    """📍️ The anchors: eight plinth contacts under the posts and the points where ladder, hands, sitters and a leaning visitor act."""
    out = []
    for j in SIDES:
        x, _, z = az(22.5 + 45 * j, R_POST, 0, 0)
        out.append({"id": f"foot-{j}", "bone": "slab", "x": r5(x), "y": 0.0, "z": r5(z), "kind": "contact", "title": t(f"Plinth bottom on the sub-base under post {j + 1}", f"Plattenunterseite auf dem Unterbau unter Pfosten {j + 1}"), "support": "contact", "normalDeg": 90, "footprintLengthM": 0.8, "footprintWidthM": 0.8, "frictionCoefficient": 0.6})
    for k in BENCHES:
        out.append({"id": f"seat-{k}", "bone": f"bench-{k}", "x": 0.0, "y": 0.0, "kind": "load", "title": t(f"Middle of the seat of side {k + 1}", f"Sitzmitte der Seite {k + 1}")})
    lx, ly, lz = BONES["roof-0"].local(az(0, A_EAVE, 0.3, Y_EAVE))
    out.append({"id": "ladder-rest", "bone": "roof-0", "x": r5(lx), "y": r5(ly), "z": r5(lz), "kind": "load", "title": t("Eave of the entrance side where the depot ladder leans", "Traufe der Eingangsseite, an der die Bauhofleiter lehnt")})
    out.append({"id": "cap-hold", "bone": "finial", "x": 0.0, "y": 0.1, "kind": "load", "title": t("Neck of the finial where the worker holds the lifted cap", "Hals der Spitze, an dem der Mitarbeiter die abgehobene Haube hält")})
    out.append({"id": "rail-hold", "bone": "rail-3", "x": 0.0, "y": 0.0, "kind": "load", "title": t("Top rail of side 4 where a visitor leans", "Oberer Riegel der Seite 4, an dem ein Besucher lehnt")})
    return out


def masses(parts):
    """⚖️ Sets the mass of every bone from the volumes and densities of its 1:50 parts and returns the total."""
    total = 0.0
    for b in BONES.values():
        own = [p for p in parts if p.bone == b.id and "body" in p.lists]
        if not own:
            continue
        kg = [(p.kg if p.kg is not None else p.volume() * DENSITY[p.material], p.centre()) for p in own]
        m = sum(k for k, _ in kg)
        com = b.local(tuple(sum(k * c[i] for k, c in kg) / m for i in range(3)))
        timber = all(p.material.startswith("larch") or p.material.startswith("shingle") or p.material == "moss" for p in own)
        b.mass = {"kg": round(m, 3), "comX": r5(com[0]), "comY": r5(com[1]), "distribution": "point", "source": "literature" if timber else "authored-estimate", "reference": "holzatlas-laerche" if timber else "pavilion-catalogue-typical"}
        b.com = b.local(max(kg, key=lambda e: e[0])[1])
        total += round(m, 3)
    return round(total, 3)


MASS_BONES = {"50": lambda b: not b.startswith("balusters"), "100": lambda b: not b.startswith("balusters"), "200": lambda b: b.split("-")[0] in ("slab", "post", "beam", "roof", "king"), "500": lambda b: b.split("-")[0] in ("slab", "roof", "king")}


def volume_of(scale, parts):
    """🧊️ The three solid lists of one scale."""
    body = [p.solid() for p in parts if "body" in p.lists]
    thermal = []
    for p in parts:
        if "body" in p.lists:
            thermal.append({"id": f"th-{p.id}", "of": p.id, "region": p.region})
        else:
            own = p.solid()
            own["region"] = p.region
            thermal.append(own)
    structure = [{"id": f"m-{p.id}", "of": p.id, "member": p.bone, "part": p.st} for p in parts if p.st and "structure" in p.lists and "body" in p.lists]
    thick = {"50": 0.02, "100": 0.03, "200": 0.04, "500": 0.075}[scale]
    pad = {"50": 0.3, "100": 0.4, "200": 0.5, "500": 0.6}[scale]
    for j in SIDES:
        structure.append({"id": f"joint-plate-{j}", "kind": "box", "bone": f"post-{j}", "material": "larch-weathered", "role": "detail", "tone": 0.5, "size": [thick, 0.14, 0.14], "transform": {"translation": [r5(PLATE_Y - POST_FOOT - thick / 2), 0, 0]}, "member": f"post-{j}", "part": "joint"})
        x, _, z = az(22.5 + 45 * j, R_POST, 0, 0)
        structure.append({"id": f"support-foot-{j}", "kind": "box", "bone": "slab", "material": "concrete-weathered", "role": "ground", "tone": 0.2, "size": [pad, thick, pad], "transform": {"translation": [r5(x), r5(thick / 2), r5(z)]}, "member": "slab", "part": "support", "anchor": f"foot-{j}"})
    radius = {"50": 0.03, "100": 0.04, "200": 0.05, "500": 0.075}[scale]
    for b in BONES.values():
        if b.mass and MASS_BONES[scale](b.id):
            material = "concrete-weathered" if b.id == "slab" else "larch-weathered"
            structure.append({"id": f"mass-{b.id}", "kind": "ellipsoid", "bone": b.id, "material": material, "role": "detail", "tone": 0.3, "radii": [radius, radius, radius], "transform": {"translation": [r5(c) for c in b.com]}, "member": b.id, "part": "mass"})
    return {"status": "authored", "denominator": int(scale), "body": body, "thermal": thermal, "structure": structure, "decisions": VOLUME_DECISIONS[scale]}


def representation_of(scale, parts):
    """🗺️ The three drawings of one scale."""
    geometry = {}
    for view in ("elevation", "front", "plan"):
        shapes = shapes_of(parts, view, SHAPE_PEN[scale])
        if view != "plan":
            shapes.insert(0, ground_line(view, 3.4))
        geometry[view] = shapes + traces(scale, view)
    lo, hi = RANGES[scale]
    return {"status": "authored", "denominator": int(scale), "validRange": {"minDenominator": lo, "maxDenominator": hi}, "pens": PENS[scale], "hatches": hatches(scale), "geometry": geometry, "decisions": DRAWING_DECISIONS[scale]}


def extents(parts):
    """📦️ The bounding box of the body of a scale."""
    pts = [q for p in parts if "body" in p.lists for c in p.copies() for q in c]
    return [(min(q[i] for q in pts), max(q[i] for q in pts)) for i in range(3)]


def main():
    """🚀️ Builds the rig, the four models, the drawings and the document."""
    probe = "--probe" in sys.argv
    build_rig()
    models = {"50": model_50(), "100": model_100(), "200": model_200(), "500": model_500()}
    total = masses(models["50"])
    box = extents(models["50"])
    asset = {
        "id": "used-park-pavilion", "category": "components", "title": t("Used Park Pavilion", "Gebrauchter Parkpavillon"), "summary": SUMMARY,
        "tags": [{"id": i, "title": t(en, de)} for i, en, de in TAGS],
        "provenance": with_source_statement({"author": "Semio staffage content (used and reclaimed completion)", "method": "handcrafted", "created": "2026-12-23", "references": [{"id": i, "citation": c} for i, c in REFERENCES], "notes": NOTES}),
        "dimensions": {"heightM": r5(box[1][1]), "widthM": r5(box[0][1] - box[0][0]), "depthM": r5(box[2][1] - box[2][0]), "massKg": total},
        "materials": MATERIALS,
        "rig": {"kind": "structural", "root": "ground", "bones": [b.json() for b in BONES.values()]},
        "anchors": anchors(),
        "representations": {s: representation_of(s, models[s]) for s in models},
        "symbols": [],
        "poses": poses(BONES["finial"].mass["kg"]),
        "clips": clips(),
        "thermal": {"environment": {"airTempC": 27, "meanRadiantTempC": 27, "skyTempC": 12, "groundTempC": 24, "relativeHumidity": 0.45, "windMS": 1.5, "windDirectionDeg": 200, "solarWM2": 800, "diffuseFraction": 0.2, "pressurePa": 101325}, "passengers": [], "operating": [], "regions": regions(probe), "emitters": [], "assumptions": THERMAL_ASSUMPTIONS},
        "structure": {"gravityMS2": G, "dynamics": "quasi-static", "supports": FEET, "assumptions": STRUCTURE_ASSUMPTIONS, "clinical": False},
        "volumes": {s: volume_of(s, models[s]) for s in models},
        "presentation": {"defaultPose": "in-service", "defaultClip": "shower-shelter", "defaultScale": 50},
        "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
        "completion": "authored",
    }
    with open(os.path.join(HERE, "🔣️.json"), "w", encoding="utf-8") as f:
        json.dump({"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset}, f, ensure_ascii=False)
        f.write("\n")
    print("[DEBUG] dimensions", asset["dimensions"], "apex", round(Y_APEX, 4))
    for b in BONES.values():
        if b.mass and b.id.split("-")[-1] in ("slab", "king", "finial", "0", "1"):
            print("[DEBUG] mass", b.id, b.mass["kg"])
    for s, parts in models.items():
        v = asset["volumes"][s]
        print("[DEBUG] 1:" + s, "body", len(v["body"]), "thermal", len(v["thermal"]), "structure", len(v["structure"]), "shapes", {k: len(g) for k, g in asset["representations"][s]["geometry"].items()}, "box", [[round(a, 3), round(b, 3)] for a, b in extents(parts)])


if __name__ == "__main__":
    main()
