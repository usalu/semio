"""🪵️ The board of the aquarell figures in action (worker aquarell-b): one hand-placed soft body is at once the wash of the drawing (a `loft` shape in elevation, front and plan) and the body of the model (a `loft` solid), so the 2D and the 3D of a scale are one figure by construction.

Every number comes from the sheet of the asset (`🧰️aquarell/<slug>.py`). The board only does what a board does: it lays the spline of the hand through the placed sections, rounds the ends like a loaded brush tip, ranks the washes of a view by what is nearer to the viewer in the default pose (the pose every sheet and the archive show; the depiction then keeps this order wherever a pose does not reverse it against the rest pose) and spells the JSON of `representations[<scale>]` and `volumes[<scale>]`.

Frames: metres in the rest frame of the bone, u along the bone, v its normal in the sagittal plane, w lateral (left +). A section is (u, v, w, rx, ry[, exponent]); with LIMB the body runs along u (rx half depth along v, ry half width along w), with FLAT along v (rx along u, ry along w), with SIDE along w (rx along u, ry along v).
Needs `<bun> 🧰️aquarell/frames.ts <category/slug>` and `<bun> 🧰️aquarell/pose-b.ts <slug>` once per asset.
"""
import json, math, os

HERE = os.path.dirname(os.path.abspath(__file__))
CATALOG = os.path.normpath(os.path.join(HERE, "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog"))
LIMB, FLAT, SIDE = [0.5, 0.5, 0.5, 0.5], [0.70711, 0, 0, 0.70711], [0, 0, 0, 1]
STEPS = {"50": 2, "100": 1, "200": 0, "500": 0}
TONES = {"paper": 0.95, "graphite": 0.35, "shadow-blue": 0.8, "ultramarine": 0.5, "ultramarine-pale": 0.78, "burnt-sienna": 0.5, "burnt-sienna-pale": 0.82, "sap-green": 0.5, "sap-green-pale": 0.8, "yellow-ochre": 0.65, "yellow-ochre-pale": 0.85, "alizarin": 0.5, "alizarin-pale": 0.8, "neutral-tint": 0.45, "neutral-tint-pale": 0.75, "sepia": 0.3}
VIEWS = ("elevation", "front", "plan")
NEAR = {"elevation": (2, -1.0), "front": (0, 1.0), "plan": (1, 1.0)}


def n(value, digits=4):
    return round(value, digits) + 0.0


def text(en, de):
    return {"en": en, "de": de}


def turned(q, v):
    x, y, z, w = q
    tx, ty, tz = 2 * (y * v[2] - z * v[1]), 2 * (z * v[0] - x * v[2]), 2 * (x * v[1] - y * v[0])
    return (v[0] + w * tx + y * tz - z * ty, v[1] + w * ty + z * tx - x * tz, v[2] + w * tz + x * ty - y * tx)


def flowing(sections, steps):
    """🌊 The placed sections with `steps` sections laid between each pair by the spline of the hand (Catmull-Rom over centre and half extents), so a body swells and tapers without corners."""
    count = len(sections)
    if steps == 0 or count < 3:
        return list(sections)
    at = lambda i: sections[max(0, min(count - 1, i))]
    out = []
    for i in range(count - 1):
        p0, p1, p2, p3 = at(i - 1), at(i), at(i + 1), at(i + 2)
        for step in range(steps + 1):
            t = step / (steps + 1)
            blend = lambda k: 0.5 * (2 * p1[k] + (p2[k] - p0[k]) * t + (2 * p0[k] - 5 * p1[k] + 4 * p2[k] - p3[k]) * t * t + (3 * p1[k] - p0[k] - 3 * p2[k] + p3[k]) * t ** 3)
            out.append((blend(0), blend(1), blend(2), max(blend(3), 0.0005), max(blend(4), 0.0005), *p1[5:]))
    out.append(sections[-1])
    return out


def tipped(sections, cap):
    """🖌️ Both ends rounded like a loaded brush tip of the lengths `cap` (start, end; 0 a flat end), along the run of the body."""
    def tip(end, inner, length):
        d = [end[k] - inner[k] for k in range(3)]
        size = math.sqrt(sum(c * c for c in d)) or 1.0
        return [(*[end[k] + d[k] / size * length * t for k in range(3)], end[3] * s, end[4] * s, *end[5:]) for t, s in ((0.45, 0.89), (0.75, 0.66), (0.95, 0.31))]
    first, last = sections[0], sections[-1]
    start = cap[0] if cap else 0.6 * min(first[3], first[4])
    end = cap[1] if cap else 0.6 * min(last[3], last[4])
    out = list(reversed(tip(first, sections[1], start))) if start > 0 else []
    out += list(sections)
    out += tip(last, sections[-2], end) if end > 0 else []
    return out


class Figure:
    """📄 One asset on the board: every scale with its three views of washes and its body of solids."""

    def __init__(self, folder):
        self.folder = folder
        self.asset = os.path.basename(folder)
        data = json.load(open(os.path.join(HERE, "../🗑️generated/aquarell/frames", self.asset + ".json"), encoding="utf-8"))
        self.frames, self.ruler, self.materials = data["bones"], data["ruler"], set(data["materials"])
        self.posed = json.load(open(os.path.join(HERE, "../🗑️generated/aquarell/frames", self.asset + ".pose.json"), encoding="utf-8"))["bones"]
        self.shapes = {scale: {view: [] for view in VIEWS} for scale in STEPS}
        self.solids = {scale: [] for scale in STEPS}
        self.hosts = {scale: {} for scale in STEPS}
        self.boxes = {scale: [[9, 9, 9], [-9, -9, -9]] for scale in STEPS}
        self.words = {scale: {} for scale in STEPS}
        self.notes = None

    def _world(self, bone, sections, rot, posed=False):
        frame = self.posed[bone] if posed else self.frames[bone]["frame"]
        lo, hi = [9, 9, 9], [-9, -9, -9]
        for s in sections:
            centre = [frame["o"][k] + s[0] * frame["u"][k] + s[1] * frame["v"][k] + s[2] * frame["w"][k] for k in range(3)]
            axes = [turned(rot, a) for a in ((1, 0, 0), (0, 1, 0))] if rot else [(0, 1, 0), (0, 0, 1)]
            for k in range(3):
                reach = math.sqrt(sum((radius * sum(axis[j] * frame["uvw"[j]][k] for j in range(3))) ** 2 for axis, radius in zip(axes, (s[3], s[4]))))
                lo[k], hi[k] = min(lo[k], centre[k] - reach), max(hi[k], centre[k] + reach)
        return lo, hi

    def _put(self, scale, id, bone, material, swatch, role, sections, rot, on, lift, weights, tone, d2, d3, solid=None, strand=False, views=VIEWS):
        assert bone in self.frames, f"{self.asset}: unknown bone {bone}"
        assert material in self.materials, f"{self.asset}: unknown material {material}"
        assert swatch in TONES, swatch
        tone = TONES[swatch] if tone is None else tone
        spelt = []
        for s in sections:
            section = {"at": [n(s[0]), n(s[1]), n(s[2])], "rx": max(n(s[3]), 0.0005), "ry": max(n(s[4]), 0.0005)}
            if len(s) > 5 and s[5] is not None:
                section["exponent"] = s[5]
            if rot:
                section["rotation"] = rot
            spelt.append(section)
        lo, hi = self._world(bone, sections, rot)
        near_lo, near_hi = self._world(bone, sections, rot, True)
        if d2:
            host = self.hosts[scale].get(on if on else bone) if role != "body" or on else None
            for view in views:
                axis, sign = NEAR[view]
                if host:
                    host["n"] += 1
                    z = host[view] + 0.0002 * host["n"]
                else:
                    z = (near_hi[axis] if sign > 0 else -near_lo[axis]) + (lift or {}).get(view, 0.0)
                shape = {"id": id, "bone": bone, "role": role, "z": n(z), "filled": True, "tone": tone, "swatch": swatch, "kind": "loft", "sections": spelt}
                if weights:
                    shape["weights"] = weights
                assert all(other["id"] != id for other in self.shapes[scale][view]), f"{self.asset} 1:{scale} {view}: duplicate {id}"
                self.shapes[scale][view].append(shape)
            if not host and views == VIEWS:
                entry = {view: self.shapes[scale][view][-1]["z"] for view in VIEWS}
                entry["n"] = 0
                self.hosts[scale][id] = entry
                if role == "body":
                    self.hosts[scale][bone] = entry
        if d3:
            body = solid or {"kind": "loft", "sections": spelt, "capStart": True, "capEnd": True}
            out = {"id": id, "kind": body.pop("kind"), "bone": bone, "material": material, "role": role, "tone": tone, "swatch": swatch}
            if weights:
                out["weights"] = weights
            if strand:
                out["texture"] = True
            out.update(body)
            assert all(other["id"] != id for other in self.solids[scale]), f"{self.asset} 1:{scale}: duplicate solid {id}"
            self.solids[scale].append(out)
            if role != "ground":
                box = self.boxes[scale]
                for k in range(3):
                    box[0][k], box[1][k] = min(box[0][k], lo[k]), max(box[1][k], hi[k])

    def soft(self, scales, id, bone, material, swatch, sections, role="body", rot=LIMB, cap=None, on=None, lift=None, weights=None, tone=None, proud=None, d2=True, d3=True, steps=None, views=VIEWS):
        """🫧 A soft body: the wash of the three views and the solid of the model. `role="texture"` is a second wash without a line, painted over the first wash of its bone (or of `on`); `proud` (u, v, w) pushes its solid out of the first wash so the model shows it from every side; `views` keeps the wash to the views where the hand paints it (the solid stays whole)."""
        for scale in scales.split():
            flowed = tipped(flowing(sections, STEPS[scale] if steps is None else steps), cap)
            if proud and d2 and d3:
                self._put(scale, id, bone, material, swatch, role, flowed, rot, on, lift, weights, tone, True, False, views=views)
                self._put(scale, id, bone, material, swatch, role, [(s[0] + proud[0], s[1] + proud[1], s[2] + proud[2], *s[3:]) for s in flowed], rot, on, lift, weights, tone, False, True)
            else:
                self._put(scale, id, bone, material, swatch, role, flowed, rot, on, lift, weights, tone, d2, d3, views=views)

    def blob(self, scales, id, bone, material, swatch, at, radii, role="body", on=None, lift=None, tone=None, views=VIEWS, d3=True):
        """🫐 A drop of paint: an ellipsoid with the semi-axes (u, v, w), drawn as the same drop in the three views."""
        for scale in scales.split():
            cuts = (-0.95, -0.8, -0.5, 0.0, 0.5, 0.8, 0.95) if scale in ("50", "100") else (-0.92, -0.6, 0.0, 0.6, 0.92)
            sections = [(at[0] + radii[0] * t, at[1], at[2], radii[1] * math.sqrt(1 - t * t), radii[2] * math.sqrt(1 - t * t)) for t in cuts]
            self._put(scale, id, bone, material, swatch, role, sections, LIMB, on, lift, None, tone, True, False, views=views)
            self._put(scale, id, bone, material, swatch, role, [(at[0] - radii[0], at[1], at[2], radii[1], radii[2]), (at[0] + radii[0], at[1], at[2], radii[1], radii[2])], LIMB, on, lift, None, tone, False, d3, solid={"kind": "ellipsoid", "radii": [n(c, 5) for c in radii], "transform": {"translation": [n(c, 5) for c in at]}})

    def pencil(self, scales, id, bone, material, points, r=0.003, on=None, lift=None):
        """✏️ A graphite stroke through the placed points: a thin strand on the surface, the same in the drawing and on the model."""
        for scale in scales.split():
            width = r * {"50": 1, "100": 1.6, "200": 3, "500": 6}[scale]
            self._put(scale, id, bone, material, "graphite", "detail", [(*p, width, width) for p in points], None, on, lift, None, None, True, True, strand=True)

    def ground(self, scales, bone, elevation, front, plan, id="ground-wash"):
        """🌫️ The ultramarine stroke on the ground: hand-placed points in rest-pose metres (elevation: ahead, up; front: left, up; plan: ahead, left), carried by `bone`."""
        a, b, c, d, e, f = self.frames[bone]["affine"]
        det = a * d - b * c
        for scale in scales.split():
            for view, points in (("elevation", [((d * (x - e) - c * (y - f)) / det, (a * (y - f) - b * (x - e)) / det) for x, y in elevation]), ("front", front), ("plan", plan)):
                count = len(points)
                path = f"M{n(points[0][0])},{n(points[0][1])}"
                for i in range(count):
                    p0, p1, p2, p3 = points[(i - 1) % count], points[i], points[(i + 1) % count], points[(i + 2) % count]
                    path += f"C{n(p1[0] + (p2[0] - p0[0]) / 6)},{n(p1[1] + (p2[1] - p0[1]) / 6)} {n(p2[0] - (p3[0] - p1[0]) / 6)},{n(p2[1] - (p3[1] - p1[1]) / 6)} {n(p2[0])},{n(p2[1])}"
                self.shapes[scale][view].append({"id": id, "bone": bone, "role": "ground", "z": -9, "filled": True, "tone": 0.8, "swatch": "shadow-blue", "kind": "path", "d": path + "Z"})

    def says(self, scale, kind, essence, proportions, simplified, omitted):
        """💬 The decisions of the drawing (`kind="rep"`) or of the body (`kind="vol"`) of a scale, each (en, de)."""
        self.words[scale][kind] = {"essence": text(*essence), "proportions": text(*proportions), "simplified": text(*simplified), "omitted": text(*omitted)}

    def write(self):
        line = lambda item, pad: " " * pad + json.dumps(item, ensure_ascii=False)
        said = lambda words, pad: ",\n".join(" " * pad + f'"{key}": ' + json.dumps(words[key], ensure_ascii=False) for key in ("essence", "proportions", "simplified", "omitted"))
        reps, vols = [], []
        for scale in STEPS:
            if not self.solids[scale]:
                continue
            views = ",\n".join(f'            "{view}": [\n' + ",\n".join(line(shape, 14) for shape in self.shapes[scale][view]) + "\n            ]" for view in VIEWS)
            reps.append(f'      "{scale}": {{\n        "status": "authored",\n        "denominator": {scale},\n        "validRange": {json.dumps(self.ruler[scale]["validRange"])},\n        "geometry": {{\n{views}\n        }},\n        "decisions": {{\n{said(self.words[scale]["rep"], 10)}\n        }}\n      }}')
            vols.append(f'      "{scale}": {{\n        "status": "authored",\n        "denominator": {scale},\n        "body": [\n' + ",\n".join(line(solid, 10) for solid in self.solids[scale]) + f'\n        ],\n        "decisions": {{\n{said(self.words[scale]["vol"], 10)}\n        }}\n      }}')
        provenance = {"author": "Semio staffage aquarell modelling artist (Claude, aquarell-b)", "method": "handcrafted", "created": "2026-11-30", "notes": text(*self.notes)}
        document = '{\n  "$schema": "../../../../../🧬️schema/🎭️style/🔣️.json",\n  "version": "semio.staffage-style/v1",\n  "rendition": {\n    "asset": ' + json.dumps(self.asset) + ',\n    "style": "aquarell",\n    "provenance": ' + json.dumps(provenance, ensure_ascii=False) + ',\n    "representations": {\n' + ",\n".join(reps) + '\n    },\n    "volumes": {\n' + ",\n".join(vols) + "\n    }\n  }\n}\n"
        json.loads(document)
        folder = os.path.join(CATALOG, self.folder, "🎭️styles", "aquarell")
        os.makedirs(folder, exist_ok=True)
        open(os.path.join(folder, "🔣️.json"), "w", encoding="utf-8").write(document)
        for scale in STEPS:
            if not self.solids[scale]:
                continue
            rest, box = self.ruler[scale]["rest"], self.boxes[scale]
            mine = ([box[0][2], box[0][1], box[0][0]], [box[1][2], box[1][1], box[1][0]])
            off = [max(abs(mine[0][k] - rest["min"][k]), abs(mine[1][k] - rest["max"][k])) / (rest["max"][k] - rest["min"][k]) for k in range(3)]
            print(f"{self.asset} 1:{scale}: " + " ".join(f"{view} {len(self.shapes[scale][view])}" for view in VIEWS) + f" | solids {len(self.solids[scale])} | rest box off lateral {off[0] * 100:.1f}% up {off[1] * 100:.1f}% ahead {off[2] * 100:.1f}%" + ("  ENVELOPE?" if max(off) > 0.07 else ""))
