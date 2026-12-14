"""🏠 The kit of the houses lane on top of `board.py` and `c_kit.py`: a house on its site block painted in rest-world metres (x ahead = east, y up, z left = north).

The side elevation looks from the south (x to the right), the front from the east (z to the right), the plan from above (x to the right, z up); the light falls from the upper left of every view.
The kit places nothing itself: a sheet `<slug>.py` gives every wash its own box, its own sway (how far each edge bows, in metres, outward positive) and its own depth; the kit lays the spline, carries
the stroke into the frame of its bone, ranks the strokes of a view from far to near by the depth they were given and spells the soft bodies of the model.

Usage: `from h_kit import *`, `p = House("<slug>", 100, PALETTE)`, washes and bodies, `p.finish(decisions, volume_decisions, notes)`.
"""
import os, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import board
from board import *
from c_kit import Kit
from garden import orient

board.AUTHOR = "Semio staffage aquarell modelling artist (Claude)"
board.CREATED = "2026-12-12"
FAR = -1e6


def edge(a, b, bows, normal):
    """〰️ The hand-set points between two corners: each bow pushes one evenly spaced point off the ruled line along `normal`."""
    bows = bows if isinstance(bows, (tuple, list)) else (bows,)
    count = len(bows) + 1
    return [(a[0] + (b[0] - a[0]) * (i + 1) / count + normal[0] * bow, a[1] + (b[1] - a[1]) * (i + 1) / count + normal[1] * bow) for i, bow in enumerate(bows)]


def quad(a0, b0, a1, b1, sway):
    """▭ A freehand rectangle: corners where the brush is lifted and the bows of top, right, bottom and left."""
    top, right, bottom, left = sway
    return [(a0, b1, K), *edge((a0, b1), (a1, b1), top, (0, 1)), (a1, b1, K), *edge((a1, b1), (a1, b0), right, (1, 0)), (a1, b0, K), *edge((a1, b0), (a0, b0), bottom, (0, -1)), (a0, b0, K), *edge((a0, b0), (a0, b1), left, (-1, 0))]


class House(Kit):
    """🏡 One house at one scale."""

    def __init__(self, slug, scale, palette):
        self.slug = slug
        super().__init__("🏠️houses/" + slug, scale)
        self.palette, self.depth, self.scale = palette, {E_: {}, F_: {}, P_: {}}, int(scale)
        self.terrain, self.drawn, self.built = ("soil", "lawn", "path", "street", "slope"), {E_: [], F_: [], P_: []}, []
        self.floor = 0.0
        self.level = {50: 3, 100: 2, 200: 1, 500: 0}[self.scale]
        self.brush = None

    def loaded(self, sway):
        """🖌️ The same hand on a smaller sheet: with `brush` set, a sway written for 1:50 keeps at most (9, 2, 1, 1) bows per edge and bows (1, 1.6, 2.6, 6) times as far, so the edge stays 1 to 2 % of the form on paper with fewer placed points."""
        if not self.brush: return sway
        keep, far = (1, 1, 2, 9)[self.level], (6, 2.6, 1.6, 1)[self.level]
        return tuple(tuple(b * far for b in (edge_ if isinstance(edge_, (tuple, list)) else (edge_,))[:keep]) for edge_ in sway)

    def at(self, level):
        """🔍 Whether this scale is at least as rich as `level` (3: 1:50, 2: 1:100, 1: 1:200, 0: 1:500)."""
        return self.level >= level

    def here(self, bone, point):
        frame = self.s.bones[bone]["frame"]
        return tuple(sum((p - o) * s for p, o, s in zip(point, frame["o"], frame[a])) for a in "uvw")

    def _rank(self, view, id, depth, points=None):
        self.depth[view][id] = depth
        if points and depth != FAR and not id.startswith(self.terrain): self.drawn[view] += [q[:2] for q in points]

    def agreement(self):
        """📏 How far the box of the modelled house (ground solids and what lies under the lawn level `floor` left out) leaves the box of the drawn house (terrain washes and ground washes left out), per view, relative to the drawn extent."""
        out = {}
        for view, (i, j) in ((E_, (0, 1)), (F_, (2, 1)), (P_, (0, 2))):
            a = [f(q[k] for q in self.drawn[view]) for f in (min, max) for k in (0, 1)]
            b = [f(max(q[k], self.floor) if k == 1 else q[k] for q in self.built) for f in (min, max) for k in (i, j)]
            out[view] = max(abs(a[n] - b[n]) / (a[2 + n % 2] - a[n % 2]) for n in range(4))
        return out

    def wash(self, view, id, bone, ink, points, depth, role="body", hatch=None, holes=(), curve=True):
        """💧 A first wash inside its pencil line, placed in the coordinates of the view."""
        _, swatch, tone = self.palette[ink]
        self.s.wash(view, id, bone, points, swatch, tone, 0, role=role, hatch=hatch, holes=holes, curve=curve)
        self._rank(view, id, depth, points)

    def reserve(self, view, id, bone, points, depth):
        """⬜ Opaque paper under a wash that stands in front of washes of its own bone: the style knocks the paper out once per bone, so a wall or roof would let the parts of the same bone behind it show through; role `glazing` is the one the style paints flat and without a line."""
        self.s._stroke(view, id, bone, [q[:2] for q in points], "paper", 0.97, 0, "glazing", True, False, True, None)
        self.depth[view][id] = depth

    def touch(self, view, id, bone, ink, points, depth, hatch=None):
        """🌊 A second wash without a line."""
        _, swatch, tone = self.palette[ink]
        self.s.glaze(view, id, bone, points, swatch, tone, 0, hatch=hatch)
        self._rank(view, id, depth, points)

    def line(self, view, id, bone, points, depth, closed=False):
        """✏️ A graphite stroke."""
        self.s.pencil(view, id, bone, points, 0, closed=closed)
        self._rank(view, id, depth, points)

    def cast(self, view, id, bone, points):
        """🌫️ The ultramarine wash on the ground."""
        self.s.ground(view, id, bone, points)
        self._rank(view, id, FAR)

    def rect(self, view, id, bone, ink, a0, b0, a1, b1, sway, depth, role="body", hatch=None):
        """▭ A freehand rectangular wash."""
        (self.touch if role == "texture" else self.wash)(view, id, bone, ink, quad(a0, b0, a1, b1, self.loaded(sway)), depth, **({} if role == "texture" else {"role": role}), hatch=hatch)


    def mass(self, id, bone, ink, X, Y, Z, role="body", exp=12, ease=0.05, swell=(0.0, 0.0), lean=(0.0, 0.0)):
        """🧊 A soft block of the model: a loft rising along y through rounded sections, eased at foot and head, swelling and leaning by hand."""
        material, swatch, tone = self.palette[ink]
        cx, cz, hx, hz = (X[0] + X[1]) / 2, (Z[0] + Z[1]) / 2, (X[1] - X[0]) / 2, (Z[1] - Z[0]) / 2
        e = min(ease, 0.3 * (Y[1] - Y[0]), 0.45 * hx, 0.45 * hz)
        rings = [(cx, Y[0], cz, hx - 0.7 * e, hz - 0.7 * e), (cx, Y[0] + e, cz, hx, hz), (cx + lean[0], (Y[0] + Y[1]) / 2, cz + lean[1], hx + swell[0], hz + swell[1]), (cx, Y[1] - e, cz, hx, hz), (cx, Y[1], cz, hx - 0.7 * e, hz - 0.7 * e)]
        frame = self.s.bones[bone]["frame"]
        q = orient([[frame[a][0], -frame[a][2], frame[a][1]] for a in "uvw"])
        self.add(soft(id, bone, material, swatch, [(*self.here(bone, ring_[:3]), ring_[3], ring_[4], exp) for ring_ in rings], rot=q, tone=tone, role=role))
        if role != "ground": self.built += [(X[0] - max(swell[0], 0), Y[0], Z[0] - max(swell[1], 0)), (X[1] + max(swell[0], 0), Y[1], Z[1] + max(swell[1], 0))]

    def rings(self, id, bone, ink, rings, role="body", exp=12):
        """🪜 A soft body of the model through hand-placed level rings (centre x, y, centre z, half x, half z), rising along y: vaults, gables, tapering things."""
        material, swatch, tone = self.palette[ink]
        frame = self.s.bones[bone]["frame"]
        q = orient([[frame[a][0], -frame[a][2], frame[a][1]] for a in "uvw"])
        self.add(soft(id, bone, material, swatch, [(*self.here(bone, r[:3]), r[3], r[4], exp) for r in rings], rot=q, tone=tone, role=role))
        if role != "ground": self.built += [(r[0] + s * r[3], r[1], r[2] + s * r[4]) for r in rings for s in (-1, 1)]

    def prism(self, id, bone, ink, outline, Y, role="body", radius=0.05):
        """🔷 A body of the model with a hand-placed plan outline (world x, z, counter-clockwise seen from above) pushed from Y[0] to Y[1], corners eased; for bones that are not turned."""
        material, swatch, tone = self.palette[ink]
        if sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(outline, outline[1:] + outline[:1])) < 0: outline = outline[::-1]
        placed = [self.here(bone, (x, Y[0], z)) for x, z in outline]
        top = self.here(bone, (outline[0][0], Y[1], outline[0][1]))[1]
        self.add(cut(id, bone, material, swatch, [(q[2], q[0]) for q in placed], "zx", placed[0][1], top, role=role, tone=tone))
        if role != "ground": self.built += [(x, y, z) for x, z in outline for y in Y]

    def section(self, id, bone, ink, profile, X, role="body", radius=0.05):
        """⛰️ A body of the model with a hand-placed long section (world z, y) pushed across from X[0] to X[1]: hills, banks, ramps; for bones that are not turned."""
        material, swatch, tone = self.palette[ink]
        if sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(profile, profile[1:] + profile[:1])) < 0: profile = profile[::-1]
        placed = [self.here(bone, (X[0], y, z)) for z, y in profile]
        far = self.here(bone, (X[1], profile[0][1], profile[0][0]))[0]
        self.add(cut(id, bone, material, swatch, [(q[1], q[2]) for q in placed], "yz", placed[0][0], far, role=role, tone=tone))
        if role != "ground": self.built += [(x, y, z) for z, y in profile for x in X]

    def face(self, id, bone, ink, profile, Z, role="body", radius=0.05):
        """📐 A body of the model with a hand-placed cross section (world x, y) pushed along from Z[0] to Z[1]: stairs, gables; for bones that are not turned."""
        material, swatch, tone = self.palette[ink]
        placed = [self.here(bone, (x, y, Z[0])) for x, y in profile]
        far = self.here(bone, (profile[0][0], profile[0][1], Z[1]))[2]
        self.add(cut(id, bone, material, swatch, [(q[0], q[1]) for q in placed], "xy", placed[0][2], far, role=role, tone=tone))
        if role != "ground": self.built += [(x, y, z) for x, y in profile for z in Z]

    def block(self, id, bone, ink, X, Y, Z, e=None, f=None, p=None, role="body", solid="body", hatch=None, **body):
        """🧱 A mass: its wash in every view that is given a sway (elevation `e`, front `f`, plan `p`) and its soft body."""
        if e is not None: self.rect(E_, id, bone, ink, X[0], Y[0], X[1], Y[1], e, -Z[0], role, hatch)
        if f is not None: self.rect(F_, id, bone, ink, Z[0], Y[0], Z[1], Y[1], f, X[1], role, hatch)
        if p is not None: self.rect(P_, id, bone, ink, X[0], Z[0], X[1], Z[1], p, Y[1], role, hatch)
        if solid: self.mass(id, bone, ink, X, Y, Z, role=solid, **body)

    def pane(self, id, bone, ink, face, a0, a1, y0, y1, at, sway=None, proud=0.03, thick=0.07, role="glazing", solid="glazing", lift=0.01):
        """🪟 A flat touch on a face: `s`/`n` at z = `at` from x a0 to a1, `e`/`w` at x = `at` from z a0 to a1; drawn where the view shows the face (south in the elevation, east in the front), a thin body proud of the face in the model."""
        if sway is not None and face == "s": self.rect(E_, id, bone, ink, a0, y0, a1, y1, sway, -at + lift, role)
        if sway is not None and face == "e": self.rect(F_, id, bone, ink, a0, y0, a1, y1, sway, at + lift, role)
        if not solid: return
        out = {"s": -1, "n": 1, "e": 1, "w": -1}[face] * (proud - thick / 2)
        if face in "sn": self.mass(id, bone, ink, (a0, a1), (y0, y1), (at + out - thick / 2, at + out + thick / 2), role=solid, ease=0.02)
        else: self.mass(id, bone, ink, (at + out - thick / 2, at + out + thick / 2), (y0, y1), (a0, a1), role=solid, ease=0.02)

    def lid(self, id, bone, ink, X, Z, at, sway=None, proud=0.03, thick=0.07, role="texture", solid="texture", lift=0.01):
        """🔝 A flat touch on a horizontal face at y = `at`, drawn in the plan."""
        if sway is not None: self.rect(P_, id, bone, ink, X[0], Z[0], X[1], Z[1], sway, at + lift, role)
        if solid: self.mass(id, bone, ink, X, (at + proud - thick, at + proud), Z, role=solid, ease=0.02)

    def pipe(self, id, bone, ink, points, views=ALL, role="body", line=True):
        """🟡 One brush line through placed world points (x, y, z, radius): the same soft body in the three views and in the model."""
        material, swatch, tone = self.palette[ink]
        placed = [(*self.here(bone, q[:3]), q[3], q[3]) for q in points]
        self.tube(id, bone, placed, swatch, material, tone, 0, line=line, views=views, role=role, tips=False)
        for view, depth in ((E_, -min(q[2] for q in points)), (F_, max(q[0] for q in points)), (P_, max(q[1] for q in points))):
            if view in views: self._rank(view, id, depth, [{E_: (q[0] + d, q[1] + d), F_: (q[2] + d, q[1] + d), P_: (q[0] + d, q[2] + d)}[view] for q in points for d in (-q[3], q[3])])
        self.built += [(q[0] + d, q[1] + d, q[2] + d) for q in points for d in (-q[3], q[3])]

    def lump(self, id, bone, ink, X, Y, Z, role="texture", **body):
        """🫧 A body only the model has (a second wash standing proud of its first)."""
        self.mass(id, bone, ink, X, Y, Z, role=role, **body)

    def leave(self, cuts):
        """✂️ The generalisation of this scale named by hand: per view (and "model" for the solids) the ids left out, as words with `*`, `?` and `[…]` for numbered rows; every word must name a part, and the names go into the decisions."""
        import fnmatch
        self.left = {}
        for where, words in cuts.items():
            parts = self.solids if where == "model" else self.s.views[where]
            for word in words.split():
                hit = [part for part in parts if fnmatch.fnmatchcase(part["id"], word)]
                assert hit, f"{self.slug} 1:{self.s.scale} {where}: nothing is called {word}"
                for part in hit: parts.remove(part)
                self.left.setdefault("model" if where == "model" else "drawing", []).extend(part["id"] for part in hit)

    def finish(self, decisions, volume_decisions, notes):
        """💾 Ranks every view from far to near and writes the scale."""
        import re
        named = lambda ids: ", ".join(dict.fromkeys(re.sub(r"(-[a-z])?-?\d+$", "", id).replace("-", " ") for id in ids))
        also = lambda entry, ids: {**entry, "omitted": (entry["omitted"][0] + " Left out by hand at this scale: " + named(ids) + ".", entry["omitted"][1] + " In diesem Massstab von Hand weggelassen (Teilnamen des Modells): " + named(ids) + ".")} if ids else entry
        left = getattr(self, "left", {})
        decisions, volume_decisions = also(decisions, left.get("drawing")), also(volume_decisions, left.get("model"))
        for view, shapes in self.s.views.items():
            order = sorted(range(len(shapes)), key=lambda i: (self.depth[view].get(shapes[i]["id"], 0), i))
            ranked = [shapes[i] for i in order]
            for z, shape in enumerate(ranked): shape["z"] = 0 if shape["role"] == "ground" else z + 1
            shapes[:] = ranked
        if self.s.scale != 50:  # the count of a compound against the typical count of one object (scale rules), said in the decisions
            count = max(len([shape for shape in shapes if shape["role"] != "ground"]) for shapes in self.s.views.values())
            sizes = [max(max(n[0::2]) - min(n[0::2]), max(n[1::2]) - min(n[1::2])) for shapes in self.s.views.values() for shape in shapes for n in [[float(x) for x in re.findall(r"-?\d+\.?\d*", shape.get("d", ""))]] if len(n) >= 4]
            least = f"{min(sizes) * 1000 / self.s.scale:.1f}"
            more = lambda entry, en, de: {**entry, "simplified": (entry["simplified"][0] + " " + en, entry["simplified"][1] + " " + de)}
            decisions = more(decisions, f"Count: {count} washes in the fullest view, more than the typical count of one object at this scale, because a house with its plot is a compound of objects (terrain, street, each box of the house, its glazing, the row of tiny windows, pool, deck, court, pipe); each of them follows the wash ladder of this scale on its own, and the smallest wash measures {least} mm on paper.", f"Anzahl: {count} Lavierungen in der vollsten Ansicht, mehr als die typische Anzahl eines Objekts in diesem Massstab, weil ein Haus mit Grundstück eine Gruppe von Objekten ist (Gelände, Strasse, jeder Kasten des Hauses, seine Verglasung, die Reihe winziger Fenster, Pool, Deck, Spielfeld, Rohr); jedes folgt für sich der Lavierungsleiter dieses Massstabs, und die kleinste Lavierung misst {least.replace('.', ',')} mm auf dem Papier.")
            volume_decisions = more(volume_decisions, f"Count: {len(self.solids)} solids, more than the typical count of one object at this scale, for the same reason: every box, pane, window pad, terrain wedge and pipe of the compound is one solid on its bone, as the drawing of this scale shows it.", f"Anzahl: {len(self.solids)} Körper, mehr als die typische Anzahl eines Objekts in diesem Massstab, aus demselben Grund: Jeder Kasten, jede Scheibe, jedes Fensterfeld, jeder Geländekeil und jedes Rohr der Gruppe ist ein Körper an seinem Knochen, wie ihn die Zeichnung dieses Massstabs zeigt.")
        words = lambda entry: {key: text(*entry[key]) for key in ("essence", "proportions", "simplified", "omitted")}
        self.write(words(decisions), words(volume_decisions), text(*notes))
        os.makedirs(os.path.join(board.GENERATED, "terrain"), exist_ok=True)
        with open(os.path.join(board.GENERATED, "terrain", self.slug + ".txt"), "w", encoding="utf-8") as file: file.write(",".join(self.terrain))
        print("  house proper, 3D box against 2D box: " + ", ".join(f"{view} {100 * d:.1f} %" for view, d in self.agreement().items()))
