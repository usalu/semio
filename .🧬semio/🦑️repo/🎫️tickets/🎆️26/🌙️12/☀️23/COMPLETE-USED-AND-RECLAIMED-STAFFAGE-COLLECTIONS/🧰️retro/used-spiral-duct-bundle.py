"""🌀️ Retro: used spiral duct bundle, a strapped pyramid of teal, burnt-orange and mustard rings with dark crescents in their bores and cream barber-pole seams, beside it a mustard run with an orange bend, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/used-spiral-duct-bundle.md
"""
import math
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, arc, decisions, pts, r4, r5
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-24"

SLUG, FOLDER = "used-spiral-duct-bundle", "🧱️components/used-spiral-duct-bundle"
BA, BB_, BU, RU, TR, FO, FA, FB = "bearer-a", "bearer-b", "bundle", "run", "truck", "fork", "frame-a", "frame-b"
ZINC, PET, TAPE, STEEL, WOOD = "galvanised-steel-white-rust", "pet-strap", "sealing-tape", "painted-truck-steel", "yard-softwood"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
AXIS = {"315-left": (.5162, .2381), "315-middle": (.2, .2381), "315-right": (-.1162, .2381), "250-left": (.3581, .4736), "250-right": (.0419, .4736), "160-apex": (.2, .6056), "run": (-.4639, .1605)}
R3, R2, R1 = .1581, .1255, .0805
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used spiral duct bundle: six open ducts stacked as teal, burnt-orange and mustard rings, dark crescents in their bores, cream barber-pole seams with a stretched lead, two brown-black straps, a mustard run with a burnt-orange bend and brown-black ring hangers, a brown-black winch truck with mustard tines and two timber frames in swapped inks.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig des gebrauchten Wickelfalzrohrbündels gezeichnet: sechs offene Rohre, gestapelt als Ringe in Petrol, Gebranntorange und Senfgelb, dunkle Sicheln in ihren Öffnungen, cremefarbene Falze wie an einer Barbierstange mit gestreckter Steigung, zwei braunschwarze Bänder, ein senfgelber Strang mit gebranntorangem Bogen und braunschwarzen Rohrschellen, ein braunschwarzer Windenstapler mit senfgelben Zinken und zwei Holzrahmen mit getauschten Farben."}


def order(near, ahead, up):
    """🧭️ Paint order of a part: the side elevation is seen from -z, the front from +x, the plan from above."""
    return (2 - near, ahead, up)


def lift(z, d):
    """🔼️ The same paint order a touch nearer in every view."""
    return tuple(v + d for v in z)


def quad(a0, b0, a1, b1):
    """▭ The four corners of a rectangle."""
    return [(a0, b0), (a1, b0), (a1, b1), (a0, b1)]


def loops(*outlines):
    """🖼️ Closed outlines as path data; every second one is a hole and runs the other way."""
    return " ".join("M" + " L".join(f"{r4(a)} {r4(b)}" for a, b in (line if i % 2 == 0 else line[::-1])) + " Z" for i, line in enumerate(outlines))


def round_(c, r, n):
    """⭕️ A circle (left, up) about a duct axis."""
    return arc(*c, r, r, n=n)


def crescent(c, r0, r1, n):
    """🌙️ The dark skin under the crown of a bore; the floor keeps the ink of the sheet, so the opening shows its depth."""
    return arc(*c, r0, r0, -15, 195, n) + arc(*c, r1, r1, 195, -15, n)


def hoop(t, n):
    """🎗️ The taut outline round the six ducts, t outside them: five arcs between the tangent angles 40.5, 62.8, 117.2 and 139.5 degrees."""
    a, b, c, d, e = (AXIS[k] for k in ("315-left", "250-left", "160-apex", "250-right", "315-right"))
    return arc(*a, R3 + t, R3 + t, -90, 40.5, 2 * n) + arc(*b, R2 + t, R2 + t, 40.5, 62.8, max(1, n // 4)) + arc(*c, R1 + t, R1 + t, 62.8, 117.2, max(2, n // 2)) + arc(*d, R2 + t, R2 + t, 117.2, 139.5, max(1, n // 4)) + arc(*e, R3 + t, R3 + t, 139.5, 270, 2 * n)


def flank(depth):
    """🥊️ The dent in the flank of the right DN 315, 0.50 m long, deepest at 155 degrees."""
    return lambda x, deg: depth * math.cos(math.pi * (x - 1.3) / .5) ** 2 * math.exp(-((deg % 360 - 155) / 28) ** 2) if 1.05 < x < 1.55 else 0.0


def knock(depth):
    """🔨️ The knocked-in end of the right DN 250, deepest at the rim at 130 degrees."""
    return lambda x, deg: depth * ((x - 2.7) / .3) ** 2 * math.exp(-((deg % 360 - 130) / 35) ** 2) if x > 2.7 else 0.0


class Yard(Fig):
    """🧰️ The drawing board with the cuts of round sheet-metal work: section along the asset, lid, bent sheet, duct with a dent, skin on a duct."""

    def drawn(self, id, bone, ink, z, elevation=None, front=None, plan=None, role="body"):
        """✏️ One figure given per view as world outlines (outline, hole, outline, hole, ...)."""
        o = self.rest[bone]["o"]
        for view, lines in (("elevation", elevation and [[(a - o[0], b - o[1]) for a, b in line] for line in elevation]), ("front", front), ("plan", plan)):
            if lines:
                figure = {"kind": "path", "d": loops(*lines)} if len(lines) > 1 else {"kind": "poly", "points": pts(lines[0], r4), "closed": True}
                self.shape((view,), {**self.base(id, bone, ink, z, role), **figure})

    def face(self, id, bone, outline, x0, x1, ink, material, z=None, hole=None):
        """🖼️ A cross-section (left, up) pushed along the asset from x0 to x1, with an optional opening."""
        o, w, h = self.rest[bone]["o"], [a for a, _ in outline], [b for _, b in outline]
        self.drawn(id, bone, ink, z or order(min(w), x1, max(h)), [quad(x0, min(h), x1, max(h))], [outline, hole] if hole else [outline], [quad(x0, min(w), x1, max(w))])
        turned = lambda line: pts([(b - o[1], a - o[2]) for a, b in line])
        self.solid(id, "extrude", bone, ink, material, "body", {"profile": turned(outline), "plane": "yz", "from": r5(x0 - o[0]), "to": r5(x1 - o[0]), **({"holes": [turned(hole)]} if hole else {})})

    def box(self, id, bone, x0, x1, y0, y1, z0, z1, ink, material, z=None):
        self.face(id, bone, quad(z0, y0, z1, y1), x0, x1, ink, material, z)

    def lid(self, id, bone, outline, y0, y1, ink, material, z=None, hole=None):
        """🪧️ A level plate with a world (ahead, left) outline and an optional opening."""
        o, x, w = self.rest[bone]["o"], [a for a, _ in outline], [b for _, b in outline]
        self.drawn(id, bone, ink, z or order(min(w), max(x), y1), [quad(min(x), y0, max(x), y1)], [quad(min(w), y0, max(w), y1)], [outline, hole] if hole else [outline])
        turned = lambda line: pts([(b - o[2], a - o[0]) for a, b in line])
        self.solid(id, "extrude", bone, ink, material, "body", {"profile": turned(outline), "plane": "zx", "from": r5(y0 - o[1]), "to": r5(y1 - o[1]), **({"holes": [turned(hole)]} if hole else {})})

    def sheet(self, id, bone, rows, closed, ink, material):
        """🕸️ A bent sheet through rows of (outer, inner) world point pairs, closed to a tube or open with two long edges."""
        o, m, n = self.rest[bone]["o"], len(rows), len(rows[0])
        spots = [pair[side] for side in (0, 1) for row in rows for pair in row]
        at = lambda side, s, k: (side * m + s) * n + k % n
        faces = []
        for s in range(m - 1):
            for k in range(n if closed else n - 1):
                faces += [(at(0, s, k), at(0, s, k + 1), at(0, s + 1, k + 1), at(0, s + 1, k)), (at(1, s, k), at(1, s + 1, k), at(1, s + 1, k + 1), at(1, s, k + 1))]
            if not closed:
                faces += [(at(0, s, 0), at(0, s + 1, 0), at(1, s + 1, 0), at(1, s, 0)), (at(0, s, n - 1), at(1, s, n - 1), at(1, s + 1, n - 1), at(0, s + 1, n - 1))]
        for k in range(n if closed else n - 1):
            faces += [(at(0, 0, k), at(1, 0, k), at(1, 0, k + 1), at(0, 0, k + 1)), (at(0, m - 1, k), at(0, m - 1, k + 1), at(1, m - 1, k + 1), at(1, m - 1, k))]
        triangles = [t for a, b, c, d in faces for t in ((a, b, c), (a, c, d))]
        if sum(kit.dot(spots[a], kit.cross(spots[b], spots[c])) for a, b, c in triangles) < 0:
            triangles = [(a, c, b) for a, b, c in triangles]
        self.solid(id, "polyhedron", bone, ink, material, "body", {"vertices": [[r5(v - w) for v, w in zip(p, o)] for p in spots], "triangles": [list(t) for t in triangles]})

    def duct(self, id, bone, key, r, wall, xs, sink, n, ink, z=None):
        """🧻️ A duct with a dent: rings at the hand-set stations xs, pushed in by sink(x, degrees)."""
        (zc, yc), turn_ = AXIS[key], [360 * k / n for k in range(n)]
        at = lambda x, deg, rr: (x, yc + (rr - sink(x, deg)) * math.sin(math.radians(deg)), zc + (rr - sink(x, deg)) * math.cos(math.radians(deg)))
        rows = [[(at(x, deg, r), at(x, deg, r - wall)) for deg in turn_] for x in xs]
        self.sheet(id, bone, rows, True, ink, ZINC)
        side = lambda axis: [[(x, max(p[0][axis] for p in row)) for x, row in zip(xs, rows)] + [(x, min(p[0][axis] for p in row)) for x, row in zip(xs[::-1], rows[::-1])]]
        bore = [(p[2], p[1]) for p in (at(xs[max(range(len(xs)), key=lambda i: sink(xs[i], deg))], deg, r - wall) for deg in turn_)]
        self.drawn(id, bone, ink, z or order(zc - r, xs[-1], yc + r), side(1), [round_((zc, yc), r, n), bore], side(2))

    def vault(self, id, bone, key, r, t, xs, sink, n):
        """🌘️ The dark skin under the crown of a dented duct."""
        (zc, yc), degs = AXIS[key], [-15 + 210 * k / n for k in range(n + 1)]
        at = lambda x, deg, rr: (x, yc + (rr - sink(x, deg)) * math.sin(math.radians(deg)), zc + (rr - sink(x, deg)) * math.cos(math.radians(deg)))
        rows = [[(at(x, deg, r), at(x, deg, r - t)) for deg in degs] for x in xs]
        self.sheet(id, bone, rows, False, BB, ZINC)
        self.drawn(id, bone, BB, order(zc - r, xs[-1] - .001, yc + r - .001), None, [[(p[0][2], p[0][1]) for p in rows[-1]] + [(p[1][2], p[1][1]) for p in rows[-1][::-1]]], None)

    def skin(self, id, bone, key, r, t, rows, ink, material, z, sink=lambda x, deg: 0.0):
        """🩹️ A thin skin on a duct through hand-set stations (degrees, from, to): seam, tape, bloom, shadow of a dent."""
        zc, yc = AXIS[key]
        at = lambda x, deg, rr: (x, yc + (rr - sink(x, deg)) * math.sin(math.radians(deg)), zc + (rr - sink(x, deg)) * math.cos(math.radians(deg)))
        self.sheet(id, bone, [[(at(x, deg, r + t), at(x, deg, r - .001)) for x in (a, b)] for deg, a, b in rows], False, ink, material)
        for view, axis, seen in (("elevation", 1, lambda deg: 90 <= deg % 360 <= 270), ("plan", 2, lambda deg: deg % 360 <= 180)):
            parts, part = [], []
            for row in rows + [None]:
                if row and seen(row[0]):
                    part.append(row)
                    continue
                if len(part) > 1:
                    parts += [[(a, at(a, deg, r)[axis]) for deg, a, _ in part] + [(b, at(b, deg, r)[axis]) for deg, _, b in part[::-1]]]
                part = []
            if parts:
                o = self.rest[bone]["o"]
                local = [[(a - o[0], b - o[1]) for a, b in line] for line in parts] if view == "elevation" else parts
                self.shape((view,), {**self.base(id, bone, ink, z, "texture"), "kind": "path", "d": " ".join(loops(line) for line in local)})

    def seam(self, id, bone, key, r, t, start, lead, half, step, ink, z, sink=lambda x, deg: 0.0, low=.02, high=2.98):
        """🍬️ The lock seam as one barber-pole band with a stretched lead."""
        rows = [(step * i, start + lead * step * i / 360 - half, start + lead * step * i / 360 + half) for i in range(-60, 400)]
        self.skin(id, bone, key, r, t, [row for row in rows if row[1] >= low and row[2] <= high], ink, ZINC, z, sink)

    def elbow(self, id, bone, line, r, wall, n, ink, z, drawn=True):
        """🥐️ A bend through hand-set stations (ahead, up, degrees of the run) in the plane of the run."""
        rows = []
        for x, y, deg in line:
            a, b = -math.sin(math.radians(deg)), math.cos(math.radians(deg))
            rows.append([tuple((x + rr * math.cos(2 * math.pi * k / n) * a, y + rr * math.cos(2 * math.pi * k / n) * b, -.4639 + rr * math.sin(2 * math.pi * k / n)) for rr in (r, r - wall)) for k in range(n)])
        self.sheet(id, bone, rows, True, ink, ZINC)
        if drawn:
            top, tip = line[-1][1], line[-1][0]
            side = [[row[0][0][:2] for row in rows] + [row[n // 2][0][:2] for row in rows[::-1]]]
            self.drawn(id, bone, ink, z, side, [arc(-.4639, .1605, r, r, 180, 360, n) + [(-.4639 + r, top), (-.4639 - r, top)]], [[(line[0][0], -.4639 - r), (line[0][0], -.4639 + r)] + arc(tip, -.4639, r, r, 90, 270, n)])

    def branch(self, id, bone, r, wall, top, n, ink, z):
        """🍴️ The branch of the tee, its foot cut to the saddle of the body."""
        foot = lambda a: .4736 + math.sqrt(.124 ** 2 - (.08 * math.sin(a)) ** 2)
        turn_ = [2 * math.pi * k / n for k in range(n)]
        self.sheet(id, bone, [[tuple((3.13 + rr * math.cos(a), h or foot(a), .3581 + rr * math.sin(a)) for rr in (r, r - wall)) for a in turn_] for h in (None, top)], True, ink, ZINC)
        self.drawn(id, bone, ink, z, [quad(3.13 - r, .56, 3.13 + r, top)], [[(.3581 + w, foot(math.asin(w / .08)) if abs(w) < .08 else .568) for w in (-r, -.06, -.04, -.02, 0, .02, .04, .06, r)] + [(.3581 + r, top), (.3581 - r, top)]], [arc(3.13, .3581, r, r, n=n), arc(3.13, .3581, r - wall, r - wall, n=n)])


def leaf(x, deg, half, wide):
    """🍃️ A leaf-shaped skin about (x, degrees): five hand-set breadths."""
    return [(deg - wide, x - half * .12, x + half * .12), (deg - wide * .55, x - half * .72, x + half * .8), (deg, x - half, x + half), (deg + wide * .55, x - half * .85, x + half * .6), (deg + wide, x - half * .1, x + half * .1)]


def s50():
    f = Yard(SLUG, FOLDER, 50, pen=.13)
    for b, x in [(BA, .5), (BB_, 2.5)]:
        f.face(f"{b}-timber", b, [(-.675, .012), (-.663, 0), (.763, 0), (.775, .012), (.775, .068), (.763, .08), (-.663, .08), (-.675, .068)], x - .04, x + .04, OR, WOOD)
        for tag, outline in [("left", [(.548, .08), (.728, .08), (.728, .155), (.718, .155)]), ("middle", [(-.148, .08), (-.318, .155), (-.327, .155), (-.327, .08)]), ("run-left", [(-.448, .08), (-.329, .08), (-.329, .13), (-.337, .13)]), ("run-right", [(-.48, .08), (-.592, .13), (-.6, .13), (-.6, .08)])]:
            f.face(f"{b}-wedge-{tag}", b, outline, x - .04, x + .04, MU, WOOD)
    dent, end = flank(.03), knock(.04)
    for key, ink in [("315-left", TE), ("315-middle", MU)]:
        f.face(f"duct-{key}", BU, round_(AXIS[key], R3, 48), 0, 3, ink, ZINC, hole=round_(AXIS[key], R3 - .012, 48))
        f.face(f"duct-{key}-inside", BU, crescent(AXIS[key], R3 - .012, R3 - .02, 26), .004, 2.996, BB, ZINC)
    f.duct("duct-315-right", BU, "315-right", R3, .012, [0, 1.05, 1.12, 1.18, 1.24, 1.3, 1.36, 1.42, 1.48, 1.55, 3], dent, 48, TE)
    f.vault("duct-315-right-inside", BU, "315-right", R3 - .012, .008, [.004, 1.05, 1.12, 1.18, 1.24, 1.3, 1.36, 1.42, 1.48, 1.55, 2.996], dent, 26)
    f.face("duct-250-left", BU, round_(AXIS["250-left"], R2, 40), 0, 3, OR, ZINC, hole=round_(AXIS["250-left"], R2 - .012, 40))
    f.face("duct-250-left-inside", BU, crescent(AXIS["250-left"], R2 - .012, R2 - .02, 22), .004, 2.996, BB, ZINC)
    f.duct("duct-250-right", BU, "250-right", R2, .012, [0, 2.7, 2.78, 2.85, 2.9, 2.95, 3], end, 40, OR)
    f.vault("duct-250-right-inside", BU, "250-right", R2 - .012, .008, [.004, 2.7, 2.78, 2.85, 2.9, 2.95, 2.996], end, 22)
    f.face("duct-160-apex", BU, round_(AXIS["160-apex"], R1, 32), 0, 3, MU, ZINC, hole=round_(AXIS["160-apex"], R1 - .011, 32))
    f.face("duct-160-apex-inside", BU, crescent(AXIS["160-apex"], R1 - .011, R1 - .018, 16), .004, 2.996, BB, ZINC)
    for key, r, start, ink, sink in [("315-left", R3, .02, CR, None), ("315-right", R3, .1, CR, dent), ("250-left", R2, .3, CR, None), ("250-right", R2, .24, CR, end), ("160-apex", R1, .06, OR, None)]:
        zc, yc = AXIS[key]
        f.seam(f"seam-{key}", BU, key, r, .005, start, .375, .009, 18, ink, order(zc - r - .002, 3, yc + r + .002), **({"sink": sink} if sink else {}))
    right, upper, left = order(-.2783, 3, .4), order(-.0876, 3, .603), order(.354, 3, .4)
    f.skin("dent-shadow", BU, "315-right", R3, .007, [(110, 1.29, 1.31), (114, 1.2, 1.4), (119, 1.13, 1.47), (124, 1.18, 1.43), (128, 1.28, 1.33)], BB, ZINC, right, dent)
    f.skin("dent-glint", BU, "315-right", R3, .007, [(166, 1.27, 1.33), (171, 1.16, 1.44), (175, 1.25, 1.36)], CR, ZINC, right, dent)
    f.skin("knock-crease", BU, "250-right", R2, .007, [(94, 2.965, 2.985), (99, 2.86, 2.985), (104, 2.78, 2.985), (109, 2.87, 2.985)], BB, ZINC, upper, end)
    for i, (key, r, x, deg, half, wide, z) in enumerate([("315-right", R3, .415, 140, .075, 8, right), ("315-right", R3, .465, 156, .045, 6, right), ("315-right", R3, 2.32, 138, .07, 8, right), ("250-right", R2, 1.72, 122, .07, 10, upper), ("250-right", R2, 1.77, 142, .04, 7, upper), ("315-left", R3, 1.98, 32, .08, 9, left), ("315-left", R3, 2.03, 14, .045, 6, left)]):
        f.skin(f"white-rust-{i}", BU, key, r, .005, leaf(x, deg, half, wide), CR, ZINC, lift(z, .001))
    f.skin("tape-315", BU, "315-right", R3, .007, [(105, .03, .085), (120, .03, .1), (135, .03, .088), (150, .03, .104), (165, .03, .09), (180, .03, .102), (195, .03, .086), (210, .03, .098), (225, .03, .09), (240, .03, .1), (255, .03, .07)], MU, TAPE, lift(right, .002))
    f.skin("tape-250", BU, "250-left", R2, .007, [(-30, 2.93, 2.97), (-15, 2.9, 2.99), (0, 2.915, 2.99), (15, 2.898, 2.99), (30, 2.912, 2.99), (45, 2.9, 2.99), (60, 2.916, 2.99), (75, 2.902, 2.99), (90, 2.91, 2.99), (105, 2.898, 2.99), (120, 2.94, 2.99)], TE, TAPE, order(.23, 3, .604))
    f.face("sleeve-a", BU, round_(AXIS["315-middle"], .1575, 48), 3, 3.054, MU, ZINC, hole=round_(AXIS["315-middle"], .1455, 48))
    f.face("sleeve-a-bead", BU, round_(AXIS["315-middle"], .1641, 48), 3.001, 3.015, BB, ZINC, order(.03, 3.056, .403), hole=round_(AXIS["315-middle"], .157, 48))
    f.face("sleeve-b", BU, round_(AXIS["315-left"], .1575, 48), -.054, 0, MU, ZINC, hole=round_(AXIS["315-left"], .1455, 48))
    f.face("sleeve-b-bead", BU, round_(AXIS["315-left"], .1641, 48), -.015, -.001, BB, ZINC, hole=round_(AXIS["315-left"], .157, 48))
    f.face("tee-body", BU, round_(AXIS["250-left"], .125, 40), 3, 3.3, OR, ZINC, hole=round_(AXIS["250-left"], .113, 40))
    f.face("tee-inside", BU, crescent(AXIS["250-left"], .113, .105, 22), 3, 3.296, BB, ZINC)
    f.face("tee-bead-near", BU, round_(AXIS["250-left"], .1315, 40), 3.001, 3.013, MU, ZINC, order(.2266, 3.02, .605), hole=round_(AXIS["250-left"], .1245, 40))
    f.face("tee-bead-far", BU, round_(AXIS["250-left"], .1315, 40), 3.25, 3.264, MU, ZINC, order(.2266, 3.302, .605), hole=round_(AXIS["250-left"], .1245, 40))
    f.branch("tee-branch", BU, .08, .01, .6886, 32, TE, order(.27, 3.21, .6886))
    f.lid("tee-branch-bore", BU, arc(3.13, .3581, .069, .069, n=32), .6, .604, BB, ZINC, order(.29, 3.2, .688))
    f.lid("tee-branch-bead", BU, arc(3.13, .3581, .086, .086, n=32), .642, .654, MU, ZINC, order(.269, 3.22, .654), hole=arc(3.13, .3581, .0795, .0795, n=32))
    for tag, x in [("a", .9), ("b", 2.1)]:
        f.face(f"strap-{tag}", BU, hoop(.008, 12), x - .013, x + .013, BB, PET, (2.29, 2.99, .7), hole=hoop(.0004, 12))
    f.face("run-duct", RU, round_(AXIS["run"], R1, 32), 0, 3, MU, ZINC, hole=round_(AXIS["run"], R1 - .011, 32))
    f.face("run-inside", RU, crescent(AXIS["run"], R1 - .011, R1 - .018, 16), .004, 2.996, BB, ZINC)
    f.seam("seam-run", RU, "run", R1, .005, .1, .375, .009, 18, OR, order(-.548, 3, .243))
    f.skin("white-rust-run", RU, "run", R1, .005, leaf(1.42, 150, .07, 16), CR, ZINC, order(-.549, 3, .244))
    f.skin("tape-run", RU, "run", R1, .007, [(-30, 2.93, 2.97), (-10, 2.9, 2.975), (10, 2.915, 2.975), (30, 2.9, 2.975), (50, 2.914, 2.975), (70, 2.898, 2.975), (90, 2.912, 2.975), (110, 2.9, 2.975), (130, 2.916, 2.975), (150, 2.9, 2.975), (170, 2.913, 2.975), (190, 2.9, 2.975), (210, 2.94, 2.975)], TE, TAPE, order(-.55, 3, .245))
    line = [(0, .1605, 180), (-.013, .1605, 180), (-.054, .1659, 165), (-.093, .1819, 150), (-.126, .2074, 135), (-.1516, .2405, 120), (-.1675, .2791, 105), (-.173, .3205, 90), (-.173, .3735, 90)]
    f.elbow("bend", RU, line, .08, .01, 32, OR, order(-.544, 0, .242))
    f.elbow("bend-inside", RU, [(-.002, .1605, 180)] + line[1:-1] + [(-.173, .37, 90)], .0698, .006, 32, BB, None, drawn=False)
    f.drawn("bend-inside", RU, BB, (2.3, .002, .244), None, [round_(AXIS["run"], .069, 32)], [arc(-.173, -.4639, .07, .07, n=32)])
    f.face("bend-bead-low", RU, round_(AXIS["run"], .086, 32), -.013, -.001, BB, ZINC, hole=round_(AXIS["run"], .0798, 32))
    f.lid("bend-bead-high", RU, arc(-.173, -.4639, .086, .086, n=32), .328, .34, BB, ZINC, order(-.551, .001, .34), hole=arc(-.173, -.4639, .0798, .0798, n=32))
    for tag, x in [("a", .6), ("b", 2.4)]:
        f.face(f"hanger-{tag}-ring", RU, round_(AXIS["run"], .0885, 32), x - .015, x + .015, BB, ZINC, order(-.556, x + .015, .25), hole=round_(AXIS["run"], .081, 32))
        for side, a, b in [("near", -.5645, -.5515), ("far", -.3765, -.3635)]:
            f.box(f"hanger-{tag}-lug-{side}", RU, x - .0125, x + .0125, .152, .169, a, b, TE, ZINC, order(a, x + .016, .169))
        f.path(f"hanger-{tag}-rod", RU, [(x, .248, -.4639, .0065), (x, .39, -.4639, .0052)], BB, ZINC, order(-.47, x + .01, .39))
        f.path(f"hanger-{tag}-cut", RU, [(x, .39, -.4639, .0062), (x, .413, -.4639, .0052)], OR, ZINC, order(-.471, x + .011, .413))
    for tag, x, s in [("a", 1.2, -1), ("b", 1.8, 1)]:
        f.slab(f"mast-{tag}", TR, [(x - .03, 0), (x + .03, 0), (x + .023, 1), (x - .023, 1)], .8, .86, BB, STEEL, order(.8, x + .03, 1))
        f.lid(f"leg-{tag}", TR, [(x - .018, -.24), (x + .018, -.24), (x + .03, -.12), (x + .03, .8), (x - .03, .8), (x - .03, -.12)], 0, .028, BB, STEEL)
        f.face(f"wheel-{tag}", TR, arc(.83, .075, .075, .075, n=28), x + s * .05 - .02, x + s * .05 + .02, OR, STEEL)
        f.face(f"hub-{tag}", TR, arc(.83, .075, .03, .03, n=16), x + s * .05 - .023, x + s * .05 + .023, CR, STEEL, order(.79, 1.91, .076))
        f.face(f"tine-{tag}", FO, [(-.24, .066), (-.24, .078), (.76, .078), (.76, .03), (.3, .03)], x - .05, x + .05, MU, STEEL)
    f.box("tie-low", TR, 1.23, 1.77, .035, .085, .805, .855, BB, STEEL)
    f.box("tie-top", TR, 1.223, 1.777, .945, .995, .805, .855, OR, STEEL)
    f.face("winch-drum", TR, arc(.915, .94, .045, .045, n=24), 1.43, 1.57, MU, STEEL, (1.21, 1.57, 1.01))
    for tag, x in [("a", 1.42), ("b", 1.568)]:
        f.face(f"winch-cheek-{tag}", TR, arc(.915, .94, .055, .06, n=24), x, x + .012, TE, STEEL, (1.22, x + .02, 1.02))
    f.slab("carriage", FO, [(1.14, .05), (1.16, .03), (1.84, .03), (1.86, .05), (1.86, .21), (1.82, .23), (1.18, .23), (1.14, .21)], .762, .798, MU, STEEL, order(.762, 1.86, .23))
    for bone, v0, v1, post, cross, top in [(FA, 0, .04, MU, OR, .04), (FB, -.08, -.04, OR, MU, .08)]:
        f.board(f"{bone}-sill", bone, [(0, -.26), (.08, -.26), (.08, .26), (0, .26)], v0, v1, cross, WOOD, order(-1.281, 3, top))
        for side, s in [("right", -1), ("left", 1)]:
            f.board(f"{bone}-post-{side}", bone, [(.08, s * .26), (2.513, s * .26), (2.513, s * .2), (.08, s * .172)], v0, v1, post, WOOD, order(-1.02 + s * .24, 3.1, top))
        f.board(f"{bone}-head", bone, [(2.513, -.26), (2.573, -.26), (2.593, -.24), (2.593, .24), (2.573, .26), (2.513, .26)], v0, v1, cross, WOOD, order(-1.281, 3.2, top))
    drawn = decisions(
        ("Poster of a stack of tubes: rings in teal, mustard and teal, above them two in burnt orange, on top a small mustard one, held by a taut dark strap; from the side three broad stripes crossed by slanting cream seams, in front the mustard run with its upturned orange bend.", "Plakat eines Rohrstapels: Ringe in Petrol, Senfgelb und Petrol, darüber zwei in Gebranntorange, zuoberst ein kleiner in Senfgelb, gehalten von einem straffen dunklen Band; von der Seite drei breite Streifen, gequert von schrägen cremefarbenen Falzen, davor der senfgelbe Strang mit seinem aufgebogenen orangen Bogen."),
        ("Envelope 3.56 x 1.00 x 2.25 m as built. Walls of 0.5 mm are drawn 11 to 12 mm thick inwards with a dark skin of 7 to 8 mm under the crown; the seam is 18 mm wide with a lead of 375 mm instead of 125 mm; straps are 26 x 8 mm, hanger rods 10 to 13 mm; dents are 30 and 40 mm deep instead of 18 and 22 mm.", "Hüllmass 3,56 x 1,00 x 2,25 m wie gebaut. Wände von 0,5 mm sind nach innen 11 bis 12 mm dick gezeichnet, mit einer dunklen Haut von 7 bis 8 mm unter dem Scheitel; der Falz ist 18 mm breit mit einer Steigung von 375 mm statt 125 mm; die Bänder messen 26 x 8 mm, die Gewindestangen 10 bis 13 mm; die Dellen sind 30 und 40 mm statt 18 und 22 mm tief."),
        ("Every third turn of the seam; white rust as eight leaf-shaped cream blooms; each dent as one dark leaf with a cream glint; masts and frame posts taper.", "Jede dritte Windung des Falzes; Weissrost als acht blattförmige cremefarbene Blüten; jede Delle als ein dunkles Blatt mit cremefarbenem Glanz; Masten und Rahmenstiele verjüngen sich."),
        ("Bolts of the clamp rings, rope and crank of the winch, wood grain, seam of the middle DN 315, which its neighbours hide.", "Schrauben der Rohrschellen, Seil und Kurbel der Winde, Holzmaserung, Falz des mittleren DN 315, den seine Nachbarn verdecken."))
    modelled = decisions(
        ("Open tubes in unlit spot colours, dark crescents in the bores, cream bands winding round them.", "Offene Rohre in unbeleuchteten Volltonfarben, dunkle Sicheln in den Öffnungen, darum gewundene cremefarbene Bänder."),
        ("Same numbers as the drawing; skins such as seam, tape and blooms stand 5 to 7 mm proud.", "Gleiche Zahlen wie die Zeichnung; Häute wie Falz, Klebeband und Blüten stehen 5 bis 7 mm vor."),
        ("Ducts have 32 to 48 chords; the two dented ducts, the bend, the tee branch and all skins are closed meshes, the rest is extruded.", "Rohre haben 32 bis 48 Sehnen; die zwei verbeulten Rohre, der Bogen, der Abzweig und alle Häute sind geschlossene Netze, der Rest ist extrudiert."),
        ("Everything the drawing omits; the body of the tee is closed under its branch and shows a dark floor there.", "Alles, was die Zeichnung weglässt; der Körper des T-Stücks ist unter dem Abzweig geschlossen und zeigt dort einen dunklen Boden."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Yard(SLUG, FOLDER, 100, pen=.1)
    for b, x in [(BA, .5), (BB_, 2.5)]:
        f.face(f"{b}-timber", b, [(-.675, 0), (.775, 0), (.775, .06), (.755, .08), (-.655, .08), (-.675, .06)], x - .04, x + .04, OR, WOOD)
        for tag, outline in [("left", [(.545, .08), (.728, .08), (.728, .155)]), ("middle", [(-.146, .08), (-.328, .155), (-.45, .08)]), ("right", [(-.478, .08), (-.6, .132), (-.6, .08)])]:
            f.face(f"{b}-wedge-{tag}", b, outline, x - .04, x + .04, MU, WOOD)
    dent, end = flank(.036), knock(.048)
    for key, ink in [("315-left", TE), ("315-middle", MU)]:
        f.face(f"duct-{key}", BU, round_(AXIS[key], R3, 32), 0, 3, ink, ZINC, hole=round_(AXIS[key], R3 - .02, 32))
        f.face(f"duct-{key}-inside", BU, crescent(AXIS[key], R3 - .02, R3 - .034, 18), .006, 2.994, BB, ZINC)
    f.duct("duct-315-right", BU, "315-right", R3, .02, [0, 1.05, 1.17, 1.3, 1.43, 1.55, 3], dent, 32, TE)
    f.vault("duct-315-right-inside", BU, "315-right", R3 - .02, .014, [.006, 1.05, 1.17, 1.3, 1.43, 1.55, 2.994], dent, 18)
    f.face("duct-250-left", BU, round_(AXIS["250-left"], R2, 28), 0, 3, OR, ZINC, hole=round_(AXIS["250-left"], R2 - .02, 28))
    f.face("duct-250-left-inside", BU, crescent(AXIS["250-left"], R2 - .02, R2 - .033, 16), .006, 2.994, BB, ZINC)
    f.duct("duct-250-right", BU, "250-right", R2, .02, [0, 2.7, 2.82, 2.91, 3], end, 28, OR)
    f.vault("duct-250-right-inside", BU, "250-right", R2 - .02, .013, [.006, 2.7, 2.82, 2.91, 2.994], end, 16)
    f.face("duct-160-apex", BU, round_(AXIS["160-apex"], R1, 24), 0, 3, MU, ZINC, hole=round_(AXIS["160-apex"], R1 - .018, 24))
    f.face("duct-160-apex-inside", BU, crescent(AXIS["160-apex"], R1 - .018, R1 - .03, 12), .006, 2.994, BB, ZINC)
    for key, r, start, ink, sink in [("315-left", R3, .1, CR, None), ("315-right", R3, .02, CR, dent), ("250-left", R2, .4, CR, None), ("250-right", R2, .26, CR, end), ("160-apex", R1, .1, OR, None)]:
        zc, yc = AXIS[key]
        f.seam(f"seam-{key}", BU, key, r, .008, start, .5, .015, 22.5, ink, order(zc - r - .002, 3, yc + r + .002), **({"sink": sink} if sink else {}))
    right, upper = order(-.2783, 3, .4), order(-.0876, 3, .603)
    f.skin("dent-shadow", BU, "315-right", R3, .01, [(106, 1.27, 1.33), (113, 1.15, 1.45), (120, 1.11, 1.49), (128, 1.24, 1.36)], BB, ZINC, right, dent)
    f.skin("knock-crease", BU, "250-right", R2, .01, [(94, 2.93, 2.98), (102, 2.78, 2.98), (110, 2.86, 2.98)], BB, ZINC, upper, end)
    for i, (key, r, x, deg, half, wide, z) in enumerate([("315-right", R3, .46, 140, .1, 11, right), ("315-right", R3, 2.46, 142, .09, 10, right), ("250-right", R2, 1.7, 130, .09, 15, upper)]):
        f.skin(f"white-rust-{i}", BU, key, r, .008, leaf(x, deg, half, wide), CR, ZINC, lift(z, .001))
    f.skin("tape-315", BU, "315-right", R3, .01, [(105, .03, .1), (130, .03, .13), (155, .03, .105), (180, .03, .13), (205, .03, .11), (230, .03, .13), (255, .03, .09)], MU, TAPE, lift(right, .002))
    f.skin("tape-250", BU, "250-left", R2, .01, [(-30, 2.92, 2.98), (0, 2.875, 2.98), (22, 2.9, 2.98), (45, 2.87, 2.98), (68, 2.9, 2.98), (90, 2.872, 2.98), (120, 2.92, 2.98)], TE, TAPE, order(.23, 3, .604))
    f.face("sleeve-a", BU, round_(AXIS["315-middle"], R3, 32), 3.02, 3.054, MU, ZINC, hole=round_(AXIS["315-middle"], .138, 32))
    f.face("sleeve-a-bead", BU, round_(AXIS["315-middle"], .164, 32), 3, 3.02, BB, ZINC, order(.03, 3.03, .403), hole=round_(AXIS["315-middle"], .14, 32))
    f.face("sleeve-b", BU, round_(AXIS["315-left"], R3, 32), -.054, -.02, MU, ZINC, hole=round_(AXIS["315-left"], .138, 32))
    f.face("sleeve-b-bead", BU, round_(AXIS["315-left"], .164, 32), -.02, 0, BB, ZINC, hole=round_(AXIS["315-left"], .14, 32))
    f.face("tee-body", BU, round_(AXIS["250-left"], .125, 28), 3, 3.272, OR, ZINC, hole=round_(AXIS["250-left"], .105, 28))
    f.face("tee-inside", BU, crescent(AXIS["250-left"], .105, .092, 16), 3, 3.294, BB, ZINC)
    f.face("tee-bead", BU, round_(AXIS["250-left"], .131, 28), 3.272, 3.3, MU, ZINC, hole=round_(AXIS["250-left"], .105, 28))
    f.branch("tee-branch", BU, .083, .018, .6886, 24, TE, order(.27, 3.21, .6886))
    f.lid("tee-branch-bore", BU, arc(3.13, .3581, .064, .064, n=24), .6, .608, BB, ZINC, order(.29, 3.2, .688))
    for tag, x in [("a", .9), ("b", 2.1)]:
        f.face(f"strap-{tag}", BU, hoop(.013, 8), x - .018, x + .018, BB, PET, (2.29, 2.99, .7), hole=hoop(.0004, 8))
    f.face("run-duct", RU, round_(AXIS["run"], R1, 24), 0, 3, MU, ZINC, hole=round_(AXIS["run"], R1 - .018, 24))
    f.face("run-inside", RU, crescent(AXIS["run"], R1 - .018, R1 - .03, 12), .006, 2.994, BB, ZINC)
    f.seam("seam-run", RU, "run", R1, .008, .2, .5, .015, 22.5, OR, order(-.548, 3, .243))
    f.skin("tape-run", RU, "run", R1, .01, [(-30, 2.92, 2.975), (0, 2.88, 2.975), (30, 2.9, 2.975), (60, 2.875, 2.975), (90, 2.9, 2.975), (120, 2.875, 2.975), (150, 2.9, 2.975), (180, 2.88, 2.975), (210, 2.92, 2.975)], TE, TAPE, order(-.55, 3, .245))
    line = [(0, .1605, 180), (-.02, .1608, 178), (-.074, .173, 157.5), (-.126, .2074, 135), (-.161, .259, 112.5), (-.173, .3205, 90), (-.173, .3735, 90)]
    f.elbow("bend", RU, line, .082, .018, 24, OR, order(-.544, 0, .242))
    f.elbow("bend-inside", RU, [(-.004, .1605, 180)] + line[1:-1] + [(-.173, .367, 90)], .0638, .01, 24, BB, None, drawn=False)
    f.drawn("bend-inside", RU, BB, (2.3, .002, .244), None, [round_(AXIS["run"], .062, 24)], [arc(-.173, -.4639, .064, .064, n=24)])
    for tag, x in [("a", .6), ("b", 2.4)]:
        f.face(f"hanger-{tag}-ring", RU, round_(AXIS["run"], .0925, 24), x - .02, x + .02, BB, ZINC, order(-.56, x + .02, .253), hole=round_(AXIS["run"], .081, 24))
        f.path(f"hanger-{tag}-rod", RU, [(x, .248, -.4639, .0125), (x, .413, -.4639, .01)], BB, ZINC, order(-.476, x + .02, .413))
    for tag, x, s in [("a", 1.2, -1), ("b", 1.8, 1)]:
        f.slab(f"mast-{tag}", TR, [(x - .03, 0), (x + .03, 0), (x + .022, 1), (x - .022, 1)], .8, .86, BB, STEEL, order(.8, x + .03, 1))
        f.lid(f"leg-{tag}", TR, [(x - .02, -.24), (x + .02, -.24), (x + .03, .8), (x - .03, .8)], 0, .03, BB, STEEL)
        f.face(f"wheel-{tag}", TR, arc(.83, .075, .075, .075, n=20), x + s * .05 - .02, x + s * .05 + .02, OR, STEEL)
        f.face(f"tine-{tag}", FO, [(-.24, .05), (-.24, .078), (.76, .078), (.76, .03)], x - .05, x + .05, MU, STEEL)
    f.box("tie-low", TR, 1.23, 1.77, .03, .09, .805, .855, BB, STEEL)
    f.box("tie-top", TR, 1.223, 1.777, .94, 1, .805, .855, OR, STEEL)
    f.face("winch", TR, arc(.915, .94, .055, .06, n=16), 1.42, 1.58, MU, STEEL, (1.21, 1.58, 1.01))
    f.slab("carriage", FO, [(1.14, .03), (1.86, .03), (1.86, .2), (1.82, .23), (1.18, .23), (1.14, .2)], .762, .798, MU, STEEL, order(.762, 1.86, .23))
    for bone, v0, v1, post, cross, top in [(FA, 0, .04, MU, OR, .04), (FB, -.08, -.04, OR, MU, .08)]:
        f.board(f"{bone}-sill", bone, [(0, -.26), (.08, -.26), (.08, .26), (0, .26)], v0, v1, cross, WOOD, order(-1.281, 3, top))
        for side, s in [("right", -1), ("left", 1)]:
            f.board(f"{bone}-post-{side}", bone, [(.08, s * .26), (2.513, s * .26), (2.513, s * .2), (.08, s * .17)], v0, v1, post, WOOD, order(-1.02 + s * .24, 3.1, top))
        f.board(f"{bone}-head", bone, [(2.513, -.26), (2.563, -.26), (2.593, -.23), (2.593, .23), (2.563, .26), (2.513, .26)], v0, v1, cross, WOOD, order(-1.281, 3.2, top))
    drawn = decisions(
        ("The same stack of rings with a coarser scissor: stripes in teal, burnt orange and mustard, fewer and broader cream seams, one dark strap line round the six openings.", "Derselbe Ringstapel mit gröberer Schere: Streifen in Petrol, Gebranntorange und Senfgelb, weniger und breitere cremefarbene Falze, eine dunkle Bandlinie um die sechs Öffnungen."),
        ("Walls 18 to 20 mm inwards, dark skin 12 to 14 mm; seam 30 mm wide with a lead of 500 mm; straps 36 x 13 mm; hanger rods 20 to 25 mm, clamp rings 40 mm wide; tape remnants 100 mm; dents 36 and 48 mm deep.", "Wände 18 bis 20 mm nach innen, dunkle Haut 12 bis 14 mm; Falz 30 mm breit mit einer Steigung von 500 mm; Bänder 36 x 13 mm; Gewindestangen 20 bis 25 mm, Rohrschellen 40 mm breit; Klebebandreste 100 mm; Dellen 36 und 48 mm tief."),
        ("Three blooms of white rust instead of eight; the two wedges between run and pyramid are one; bead and collar of the fittings are one ring each; the winch is one drum.", "Drei Weissrostblüten statt acht; die zwei Keile zwischen Strang und Pyramide sind einer; Sicke und Kragen der Formstücke sind je ein Ring; die Winde ist eine Trommel."),
        ("Lugs of the clamp rings, bright cuts of the rods, glint in the dent, beads of the bend and of the tee branch, wheel hubs.", "Laschen der Rohrschellen, helle Schnittstellen der Stangen, Glanz in der Delle, Sicken von Bogen und Abzweig, Radnaben."))
    modelled = decisions(
        ("Open tubes with a dark crown inside, both dents pushed into the sheet.", "Offene Rohre mit dunklem Scheitel innen, beide Dellen ins Blech gedrückt."),
        ("Same numbers as the drawing; skins stand 8 to 10 mm proud.", "Gleiche Zahlen wie die Zeichnung; Häute stehen 8 bis 10 mm vor."),
        ("Ducts have 24 to 32 chords, the bend six rings, the seams sixteen steps per turn.", "Rohre haben 24 bis 32 Sehnen, der Bogen sechs Ringe, die Falze sechzehn Schritte je Windung."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


def s200():
    f = Yard(SLUG, FOLDER, 200, pen=.1)
    for b, x in [(BA, .5), (BB_, 2.5)]:
        f.face(f"{b}-timber", b, quad(-.675, 0, .775, .08), x - .04, x + .04, OR, WOOD)
        f.face(f"{b}-wedge-left", b, [(.54, .08), (.73, .08), (.73, .16)], x - .04, x + .04, MU, WOOD)
        f.face(f"{b}-wedge-middle", b, [(-.14, .08), (-.33, .16), (-.45, .08)], x - .04, x + .04, MU, WOOD)
    for key, r, n, ink, wall, dark in [("315-left", R3, 24, TE, .03, .02), ("315-middle", R3, 24, MU, .03, .02), ("315-right", R3, 24, TE, .03, .02), ("250-left", R2, 20, OR, .03, .018), ("250-right", R2, 20, OR, .03, .018), ("160-apex", R1, 16, MU, .036, None)]:
        f.face(f"duct-{key}", BU, round_(AXIS[key], r, n), 0, 3, ink, ZINC, hole=round_(AXIS[key], r - wall, n))
        if dark:
            f.face(f"duct-{key}-inside", BU, crescent(AXIS[key], r - wall, r - wall - dark, 12), .01, 2.99, BB, ZINC)
    for key, r, start, ink in [("315-left", R3, .12, CR), ("315-right", R3, .02, CR), ("250-right", R2, .3, CR)]:
        zc, yc = AXIS[key]
        f.seam(f"seam-{key}", BU, key, r, .014, start, .75, .026, 30, ink, order(zc - r - .002, 3, yc + r + .002))
    f.face("sleeve-a", BU, round_(AXIS["315-middle"], .164, 24), 3, 3.054, MU, ZINC, hole=round_(AXIS["315-middle"], .128, 24))
    f.face("sleeve-b", BU, round_(AXIS["315-left"], .164, 24), -.054, 0, MU, ZINC, hole=round_(AXIS["315-left"], .128, 24))
    f.face("tee-body", BU, round_(AXIS["250-left"], .125, 20), 3, 3.25, OR, ZINC, hole=round_(AXIS["250-left"], .095, 20))
    f.face("tee-inside", BU, crescent(AXIS["250-left"], .095, .077, 12), 3, 3.29, BB, ZINC)
    f.face("tee-bead", BU, round_(AXIS["250-left"], .131, 20), 3.25, 3.3, MU, ZINC, hole=round_(AXIS["250-left"], .095, 20))
    f.branch("tee-branch", BU, .086, .03, .6886, 16, TE, order(.27, 3.21, .6886))
    f.lid("tee-branch-bore", BU, arc(3.13, .3581, .056, .056, n=16), .6, .62, BB, ZINC, order(.29, 3.2, .688))
    for tag, x in [("a", .9), ("b", 2.1)]:
        f.face(f"strap-{tag}", BU, hoop(.02, 5), x - .026, x + .026, BB, PET, (2.29, 2.99, .7), hole=hoop(.0004, 5))
    f.face("run-duct", RU, round_(AXIS["run"], R1, 16), 0, 3, MU, ZINC, hole=round_(AXIS["run"], .046, 16))
    f.seam("seam-run", RU, "run", R1, .014, .3, .75, .026, 30, OR, order(-.548, 3, .243))
    line = [(0, .1605, 180), (-.02, .1608, 178), (-.093, .1819, 150), (-.1516, .2405, 120), (-.173, .3205, 90), (-.173, .3735, 90)]
    f.elbow("bend", RU, line, .084, .03, 16, OR, order(-.544, 0, .242))
    f.elbow("bend-inside", RU, [(-.01, .1605, 180)] + line[1:-1] + [(-.173, .36, 90)], .0538, .02, 16, BB, None, drawn=False)
    f.drawn("bend-inside", RU, BB, (2.3, .002, .244), None, [round_(AXIS["run"], .05, 16)], [arc(-.173, -.4639, .054, .054, n=16)])
    for tag, x in [("a", .6), ("b", 2.4)]:
        f.face(f"hanger-{tag}-ring", RU, round_(AXIS["run"], .099, 16), x - .028, x + .028, BB, ZINC, order(-.563, x + .028, .259), hole=round_(AXIS["run"], .081, 16))
        f.box(f"hanger-{tag}-rod", RU, x - .02, x + .02, .245, .413, -.484, -.444, BB, ZINC, order(-.484, x + .029, .413))
    for tag, x, s in [("a", 1.2, -1), ("b", 1.8, 1)]:
        f.box(f"mast-{tag}", TR, x - .03, x + .03, 0, 1, .8, .86, BB, STEEL)
        f.box(f"leg-{tag}", TR, x - .025, x + .025, 0, .036, -.24, .8, BB, STEEL)
        f.face(f"wheel-{tag}", TR, arc(.83, .075, .075, .075, n=12), x + s * .05 - .02, x + s * .05 + .02, OR, STEEL)
        f.box(f"tine-{tag}", FO, x - .05, x + .05, .037, .079, -.24, .762, MU, STEEL)
    f.box("tie-top", TR, 1.23, 1.77, .93, .99, .803, .857, OR, STEEL)
    f.face("winch", TR, arc(.915, .94, .055, .06, n=12), 1.42, 1.58, MU, STEEL, (1.21, 1.58, 1.01))
    f.box("carriage", FO, 1.14, 1.86, .04, .23, .762, .798, MU, STEEL)
    for bone, v0, v1, post, cross, top in [(FA, 0, .04, MU, OR, .04), (FB, -.08, -.04, OR, MU, .08)]:
        f.board(f"{bone}-sill", bone, [(0, -.26), (.09, -.26), (.09, .26), (0, .26)], v0, v1, cross, WOOD, order(-1.281, 3, top))
        for side, s in [("right", -1), ("left", 1)]:
            f.board(f"{bone}-post-{side}", bone, [(.09, s * .26), (2.505, s * .26), (2.505, s * .185), (.09, s * .165)], v0, v1, post, WOOD, order(-1.02 + s * .24, 3.1, top))
        f.board(f"{bone}-head", bone, [(2.505, -.26), (2.593, -.26), (2.593, .26), (2.505, .26)], v0, v1, cross, WOOD, order(-1.281, 3.2, top))
    drawn = decisions(
        ("Stencil: six bold rings in a dark strap, three stripes with a few broad cream slashes, the mustard run with its orange hook.", "Schablone: sechs kräftige Ringe in einem dunklen Band, drei Streifen mit wenigen breiten cremefarbenen Schrägen, der senfgelbe Strang mit seinem orangen Haken."),
        ("Walls 30 to 36 mm inwards, dark skin 18 to 20 mm in the five larger ducts; seam 52 mm wide with a lead of 750 mm; straps 52 x 20 mm; clamp rings 56 mm wide, rods 40 x 40 mm; legs of the truck 36 mm high, its tines 42 mm.", "Wände 30 bis 36 mm nach innen, dunkle Haut 18 bis 20 mm in den fünf grösseren Rohren; Falz 52 mm breit mit einer Steigung von 750 mm; Bänder 52 x 20 mm; Rohrschellen 56 mm breit, Stangen 40 x 40 mm; Radarme des Staplers 36 mm hoch, seine Zinken 42 mm."),
        ("Seams on the four ducts that lie outside only; sleeves and collars are one ring; two wedges per bearer; all timber and masts are plain bars.", "Falze nur auf den vier aussen liegenden Rohren; Muffen und Kragen sind ein Ring; zwei Keile je Unterleger; alle Hölzer und Masten sind einfache Stäbe."),
        ("Dents, tape remnants, white rust, lower tie of the truck, the small outer wedge of the run.", "Dellen, Klebebandreste, Weissrost, untere Strebe des Staplers, der kleine äussere Keil des Strangs."))
    modelled = decisions(
        ("Six open tubes, five with a dark crown inside; every bone that moves alone keeps its own figure.", "Sechs offene Rohre, fünf mit dunklem Scheitel innen; jeder allein bewegte Knochen behält seine eigene Figur."),
        ("Same numbers as the drawing; seams stand 14 mm proud.", "Gleiche Zahlen wie die Zeichnung; Falze stehen 14 mm vor."),
        ("Ducts have 16 to 24 chords, the bend five rings, the seams twelve steps per turn.", "Rohre haben 16 bis 24 Sehnen, der Bogen fünf Ringe, die Falze zwölf Schritte je Windung."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


def s500():
    f = Yard(SLUG, FOLDER, 500, pen=.1)
    for b, x in [(BA, .5), (BB_, 2.5)]:
        f.box(f"{b}-timber", b, x - .04, x + .04, 0, .08, -.675, .775, OR, WOOD)
    f.face("stripe-low", BU, arc(.5162, .2381, .158, .158, -90, 90, 6) + arc(-.1162, .2381, .158, .158, 90, 270, 6), 0, 3, TE, ZINC)
    f.face("stripe-middle", BU, [(.47, .396)] + arc(.3581, .4736, .1255, .1255, 0, 90, 3) + arc(.0419, .4736, .1255, .1255, 90, 180, 3) + [(-.07, .396)], 0, 3, OR, ZINC)
    f.face("stripe-top", BU, [(.2805, .599), (.27, .64), (.24, .674), (.2, .686), (.16, .674), (.13, .64), (.1195, .599)], 0, 3, MU, ZINC)
    for tag, w, h, r in [("left", .5162, .2381, .1), ("middle", .2, .2381, .1), ("right", -.1162, .2381, .1), ("upper", .0419, .49, .075)]:
        f.face(f"mouth-{tag}", BU, arc(w, h, r, r, n=10), -.01, 3.01, BB, ZINC, (1.3, 3.01, .3))
    for tag, x in [("a", .9), ("b", 2.1)]:
        f.face(f"strap-{tag}", BU, hoop(.025, 3), x - .04, x + .04, BB, PET, (2.32, 2.99, .72), hole=hoop(-.03, 3))
    f.face("tee-body", BU, arc(.3581, .4736, .125, .125, n=12), 3, 3.29, OR, ZINC, (1.8, 3.29, .6))
    f.face("tee-mouth", BU, arc(.3581, .4736, .075, .075, n=10), 3.2, 3.3, BB, ZINC, (1.79, 3.3, .59))
    f.lid("tee-branch", BU, arc(3.13, .3581, .083, .083, n=10), .56, .6886, TE, ZINC, (1.81, 3.21, .6886))
    f.face("run-duct", RU, arc(-.4639, .1605, .0805, .0805, n=10), 0, 3, MU, ZINC)
    f.face("run-mouth", RU, arc(-.4639, .1605, .05, .05, n=10), 2.9, 3.01, BB, ZINC, (2.5, 3.01, .2))
    f.slab("bend", RU, [(0, .08), (-.07, .08), (-.17, .12), (-.235, .2), (-.253, .29), (-.253, .3735), (-.093, .3735), (-.093, .29), (-.06, .241), (0, .241)], -.5444, -.3834, OR, ZINC, order(-.5444, .01, .3735))
    for tag, x in [("a", .582), ("b", 2.452)]:
        f.box(f"hanger-{tag}", RU, x - .04, x + .04, .13, .413, -.5539, -.3739, BB, ZINC, order(-.556, x + .04, .413))
    for tag, x in [("a", 1.2), ("b", 1.8)]:
        f.box(f"mast-{tag}", TR, x - .04, x + .04, 0, 1, .795, .875, BB, STEEL)
        f.box(f"tine-{tag}", FO, x - .05, x + .05, .003, .079, -.24, .725, MU, STEEL)
    f.box("tie-top", TR, 1.24, 1.76, .91, .99, .797, .873, OR, STEEL)
    f.box("winch", TR, 1.42, 1.58, .88, 1, .875, .97, MU, STEEL)
    f.box("carriage", FO, 1.14, 1.86, .003, .23, .72, .793, MU, STEEL)
    for bone, v0, v1, post, cross, top in [(FA, 0, .074, MU, OR, .075), (FB, -.15, -.076, OR, MU, .15)]:
        f.board(f"{bone}-sill", bone, [(0, -.26), (.1, -.26), (.1, .26), (0, .26)], v0, v1, cross, WOOD, order(-1.281, 3, top))
        for side, s in [("right", -1), ("left", 1)]:
            f.board(f"{bone}-post-{side}", bone, [(.1, s * .26), (2.493, s * .26), (2.493, s * .175), (.1, s * .165)], v0, v1, post, WOOD, order(-1.02 + s * .24, 3.1, top))
        f.board(f"{bone}-head", bone, [(2.493, -.26), (2.593, -.26), (2.593, .26), (2.493, .26)], v0, v1, cross, WOOD, order(-1.281, 3.2, top))
    drawn = decisions(
        ("Pictogram: three stacked stripes, teal, burnt orange, mustard, tied by two dark bars, dark dots as openings at the ends, in front a mustard bar with an orange hook, behind a dark portal.", "Piktogramm: drei gestapelte Streifen, Petrol, Gebranntorange, Senfgelb, von zwei dunklen Balken gebunden, dunkle Punkte als Öffnungen an den Enden, davor ein senfgelber Balken mit orangem Haken, dahinter ein dunkles Portal."),
        ("Envelope as built. Straps are 80 mm wide, hangers 80 x 180 mm blocks, masts and tie of the truck 80 mm, tines 100 x 76 mm, frames 74 mm thick with 85 to 95 mm posts.", "Hüllmass wie gebaut. Bänder sind 80 mm breit, Schellen 80 x 180 mm grosse Klötze, Masten und Strebe des Staplers 80 mm, Zinken 100 x 76 mm, Rahmen 74 mm dick mit 85 bis 95 mm breiten Stielen."),
        ("Three ducts of one row are one stripe with a rounded outline; openings are dots of 100 to 200 mm; bend and branch are solid.", "Drei Rohre einer Lage sind ein Streifen mit gerundetem Umriss; Öffnungen sind Punkte von 100 bis 200 mm; Bogen und Abzweig sind voll."),
        ("Seams, sleeves, wedges, wheels and ground legs of the truck, every trace of use.", "Falze, Muffen, Keile, Räder und Radarme des Staplers, alle Gebrauchsspuren."))
    modelled = decisions(
        ("The pictogram in the round; every bone that moves alone keeps its own figure.", "Das Piktogramm als Körper; jeder allein bewegte Knochen behält seine eigene Figur."),
        ("Same numbers as the drawing; the dark openings are cores that stand 10 mm out of both ends.", "Gleiche Zahlen wie die Zeichnung; die dunklen Öffnungen sind Kerne, die 10 mm aus beiden Enden ragen."),
        ("All bodies are extruded; curves have three to six facets per quarter.", "Alle Körper sind extrudiert; Rundungen haben drei bis sechs Facetten je Viertel."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


s50()
s100()
s200()
s500()
