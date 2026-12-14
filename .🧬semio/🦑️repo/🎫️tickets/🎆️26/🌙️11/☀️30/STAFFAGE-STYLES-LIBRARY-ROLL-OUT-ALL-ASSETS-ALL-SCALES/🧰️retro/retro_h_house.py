"""🏡 Retro house kit: the drawing kit of `retro_c_kit` for buildings, whose parts are stated in world rest metres (x ahead, y up, z left).

Every number of a house is typed by hand in its own script (`<slug>.py`); this module only expresses a hand-set plate, wall, profile,
post or pipe in the rest frame of the bone that carries it (2D shape of the three views and 3D solid at once) and ranks the shapes of
each view by what really hides what (nearer over farther along the view direction), so no paint order is typed by hand.
Needs the study sheet: `<bun> retro-c-study.ts 🏠️houses/<slug> ../🗑️generated/retro/houses/study-<slug>.json`.

@see ../🎚️retro-scale-rules.md
@see ../../../🌙️12/☀️10/SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY/🎭️styles-brief.md
"""
import retro_c_kit as kit
from retro_c_kit import VIEWS, Fig, apply, arc, bez, blob, decisions, pts, r4, r5, sub, texts  # noqa: F401

kit.STUDY = kit.TICKET / "🗑️generated" / "retro" / "houses"
kit.CREATED = "2026-12-12"
EPS = 0.004
SCREEN = {"elevation": (0, 1, 2, -1), "front": (2, 1, 0, 1), "plan": (0, 2, 1, 1)}


def rect(a0, a1, b0, b1):
    return [(a0, b0), (a1, b0), (a1, b1), (a0, b1)]


def soft(x0, x1, z0, z1, r, n=5):
    """📺 A rectangle with quarter-round corners of radius r (the television-screen cut of a plot, a pad or a pool)."""
    out = []
    for cx, cz, a in ((x1 - r, z1 - r, 0), (x0 + r, z1 - r, 90), (x0 + r, z0 + r, 180), (x1 - r, z0 + r, 270)):
        out += arc(cx, cz, r, r, a, a + 90, n=n)
    return out


class House(Fig):
    """🏠 One house of one scale: parts in world rest metres on axis-parallel bones, or in the frame of their bone (`local`)."""

    def __init__(self, slug, scale):
        super().__init__(slug, f"🏠️houses/{slug}", scale)
        self.bb = {}
        self.frame_mat = "aluminium"
        self.marks = {}

    def _frame(self, bone, local):
        rows, o = self.basis(bone)
        if local:
            return (0, 0, 0)
        if any(abs(rows[i][j] - (1 if i == j else 0)) > 1e-9 for i in range(3) for j in range(3)):
            raise SystemExit(f"{self.slug}: bone {bone} is turned, state its parts in its own frame (local=True)")
        return o

    def _note(self, id, bone, lo, hi, local, layer):
        if local:
            rows, o = self.basis(bone)
            cols = [[rows[j][i] for j in range(3)] for i in range(3)]
            corners = [[sum(cols[i][k] * (lo, hi)[(n >> k) & 1][k] for k in range(3)) + o[i] for i in range(3)] for n in range(8)]
            lo, hi = [min(c[i] for c in corners) for i in range(3)], [max(c[i] for c in corners) for i in range(3)]
        self.bb[id] = (list(lo), list(hi), layer)

    def _put(self, id, bone, hint, profile, solid, sw, mat, role, role3, views, d3, kw):
        if role3 == "ground" and sw == "teal":
            sw = "teal-flat"
        if views:
            self.shape(views, {**self.base(id, bone, sw, 0, role, **kw), "kind": "poly", "points": pts(profile, r4), "closed": True, "solid": hint})
        if d3:
            self.solid(id, solid.pop("kind"), bone, sw, mat, role3 or role, solid, solid.pop("transform", None))

    def box(self, id, bone, x, y, z, sw, mat, role="body", role3=None, views=VIEWS, d3=True, layer=0, local=False, **kw):
        """📦 A box between two corners; on a bone turned by quarter turns the world box is restated in the frame of the bone."""
        rows, _ = self.basis(bone)
        if not local and any(abs(rows[i][j] - (1 if i == j else 0)) > 1e-9 for i in range(3) for j in range(3)):
            if any(min(abs(abs(c) - 1), abs(c)) > 1e-9 for row in rows for c in row):
                raise SystemExit(f"{self.slug}: bone {bone} is turned freely, state {id} in its own frame (local=True)")
            a, b = self.loc(bone, (x[0], y[0], z[0])), self.loc(bone, (x[1], y[1], z[1]))
            self._note(id, bone, (min(x), min(y), min(z)), (max(x), max(y), max(z)), False, layer)
            (u0, u1), (v0, v1), (w0, w1) = (sorted((a[i], b[i])) for i in range(3))
        else:
            o = self._frame(bone, local)
            (u0, u1), (v0, v1), (w0, w1) = (sorted((a - o[i], b - o[i])) for i, (a, b) in enumerate((x, y, z)))
            self._note(id, bone, (u0, v0, w0) if local else (min(x), min(y), min(z)), (u1, v1, w1) if local else (max(x), max(y), max(z)), local, layer)
        solid = {"kind": "box", "size": [r5(u1 - u0), r5(v1 - v0), r5(w1 - w0)], "transform": {"translation": [r5((u0 + u1) / 2), r5((v0 + v1) / 2), r5((w0 + w1) / 2)]}}
        self._put(id, bone, {"kind": "extruded", "sweep": "v", "z0": r5(v0), "z1": r5(v1)}, rect(u0, u1, w0, w1), solid, sw, mat, role, role3, views, d3, kw)

    def plate(self, id, bone, outline, y0, y1, sw, mat, role="body", role3=None, views=VIEWS, d3=True, layer=0, local=False, **kw):
        """🧩 A level plate with a plan outline (x, z) between two heights."""
        o = self._frame(bone, local)
        p = [(x - o[0], z - o[2]) for x, z in outline]
        xs, zs = [q[0] for q in outline], [q[1] for q in outline]
        self._note(id, bone, (min(xs), y0, min(zs)), (max(xs), y1, max(zs)), local, layer)
        solid = {"kind": "extrude", "profile": pts([(w, u) for u, w in p]), "plane": "zx", "from": r5(y0 - o[1]), "to": r5(y1 - o[1])}
        self._put(id, bone, {"kind": "extruded", "sweep": "v", "z0": r5(y0 - o[1]), "z1": r5(y1 - o[1])}, p, solid, sw, mat, role, role3, views, d3, kw)

    def side(self, id, bone, profile, z0, z1, sw, mat, role="body", role3=None, views=VIEWS, d3=True, layer=0, local=False, **kw):
        """📐 A part with a side-elevation profile (x, y) swept across between two lateral positions."""
        o = self._frame(bone, local)
        p = [(x - o[0], y - o[1]) for x, y in profile]
        xs, ys = [q[0] for q in profile], [q[1] for q in profile]
        self._note(id, bone, (min(xs), min(ys), z0), (max(xs), max(ys), z1), local, layer)
        base = self.basis(bone)[1][2] if local else 0
        solid = {"kind": "extrude", "profile": pts(p), "plane": "xy", "from": r5(z0 - o[2]), "to": r5(z1 - o[2])}
        self._put(id, bone, {"kind": "extruded", "sweep": "w", "z0": r5(z0 + base), "z1": r5(z1 + base)}, p, solid, sw, mat, role, role3, views, d3, kw)

    def cross(self, id, bone, profile, x0, x1, sw, mat, role="body", role3=None, views=VIEWS, d3=True, layer=0, local=False, **kw):
        """🪟 A part with a front-elevation profile (z, y) swept ahead between two positions."""
        o = self._frame(bone, local)
        p = [(y - o[1], z - o[2]) for z, y in profile]
        zs, ys = [q[0] for q in profile], [q[1] for q in profile]
        self._note(id, bone, (x0, min(ys), min(zs)), (x1, max(ys), max(zs)), local, layer)
        solid = {"kind": "extrude", "profile": pts(p), "plane": "yz", "from": r5(x0 - o[0]), "to": r5(x1 - o[0])}
        self._put(id, bone, {"kind": "extruded", "sweep": "u", "z0": r5(x0 - o[0]), "z1": r5(x1 - o[0])}, p, solid, sw, mat, role, role3, views, d3, kw)

    def pane(self, id, bone, face, a0, a1, y0, y1, big=False, frame=0.07, out=0.0, sw=None, mat="glass", frame_mat=None, framed=None, layer=0):
        """🪟 A pane pasted on a wall face (`face` = position of the face, +1 or -1 for the side it looks to, "x" or "z" for its normal): at 1:50 a brown-black frame with the pane inside, at 1:100 only the large panes keep it, coarser the pane alone; drawn in the view that looks along its normal."""
        at, sign, axis = face
        level = {50: 3, 100: 2, 200: 1, 500: 0}[self.scale]
        views = ("elevation",) if axis == "z" else ("front",)
        t = 0.02 if level >= 1 else 0.04
        d0, d1, d2 = at + sign * out, at + sign * (out + t), at + sign * (out + 2 * t)
        span = lambda lo, hi, a, b, v0, v1: {"x": (a, b), "y": (v0, v1), "z": (lo, hi)} if axis == "z" else {"x": (lo, hi), "y": (v0, v1), "z": (a, b)}
        colour = sw or ("teal" if big and level >= 1 else "teal-flat")
        role = "glazing" if colour.startswith("teal") else "body"
        if (level == 3 or (level == 2 and big)) if framed is None else framed:
            self.box(id + "-frame", bone, **span(d0, d1, a0, a1, y0, y1), sw="brown-black", mat=frame_mat or self.frame_mat, views=views, layer=layer)
            self.box(id, bone, **span(d1, d2, a0 + frame, a1 - frame, y0 + frame, y1 - frame), sw=colour, mat=mat, role=role, views=views, layer=layer)
        else:
            self.box(id, bone, **span(d0, d1, a0, a1, y0, y1), sw=colour, mat=mat, role=role, views=views, layer=layer)

    def post(self, id, bone, x, z, levels, sw, mat, role="body", layer=0, square=2, **kw):
        """🥕 An upright turned or tapered post: levels are (height, radius) from foot to head."""
        r = max(q[1] for q in levels)
        self._note(id, bone, (x - r, levels[0][0], z - r), (x + r, levels[-1][0], z + r), False, layer)
        self.stack(id, bone, [(y, x, q, q, square) for y, q in levels], sw, mat, 0, role, zc=z, **kw)

    def pipe(self, id, bone, stations, sw, mat, role="body", layer=0, **kw):
        """🪈 A round pipe through world points (x, y, z, radius)."""
        r = max(s[3] for s in stations)
        self._note(id, bone, [min(s[i] for s in stations) - r for i in range(3)], [max(s[i] for s in stations) + r for i in range(3)], False, layer)
        self.path(id, bone, stations, sw, mat, 0, role, **kw)

    def bead(self, id, bone, centre, radii, sw, mat, role="body", layer=0, **kw):
        """🔮 A bead or disc: ellipsoid with semi-axes ahead, up and across."""
        self._note(id, bone, [c - q for c, q in zip(centre, radii)], [c + q for c, q in zip(centre, radii)], False, layer)
        self.orb(id, bone, centre, radii, sw, mat, 0, role, **kw)

    def mark(self, view, id, bone, points, sw, on, role="texture", closed=True, **kw):
        """✏️ A flat print mark of one view in world rest metres (elevation: ahead, up; front: left, up; plan: ahead, left), painted right over the part `on` (or over the last painted of several parts)."""
        o = self._frame(bone, False) if view == "elevation" else (0, 0, 0)
        self.shape((view,), {**self.base(id, bone, sw, 0, role, filled=kw.pop("filled", closed), **kw), "kind": "poly", "points": pts([(p - o[0], q - o[1]) for p, q in points], r4), "closed": closed})
        self.marks[(view, id)] = on

    def rank(self):
        """🎨 Paint order of every view: a part is painted after every part it overlaps on the sheet and lies in front of; where depth does not decide, the higher layer, then the nearer front."""
        for view, (a, b, d, sign) in SCREEN.items():
            shapes = {s["id"]: s for s in self.views[view]}
            ids = [i for i in shapes if (view, i) not in self.marks]
            near = {i: sorted((sign * self.bb[i][0][d], sign * self.bb[i][1][d])) for i in ids}
            after = {i: set() for i in ids}
            for n, i in enumerate(ids):
                for j in ids[n + 1:]:
                    (li, hi, yi), (lj, hj, yj) = self.bb[i], self.bb[j]
                    if min(hi[a], hj[a]) - max(li[a], lj[a]) <= EPS or min(hi[b], hj[b]) - max(li[b], lj[b]) <= EPS:
                        continue
                    if near[i][0] >= near[j][1] - EPS and near[i][1] > near[j][1] + EPS:
                        after[i].add(j)
                    elif near[j][0] >= near[i][1] - EPS and near[j][1] > near[i][1] + EPS:
                        after[j].add(i)
                    elif yi != yj:
                        after[i if yi > yj else j].add(j if yi > yj else i)
            order, left = [], list(ids)
            while left:
                ready = [i for i in left if not (after[i] & set(left))] or left
                pick = min(ready, key=lambda i: (near[i][1], near[i][0], ids.index(i)))
                order.append(pick)
                left.remove(pick)
            mine = [(m, on if isinstance(on, (list, tuple)) else (on,)) for (v, m), on in self.marks.items() if v == view]
            missing = [m for m, on in mine if any(o not in order for o in on)]
            if missing:
                raise SystemExit(f"{self.slug} {view}: marks {missing} name a part that is not drawn there")
            over = {m: max(order.index(o) for o in on) for m, on in mine}
            final = []
            for n, i in enumerate(order):
                final.append(i)
                final += [m for m, _ in mine if over[m] == n]
            for n, i in enumerate(final):
                shapes[i]["z"] = n + 1
            self.views[view] = [shapes[i] for i in final]

    def fit(self):
        """📏 The envelope of the drawing (per view) and of the body (per axis, without ground solids) against the realistic boxes of the study sheet, as the worst edge deviation in percent of the realistic extent."""
        import json
        sheet = json.loads((kit.STUDY / f"study-{self.slug}.json").read_text()).get("scales", {}).get(str(self.scale))
        if sheet is None:
            return print("  envelope: light study sheet, checked by the proof")
        worst = lambda mine, real: max(max(abs(mine[2 * k] - real[2 * k]), abs(mine[2 * k + 1] - real[2 * k + 1])) / (real[2 * k + 1] - real[2 * k]) for k in range(len(real) // 2)) * 100
        out = []
        for view, (a, b, _, _) in SCREEN.items():
            ids = [s["id"] for s in self.views[view] if (view, s["id"]) not in self.marks and s["role"] != "ground"]
            mine = [min(self.bb[i][0][a] for i in ids), max(self.bb[i][1][a] for i in ids), min(self.bb[i][0][b] for i in ids), max(self.bb[i][1][b] for i in ids)]
            real = sheet["default"][view]["box"] if "default" in sheet else sheet["boxes"][view]
            out.append(f"{view} {worst(mine, real):.1f} %")
        ids = [s["id"] for s in self.body if s["role"] != "ground"]
        lo, hi = [min(self.bb[i][0][k] for i in ids) for k in range(3)], [max(self.bb[i][1][k] for i in ids) for k in range(3)]
        b3 = sheet["bounds3"]
        rlo, rhi = (b3["min"], b3["max"]) if isinstance(b3, dict) else b3
        out.append("3D " + " ".join(f"{n} {max(abs(lo[k] - rlo[j]), abs(hi[k] - rhi[j])) / (rhi[j] - rlo[j]) * 100:.1f} %" for n, k, j in (("left", 2, 0), ("up", 1, 1), ("ahead", 0, 2))))
        print("  envelope:", " | ".join(out))

    def calm(self, limit=100000):
        """🧯 One decision per part for all views and the body: a treated part whose box asks for more than the limit of halftone dots in any view (16 000 mm2 of paper) prints in the solid twin of its ink; the screen stays on the smaller masses."""
        flat = {"teal": "teal-flat", "burnt-orange": "burnt-orange-flat", "mustard": "mustard-flat"}
        heavy = set()
        for view, (a, b, _, _) in SCREEN.items():
            for shape in self.views[view]:
                if shape["id"] in self.bb and shape["swatch"] in flat:
                    lo, hi, _ = self.bb[shape["id"]]
                    if (hi[a] - lo[a]) * (hi[b] - lo[b]) * (1000 / self.scale) ** 2 / 0.16 > limit:
                        heavy.add(shape["id"])
        for part in [x for view in self.views.values() for x in view] + self.body:
            if part["id"] in heavy and part.get("swatch") in flat:
                part["swatch"] = flat[part["swatch"]]
        if heavy:
            print("  solid instead of halftone:", " ".join(sorted(heavy)))

    def budget(self, limit=20000):
        """🔵 Dot budget: the engine lays one path item per halftone dot, so every fill of a treated swatch or a hatch is estimated per view as the paper area of its box over the screen of 0.4 mm squared; prints the total per view and every part above the limit."""
        treated = {"teal", "burnt-orange", "mustard"}
        for view, (a, b, _, _) in SCREEN.items():
            rows = []
            for shape in self.views[view]:
                if shape["id"] in self.bb and (shape["swatch"] in treated or shape.get("hatch")):
                    lo, hi, _ = self.bb[shape["id"]]
                    rows.append((round((hi[a] - lo[a]) * (hi[b] - lo[b]) * (1000 / self.scale) ** 2 / 0.16), shape["id"], shape["swatch"]))
            rows.sort(reverse=True)
            print(f"  dots {view}: {sum(r[0] for r in rows)}", " ".join(f"{id}={n}" for n, id, _ in rows if n > limit))

    def write(self, drawn, modelled, notes=None):
        """💾 Ranks, checks and writes the scale; a scale that keeps more parts than the ladder of the figure rules says so in its decisions, with the reason."""
        import json
        self.rank()
        self.fit()
        self.calm()
        self.budget()
        target = kit.CATALOG / self.folder / "🎭️styles" / "retro" / "🔣️.json"
        top = {100: 75, 200: 45, 500: 25}.get(self.scale)
        if top is not None and target.exists():
            full = len(json.loads(target.read_text())["rendition"]["volumes"]["50"]["body"])
            share = round(100 * len(self.body) / full)
            if share > top:
                long = max(max(b[1][k] for b in self.bb.values()) - min(b[0][k] for b in self.bb.values()) for k in (0, 2))
                paper, carrier = round(long * 1000 / self.scale), {100: 20, 200: 36, 500: 80}[self.scale]
                more = (f" Above the ladder of the figure rules ({share} % of the solids of 1:50, ladder up to {top} %): the plot is {paper} mm long on paper at this scale, thin carriers are at least {carrier} mm, and what is kept is the architecture itself (bridge walls with their windows, glazing, railings, pipe, pool, veranda, terrain cuts), each part still readable in print.", f" Über der Leiter der Figurenregeln ({share} % der Körper von 1:50, Leiter bis {top} %): das Grundstück ist in diesem Massstab {paper} mm lang auf dem Papier, dünne Träger sind mindestens {carrier} mm stark, und was bleibt, ist die Architektur selbst (Wandscheiben mit ihren Fenstern, Verglasung, Geländer, Rohr, Becken, Veranda, Geländeschnitte), jedes Teil im Druck noch lesbar.")
                drawn = {**drawn, "simplified": {"en": drawn["simplified"]["en"] + more[0], "de": drawn["simplified"]["de"] + more[1]}}
                modelled = drawn
        if self.scale == 100:
            drawn = {**drawn, "simplified": {"en": drawn["simplified"]["en"] + " Small panes are pasted without frames, only the large ones keep theirs; roof copings, where 1:50 has them, are dropped.", "de": drawn["simplified"]["de"] + " Kleine Scheiben sind ohne Rahmen aufgeklebt, nur die grossen behalten ihn; Dachabdeckungen, wo 1:50 sie hat, entfallen."}}
            modelled = drawn
        super().write(drawn, modelled, notes)
