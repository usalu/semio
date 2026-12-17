"""🧰️ Drawing board of batch b01 (domestic-cat, hedgehog, herring-gull, mallard-duck): writes ONE scale of ONE drawing and leaves every other byte of the file as it is.

A sheet (`🧰️<slug>.py`) states every part of a drawing as literal numbers in the rest frame of its bone (u along the bone, v its normal, w lateral, metres):
`loft` (a soft body of sections, one shape for the three views), `hose` (a round limb between two points), `ball` (an ellipsoid), `turned` (a body of revolution),
`slab` (a prism swept along one bone axis), `plate` (a flat plate with its three outlines) and `mark` (a planar path of one view). The board only rounds, orders the keys and inserts the text of
`representations["<scale>"]` at its place: `Sheet(category, slug, scale)` for the realistic asset, `Sheet(category, slug, scale, style)` for a rendition.
Run a sheet from the repository root: `repo tools exec --light python -- <ticket>/🧰️<slug>.py [realistic|goofy|aquarell|manga|futuristic|retro …]`.
"""
import json
import math
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[7]
CATALOG = ROOT / "🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog"
LIMB = (0.5, 0.5, 0.5, 0.5)
RANGES = {"50": (20, 75), "100": (75, 150), "200": (150, 350), "500": (350, 1000)}
VIEWS = ("elevation", "front", "plan")
TINY = 0.0003


def text(en, de):
    return {"en": en, "de": de}


def qmul(a, b):
    ax, ay, az, aw = a
    bx, by, bz, bw = b
    return (aw * bx + ax * bw + ay * bz - az * by, aw * by - ax * bz + ay * bw + az * bx, aw * bz + ax * by - ay * bx + az * bw, aw * bw - ax * bx - ay * by - az * bz)


def qrot(q, v):
    x, y, z, w = q
    vx, vy, vz = v
    tx, ty, tz = 2 * (y * vz - z * vy), 2 * (z * vx - x * vz), 2 * (x * vy - y * vx)
    return (vx + w * tx + y * tz - z * ty, vy + w * ty + z * tx - x * tz, vz + w * tz + x * ty - y * tx)


def r5(n):
    n = round(float(n), 5)
    return 0.0 if n == 0 else n


def _skip(s, i):
    """Index just after the JSON value that starts at s[i]."""
    c = s[i]
    if c == '"':
        j = i + 1
        while True:
            j = s.index('"', j)
            k = j - 1
            while s[k] == "\\":
                k -= 1
            if (j - k) % 2 == 1:
                return j + 1
            j += 1
    if c in "{[":
        depth, j, token = 0, i, re.compile(r'["{}\[\]]')
        while True:
            m = token.search(s, j)
            j = m.start()
            if s[j] == '"':
                j = _skip(s, j)
                continue
            depth += 1 if s[j] in "{[" else -1
            j += 1
            if depth == 0:
                return j
    m = re.compile(r"[,}\]\s]").search(s, i)
    return m.start()


def _members(s, i):
    """(key, key start, value start, value end) of every member of the object that starts at s[i]."""
    assert s[i] == "{"
    j, out = i + 1, []
    while True:
        while s[j] in " \t\r\n,":
            j += 1
        if s[j] == "}":
            return out, j
        k0 = j
        k1 = _skip(s, j)
        key = json.loads(s[k0:k1])
        j = k1
        while s[j] in " \t\r\n:":
            j += 1
        v1 = _skip(s, j)
        out.append((key, k0, j, v1))
        j = v1


def _descend(s, path):
    i = 0
    while s[i] in " \t\r\n":
        i += 1
    for key in path:
        members, _ = _members(s, i)
        i = next(v0 for k, _k0, v0, _v1 in members if k == key)
    return i


class Sheet:
    def __init__(self, category, slug, scale, style=None):
        self.scale, self.style, self.slug = str(scale), style, slug
        folder = CATALOG / category / slug
        self.file = folder / "🔣️.json" if style is None else folder / "🎭️styles" / style / "🔣️.json"
        self.path = ["asset", "representations"] if style is None else ["rendition", "representations"]
        self.geometry = {view: [] for view in VIEWS}
        self.ids = {view: set() for view in VIEWS}

    def _shape(self, view, id, bone, z, tone, kw, body):
        assert id not in self.ids[view], (view, id)
        self.ids[view].add(id)
        shape = {"id": id, "bone": bone, "role": kw.get("role", "body"), "z": z, "filled": kw.get("filled", True), "tone": tone}
        if kw.get("ground"):
            shape["groundProjection"] = True
        if self.style is not None:
            shape["swatch"] = kw["swatch"]
        for key in ("region", "regions"):
            if kw.get(key) is not None:
                shape[key] = kw[key]
        if kw.get("pen") is not None:
            shape["penMm"] = kw["pen"]
        shape.update(body)
        self.geometry[view].append(shape)

    def _each(self, id, bone, z, tone, kw, body):
        zs = z if isinstance(z, (tuple, list)) else (z, z, z)
        for view, zv in zip(VIEWS, zs):
            if view in kw.get("views", VIEWS) and zv is not None:
                self._shape(view, id, bone, zv, tone, kw, body if not callable(body) else body(view))

    def loft(self, id, bone, sections, z, tone, **kw):
        """Sections (u, v, w, rx, ry[, exponent[, rotation]]); a missing rotation leaves the section frame to the path."""
        out = []
        for s in sections:
            section = {"at": [r5(s[0]), r5(s[1]), r5(s[2])], "rx": max(TINY, r5(s[3])), "ry": max(TINY, r5(s[4]))}
            if len(s) > 5 and s[5] is not None:
                section["exponent"] = s[5]
            if len(s) > 6 and s[6] is not None:
                section["rotation"] = [r5(q) for q in s[6]]
            out.append(section)
        body = {"kind": "loft", "sections": out}
        if kw.get("weights"):
            body["weights"] = [{"bone": b, "weight": w} for b, w in kw["weights"]]
        self._each(id, bone, z, tone, kw, body)

    def hose(self, id, bone, p0, p1, r0, r1, z, tone, **kw):
        """A round limb from p0 to p1 with the radii r0 and r1 (0 is a point), rounded at both ends."""
        d = [b - a for a, b in zip(p0, p1)]
        length = math.sqrt(sum(c * c for c in d)) or 1e-9
        n = [c / length for c in d]
        sections = []
        for back in (0.97, 0.8, 0.5, 0.0):
            sections.append(tuple(p - c * back * r0 for p, c in zip(p0, n)) + (r0 * math.sqrt(1 - back * back),) * 2)
        for ahead in (0.0, 0.5, 0.8, 0.97):
            sections.append(tuple(p + c * ahead * r1 for p, c in zip(p1, n)) + (r1 * math.sqrt(1 - ahead * ahead),) * 2)
        if r0 <= TINY:
            sections = sections[3:]
        if r1 <= TINY:
            sections = sections[:-3]
        self.loft(id, bone, sections, z, tone, **kw)

    def ball(self, id, bone, centre, radii, z, tone, rotation=(0, 0, 0, 1), **kw):
        """An ellipsoid with the radii along u, v, w, turned by `rotation` about its centre."""
        frame = qmul(rotation, LIMB)
        sections = []
        for deg in (168, 150, 130, 110, 90, 70, 50, 30, 12):
            a = math.radians(deg)
            p = qrot(rotation, (radii[0] * math.cos(a), 0, 0))
            sections.append((centre[0] + p[0], centre[1] + p[1], centre[2] + p[2], radii[1] * math.sin(a), radii[2] * math.sin(a), None, frame))
        self.loft(id, bone, sections, z, tone, **kw)

    def turned(self, id, bone, profile, z, tone, axis="u", origin=(0, 0, 0), **kw):
        """A body of revolution: profile (axial, radial) about the bone axis `axis` through `origin`."""
        sections = []
        for a, r in profile:
            if axis == "u":
                sections.append((origin[0] + a, origin[1], origin[2], r, r, None, LIMB))
            elif axis == "w":
                sections.append((origin[0], origin[1], origin[2] + a, r, r, None, (0, 0, 0, 1)))
            else:
                sections.append((origin[0], origin[1] + a, origin[2], r, r, None, (0.70711, 0, 0, 0.70711)))
        self.loft(id, bone, sections, z, tone, **kw)

    def slab(self, id, bone, profile, z0, z1, z, tone, sweep="w", **kw):
        """A prism, one definition for the three views: the profile is swept along the bone axis `sweep` from z0 to z1 (w: profile (u, v), span in world z at rest; v: profile (u, w); u: profile (v, w))."""
        body = {"kind": "poly", "points": [[r5(x), r5(y)] for x, y in profile], "closed": True, "solid": {"kind": "extruded", "sweep": sweep, "z0": r5(z0), "z1": r5(z1)}}
        self._each(id, bone, z, tone, kw, body)

    def plate(self, id, bone, elevation, front, plan, z, tone, **kw):
        """A flat plate by its three outlines: elevation in the bone's (u, v), front (left, up) and plan (ahead, left) in rest-pose metres."""
        outlines = {"elevation": elevation, "front": front, "plan": plan}
        self._each(id, bone, z, tone, {**kw, "views": [v for v in kw.get("views", VIEWS) if outlines[v]]}, lambda view: {"kind": "poly", "points": [[r5(x), r5(y)] for x, y in outlines[view]], "closed": True})

    def mark(self, view, id, bone, d, z, tone, **kw):
        self._shape(view, id, bone, z, tone, kw, {"kind": "path", "d": d})

    def counts(self):
        return {view: len(shapes) for view, shapes in self.geometry.items()}

    def write(self, decisions, pens=None, hatches=None):
        low, high = RANGES[self.scale]
        rep = {"status": "authored", "denominator": int(self.scale), "validRange": {"minDenominator": low, "maxDenominator": high}}
        if self.style is None:
            rep["pens"] = pens
            rep["hatches"] = hatches or []
        rep["geometry"] = self.geometry
        rep["decisions"] = decisions
        source = self.file.read_text(encoding="utf-8")
        before = json.loads(source)
        start = _descend(source, self.path)
        members, close = _members(source, start)
        sibling = members[-1]
        line = source.rfind("\n", 0, sibling[1]) + 1
        pad = source[line:sibling[1]] if source[line:sibling[1]].strip() == "" else "    "
        p1, p2, p3 = pad + "  ", pad + "    ", pad + "      "
        dump = lambda value: json.dumps(value, ensure_ascii=False)
        lines = ["{"]
        for key, value in rep.items():
            if key == "geometry":
                lines.append(f'{p1}"geometry": {{')
                for n, view in enumerate(VIEWS):
                    lines.append(f'{p2}"{view}": [')
                    lines += [f"{p3}{dump(shape)}{',' if m < len(value[view]) - 1 else ''}" for m, shape in enumerate(value[view])]
                    lines.append(f"{p2}]{',' if n < 2 else ''}")
                lines.append(f"{p1}}},")
            elif key == "decisions":
                lines.append(f'{p1}"decisions": {{')
                lines += [f'{p2}"{k}": {dump(v)}{"," if m < len(value) - 1 else ""}' for m, (k, v) in enumerate(value.items())]
                lines.append(f"{p1}}}")
            else:
                lines.append(f'{p1}"{key}": {dump(value)},')
        lines.append(pad + "}")
        block = "\n".join(lines)
        found = [m for m in members if m[0] == self.scale]
        if found:
            _key, _k0, v0, v1 = found[0]
            result = source[:v0] + block + source[v1:]
        else:
            end = sibling[3]
            result = source[:end] + f',\n{pad}"{self.scale}": ' + block + source[end:]
        after = json.loads(result)
        node_a, node_b = after, before
        for key in self.path:
            node_a, node_b = node_a[key], node_b[key]
        assert node_a[self.scale] == json.loads(dump(rep)), "written scale differs"
        kept_a = {k: v for k, v in node_a.items() if k != self.scale}
        kept_b = {k: v for k, v in node_b.items() if k != self.scale}
        node_a.clear(); node_b.clear()
        assert after == before and kept_a == kept_b, "another part of the file changed"
        self.file.write_text(result, encoding="utf-8")
        print(f"{self.slug} 1:{self.scale} {self.style or 'realistic'}: {self.counts()} -> {self.file.relative_to(ROOT)}")
