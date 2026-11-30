"""🎨 Drawing board of the aquarell style: writes the style document and the six approval renditions from the hand-placed strokes of the `🧰️aquarell-art-*.py` sheets.

Every coordinate in the sheets is placed by hand in rest-pose metres (side elevation: ahead, up; front: left, up; plan: ahead, left). The board only does what a drawing board does:
it lays a spline through the placed points (`curve`), carries side-elevation strokes into the frame of their bone and writes the JSON.

Usage: repo ./🧰️aquarell-frames.ts 🗑️generated/aq-frames.json && python3 🧰️aquarell-author.py [asset…]
"""
import glob, json, os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
CATALOG = os.path.normpath(os.path.join(HERE, "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog"))
FRAMES = json.load(open(os.path.join(HERE, "🗑️generated/aq-frames.json")))
LIMB = [0.5, 0.5, 0.5, 0.5]


def n(value):
    return round(value, 4) + 0.0


def spline(points, closed):
    """🪢 A cubic Bézier path through the placed points (Catmull-Rom, tension one sixth)."""
    count = len(points)
    at = (lambda i: points[i % count]) if closed else (lambda i: points[max(0, min(count - 1, i))])
    d = f"M{n(points[0][0])},{n(points[0][1])}"
    for i in range(count if closed else count - 1):
        p0, p1, p2, p3 = at(i - 1), at(i), at(i + 1), at(i + 2)
        c1 = (p1[0] + (p2[0] - p0[0]) / 6, p1[1] + (p2[1] - p0[1]) / 6)
        c2 = (p2[0] - (p3[0] - p1[0]) / 6, p2[1] - (p3[1] - p1[1]) / 6)
        d += f"C{n(c1[0])},{n(c1[1])} {n(c2[0])},{n(c2[1])} {n(p2[0])},{n(p2[1])}"
    return d + ("Z" if closed else "")


def flowing(sections, steps=3):
    """🌊 The placed sections of a soft body with `steps` sections laid between each pair by the spline of the strokes (Catmull-Rom over position and half extents), so the body swells and tapers without corners."""
    count = len(sections)
    at = lambda i: sections[max(0, min(count - 1, i))]
    out = []
    for i in range(count - 1):
        p0, p1, p2, p3 = at(i - 1), at(i), at(i + 1), at(i + 2)
        for step in range(steps + 1):
            t = step / (steps + 1)
            blend = lambda k: 0.5 * (2 * p1[k] + (p2[k] - p0[k]) * t + (2 * p0[k] - 5 * p1[k] + 4 * p2[k] - p3[k]) * t * t + (3 * p1[k] - p0[k] - 3 * p2[k] + p3[k]) * t ** 3)
            out.append((p1[0] + (p2[0] - p1[0]) * t, blend(1), blend(2), max(blend(3), 0.0005), max(blend(4), 0.0005), *p1[5:]))
    out.append(sections[-1])
    return out


class Sheet:
    """📄 One asset on the board: three views of strokes bound to bones."""

    def __init__(self, folder, lift=0.0):
        self.folder = folder
        self.asset = os.path.basename(folder)
        self.frames = FRAMES[self.asset]
        self.lift = lift
        self.views = {"elevation": [], "front": [], "plan": []}
        self.decisions = None
        self.notes = None

    def _add(self, view, shape):
        if shape["bone"] not in self.frames:
            raise SystemExit(f"{self.asset}: unknown bone {shape['bone']}")
        if any(other["id"] == shape["id"] for other in self.views[view]):
            raise SystemExit(f"{self.asset} {view}: duplicate id {shape['id']}")
        self.views[view].append(shape)

    def _local(self, view, bone, points):
        if view == "elevation":
            a, b, c, d, e, f = self.frames[bone]["affine"]
            det = a * d - b * c
            return [((d * (x - e) - c * (y - self.lift - f)) / det, (a * (y - self.lift - f) - b * (x - e)) / det) for x, y in points]
        if view == "front":
            return [(x, y - self.lift) for x, y in points]
        return points

    def _stroke(self, view, id, bone, points, swatch, tone, z, role, filled, curve, closed, hatch, pen=None, holes=()):
        rings = [self._local(view, bone, ring) for ring in (points, *holes)]
        shape = {"id": id, "bone": bone, "role": role, "z": z, "filled": filled, "tone": tone, "swatch": swatch}
        if hatch:
            shape["hatch"] = hatch
        if pen:
            shape["penMm"] = pen
        if curve or holes:
            shape.update(kind="path", d="".join(spline(ring, closed) if curve else "M" + "L".join(f"{n(x)},{n(y)}" for x, y in ring) + ("Z" if closed else "") for ring in rings))
        else:
            shape.update(kind="poly", points=[[n(x), n(y)] for x, y in rings[0]], closed=closed)
        self._add(view, shape)

    def wash(self, view, id, bone, points, swatch, tone, z, role="body", curve=True, hatch=None, holes=()):
        """💧 A first wash inside its graphite contour; `holes` are reserved as bare paper."""
        self._stroke(view, id, bone, points, swatch, tone, z, role, True, curve, True, hatch, None, holes)

    def glaze(self, view, id, bone, points, swatch, tone, z, curve=True, hatch=None):
        """🌊 A second wash laid over a first one: role `texture`, which the style leaves without a graphite line in the solid views."""
        self._stroke(view, id, bone, points, swatch, tone, z, "texture", True, curve, True, hatch)

    def ground(self, view, id, bone, points, z=0):
        """🌫️ The ultramarine stroke on the ground under an object."""
        self._stroke(view, id, bone, points, "shadow-blue", 0.8, z, "ground", True, True, True, None)

    def pencil(self, view, id, bone, points, z, curve=True, closed=False, role="detail"):
        """✏️ A graphite stroke."""
        self._stroke(view, id, bone, points, "graphite", 0.35, z, role, False, curve, closed, None)

    def loft(self, id, bone, sections, swatch, tone, z, role="body", views=("elevation", "front", "plan"), line=True, cap=None):
        """🫧 One soft body for all three views: sections (u, v, w, half depth, half width[, exponent]) in the frame of the bone, in order along u; the board lays the same spline through the placed sections as through the points of a stroke. `line=False` makes it a wash without graphite (role `texture`). Both ends are rounded like a loaded brush tip: `cap` is the length of the tip at the start and at the end (default half the smaller half extent, 0 a flat end)."""
        shape = {"id": id, "bone": bone, "role": role if line else "texture", "z": z, "filled": True, "tone": tone, "swatch": swatch, "kind": "loft", "sections": []}
        sections = flowing(sections)
        first, last = sections[0], sections[-1]
        tips = cap if cap is not None else (0.5 * min(first[3], first[4]), 0.5 * min(last[3], last[4]))
        rounded = [(first[0] - tips[0] * t, first[1], first[2], first[3] * k, first[4] * k, *first[5:]) for t, k in ((0.95, 0.31), (0.75, 0.66), (0.45, 0.89)) if tips[0] > 0]
        rounded += list(sections)
        rounded += [(last[0] + tips[1] * t, last[1], last[2], last[3] * k, last[4] * k, *last[5:]) for t, k in ((0.45, 0.89), (0.75, 0.66), (0.95, 0.31)) if tips[1] > 0]
        for u, v, w, rv, rw, *exponent in rounded:
            section = {"at": [n(u), n(v), n(w)], "rx": max(n(rv), 0.0005), "ry": max(n(rw), 0.0005)}
            if exponent:
                section["exponent"] = exponent[0]
            section["rotation"] = LIMB
            shape["sections"].append(section)
        for view in views:
            self._add(view, dict(shape))

    def write(self):
        document = {
            "$schema": "../../../../../🧬️schema/🎭️style/🔣️.json",
            "version": "semio.staffage-style/v1",
            "rendition": {
                "asset": self.asset,
                "style": "aquarell",
                "provenance": {"author": "Semio staffage aquarell modelling artist (Claude)", "method": "handcrafted", "created": "2026-11-29", "notes": self.notes},
                "representations": {"50": {"status": "authored", "denominator": 50, "validRange": {"minDenominator": 20, "maxDenominator": 75}, "geometry": self.views, "decisions": self.decisions}},
            },
        }
        folder = os.path.join(CATALOG, self.folder, "🎭️styles", "aquarell")
        os.makedirs(folder, exist_ok=True)
        text = json.dumps(document, ensure_ascii=False, indent=2)
        lines, out, depth = text.split("\n"), [], None
        for line in lines:
            indent = len(line) - len(line.lstrip())
            if depth is None and indent == 12 and line.strip() == "{":
                depth, buffer = indent, ["{"]
            elif depth is not None:
                buffer.append(line.strip())
                if indent == depth and line.strip().startswith("}"):
                    out.append(" " * depth + " ".join(buffer).replace("{ ", "{").replace(" }", "}").replace("[ ", "[").replace(" ]", "]"))
                    depth = None
            else:
                out.append(line)
        path, mark, tail = os.path.join(folder, "🔣️.json"), ',\n    "volumes": ', "\n  }\n}\n"
        fresh = "\n".join(out) + "\n"
        kept = open(path, encoding="utf-8").read() if os.path.exists(path) else ""
        if mark in kept:
            fresh = fresh[: -len(tail)] + kept[kept.index(mark):]
        json.loads(fresh)
        open(path, "w", encoding="utf-8").write(fresh)
        print(f"{self.asset}: " + ", ".join(f"{view} {len(shapes)}" for view, shapes in self.views.items()))


def text(en, de):
    return {"en": en, "de": de}


def ring(cx, cy, radii, squash=1.0, turn=0.0):
    """⭕ A freehand circle: one hand-chosen radius per equal step round the centre, counter-clockwise from the right (`turn` in degrees)."""
    import math
    step = 2 * math.pi / len(radii)
    return [(cx + r * math.cos(turn * math.pi / 180 + i * step), cy + r * squash * math.sin(turn * math.pi / 180 + i * step)) for i, r in enumerate(radii)]


wanted = sys.argv[1:]
for sheet in sorted(glob.glob(os.path.join(HERE, "🧰️aquarell-art-*.py"))):
    name = os.path.basename(sheet)[len("🧰️aquarell-art-"):-3]
    if wanted and name not in wanted:
        continue
    exec(compile(open(sheet).read(), sheet, "exec"), {"Sheet": Sheet, "text": text, "ring": ring, "CATALOG": CATALOG, "json": json, "os": os})
