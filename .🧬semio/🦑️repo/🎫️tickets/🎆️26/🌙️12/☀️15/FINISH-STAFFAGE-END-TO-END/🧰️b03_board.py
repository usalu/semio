"""🧰️ Drawing board of batch b03: the rig, the outlines a body casts, the three views of a drawing and the surgical writer.

Nothing here states a form: every number of a drawing stands in the per-asset script beside this file (`🧰️<slug>.py`).
- `Asset(category, slug)`: frames of the bones (rest or a pose), `cast(solids, view)` the outline the body casts in a view (shapely),
  `drawn(shapes, view)` the outline of authored 2D shapes, `compare`, `picture` (PNG overlay), `guide` (simplified outline to draw against).
- `put_scale(path, keys, scale, value)`: replaces or inserts the one `"<scale>": {...}` member of `representations` and leaves every other byte of the file as it is.
- `mirror(solid, …)`: a styled solid stated again as the 2D shape of its own sections (the way the style hands draw every scale: one part typed once in space).
Run with the system `python3` (numpy, shapely).
"""
import json, math, os, struct, sys, zlib
import numpy as np
from shapely.geometry import MultiPoint, Polygon, LineString
from shapely.ops import unary_union

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, *[".."] * 7))
S = os.path.join(ROOT, "🎓️teaching/🏛️architecture/🧍️staffage")
CATALOG = os.path.join(S, "🗂️catalog")
GENERATED = os.path.join(HERE, "🗑️generated", "b03")
VIEWS = ("elevation", "front", "plan")
AX = {"elevation": (0, 1), "front": (2, 1), "plan": (0, 2)}
STYLES = ("goofy", "aquarell", "manga", "futuristic", "retro")


def text(en, de):
    return {"en": en, "de": de}


def n(x, d=4):
    r = round(float(x), d)
    return 0.0 if r == 0 else r


# ---------------------------------------------------------------- rotations
def _rw(a):
    c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
    return np.array([[c, -s, 0], [s, c, 0], [0, 0, 1.0]])


def _rv(a):
    c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
    return np.array([[c, 0, -s], [0, 1.0, 0], [s, 0, c]])


def _ru(a):
    c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
    return np.array([[1.0, 0, 0], [0, c, s], [0, -s, c]])


def placement(angle=0, abduction=0, twist=0):
    return _rw(angle or 0) @ _rv(abduction or 0) @ _ru(twist or 0)


def qmat(q):
    x, y, z, w = q
    return np.array([[1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)], [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)], [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)]])


def qmul(a, b):
    ax, ay, az, aw = a
    bx, by, bz, bw = b
    return [aw * bx + ax * bw + ay * bz - az * by, aw * by - ax * bz + ay * bw + az * bx, aw * bz + ax * by - ay * bx + az * bw, aw * bw - ax * bx - ay * by - az * bz]


LIMB = [0.5, 0.5, 0.5, 0.5]


class Asset:
    def __init__(self, category, slug):
        self.category, self.slug = category, slug
        self.path = os.path.join(CATALOG, category, slug, "🔣️.json")
        with open(self.path, encoding="utf8") as f:
            self.asset = json.load(f)["asset"]
        self.bones = {b["id"]: b for b in self.asset["rig"]["bones"]}
        self.rest = self.frames(None)
        self.lift = 0.0
        self.now = self.rest

    def style_path(self, style):
        return os.path.join(CATALOG, self.category, self.slug, "🎭️styles", style, "🔣️.json")

    def rendition(self, style):
        with open(self.style_path(style), encoding="utf8") as f:
            return json.load(f)["rendition"]

    def frames(self, pose):
        offsets = {} if pose is None else next(p for p in self.asset["poses"] if p["id"] == pose)["bones"]
        out = {}
        for b in self.asset["rig"]["bones"]:  # parents come first in every rig of the catalog; else resolved below
            pass
        todo = list(self.asset["rig"]["bones"])
        while todo:
            b = todo.pop(0)
            p = b.get("parent")
            if p is not None and p not in out:
                todo.append(b)
                continue
            po, pr = (np.zeros(3), np.eye(3)) if p is None else out[p]
            off = offsets.get(b["id"], {})
            o = po + pr @ np.array([b.get("x", 0) + off.get("dx", 0), b.get("y", 0) + off.get("dy", 0), b.get("z", 0)])
            r = pr @ placement(b.get("angleDeg"), b.get("abductionDeg"), b.get("twistDeg")) @ placement(off.get("angleDeg"), off.get("abductionDeg"), off.get("twistDeg"))
            out[b["id"]] = (o, r)
        return out

    def pose(self, pose, body=None):
        """Sets the pose the outlines are cast in; `body` (a list of solids) grounds it: the lowest point of the body goes to y = 0."""
        self.now = self.frames(pose)
        self.lift = 0.0
        if body is not None:
            low = min(float((p[1] if isinstance(p, tuple) else p)[:, 1].min()) for s in body for p in self.pieces(s))
            self.lift = -low
        return self

    # ------------------------------------------------------------ solids
    def carry(self, solid, pts):
        """Bone-local points of a solid (rest frame of its bone) to the world of the current pose."""
        pts = np.asarray(pts, float).reshape(-1, 3)
        t = solid.get("transform")
        if t:
            if "scale" in t:
                pts = pts * np.asarray(t["scale"], float)
            if "rotation" in t:
                pts = pts @ qmat(t["rotation"]).T
            if "translation" in t:
                pts = pts + np.asarray(t["translation"], float)
        o, r = self.rest[solid["bone"]]
        world = pts @ r.T + o
        weights = solid.get("weights") or [{"bone": solid["bone"], "weight": 1}]
        out = np.zeros_like(world)
        for w in weights:
            o0, r0 = self.rest[w["bone"]]
            o1, r1 = self.now[w["bone"]]
            out += w["weight"] * ((world - o0) @ r0 @ r1.T + o1)
        out[:, 1] += self.lift
        return out

    def pieces(self, solid):
        """Convex pieces (arrays of world points) whose union is the solid."""
        k = solid["kind"]
        out = []
        if k == "loft":
            rings = _rings(solid["sections"])
            out = [np.vstack([rings[i], rings[i + 1]]) for i in range(len(rings) - 1)]
        elif k == "ellipsoid":
            out = [_ball(np.zeros(3), 1.0) * np.asarray(solid["radii"], float)]
        elif k == "capsule":
            ls = np.array([1, 1, solid.get("lateralScale", 1)])
            out = [np.vstack([_ball(np.asarray(solid["p0"], float), solid["r0"], ls), _ball(np.asarray(solid["p1"], float), solid["r1"], ls)])]
        elif k == "box":
            h = np.asarray(solid["size"], float) / 2
            out = [np.array([[sx * h[0], sy * h[1], sz * h[2]] for sx in (-1, 1) for sy in (-1, 1) for sz in (-1, 1)])]
        elif k == "revolve":
            axis = np.asarray(solid.get("axis", [1, 0, 0]), float)
            axis = axis / np.linalg.norm(axis)
            origin = np.asarray(solid.get("origin", [0, 0, 0]), float)
            e1 = np.cross(axis, [0, 0, 1.0])
            if np.linalg.norm(e1) < 1e-9:
                e1 = np.array([1.0, 0, 0])
            e1 = e1 / np.linalg.norm(e1)
            e2 = np.cross(axis, e1)
            ls = solid.get("lateralScale", 1)
            sweep = solid.get("sweepRad", 2 * math.pi)
            th = np.linspace(0, sweep, 49)
            rings = []
            for a, r in solid["profile"]:
                ring = origin + a * axis + np.outer(np.cos(th) * r, e1) + np.outer(np.sin(th) * r, e2)
                ring[:, 2] = origin[2] + (ring[:, 2] - origin[2]) * ls
                rings.append(ring)
            out = [np.vstack([rings[i], rings[i + 1]]) for i in range(len(rings) - 1)]
        elif k == "extrude":
            prof = np.asarray(solid["profile"], float)
            c = prof.mean(axis=0) if "taperTo" not in solid else np.asarray(Polygon(prof).centroid.coords[0])
            t0, t1 = solid.get("taperTo", [1, 1])
            caps = []
            for at, s in ((solid["from"], t0), (solid["to"], t1)):
                p2 = c + (prof - c) * s
                a, b = p2[:, 0], p2[:, 1]
                d = np.full(len(p2), at)
                caps.append({"xy": np.column_stack([a, b, d]), "yz": np.column_stack([d, a, b]), "zx": np.column_stack([b, d, a])}[solid.get("plane", "xy")])
            m = len(prof)
            out = [("ring", caps[0]), ("ring", caps[1])] + [np.vstack([caps[0][[i, (i + 1) % m]], caps[1][[i, (i + 1) % m]]]) for i in range(m)]
        elif k == "polyhedron":
            v = np.asarray(solid["vertices"], float)
            out = [("ring", v[list(f)]) for f in solid.get("faces", solid.get("triangles"))]
        else:
            raise ValueError("solid kind " + k)
        copies = [np.eye(4)]
        rep = solid.get("repeat")
        if rep:
            raise ValueError("repeat is not drawn on this board")
        return [(p[0], self.carry(solid, p[1])) if isinstance(p, tuple) else self.carry(solid, p) for p in out]

    def cast(self, solids, view):
        a, b = AX[view]
        polys = []
        for s in solids:
            for p in self.pieces(s):
                if isinstance(p, tuple):
                    g = Polygon(p[1][:, [a, b]])
                    g = g.buffer(0) if g.is_valid is False else g
                else:
                    g = MultiPoint(p[:, [a, b]]).convex_hull
                if g.geom_type != "Polygon" or g.area < 1e-10:
                    g = g.buffer(5e-4)
                polys.append(g)
        return unary_union(polys)

    # ------------------------------------------------------------ drawing
    def local(self, bone, x, y):
        """A point of the side elevation (ahead, up) in the (u, v) frame of a bone that rests in the sagittal plane."""
        o, r = self.rest[bone]
        if abs(r[2, 0]) > 1e-6 or abs(r[2, 1]) > 1e-6:
            raise ValueError(bone + " does not rest in the sagittal plane")
        d = np.array([x - o[0], y - o[1]])
        return [n(d @ r[:2, 0]), n(d @ r[:2, 1])]

    def world(self, bone, u, v):
        o, r = self.rest[bone]
        p = o + r[:, 0] * u + r[:, 1] * v
        return [float(p[0]), float(p[1])]

    def drawn(self, shapes, view, denominator, only_filled=False):
        """The outline of authored 2D shapes at rest (poly, ellipse, capsule with or without a revolved solid) or in the pose (loft)."""
        polys = []
        for s in shapes:
            if s.get("role") == "ground":
                continue
            k = s["kind"]
            if k == "loft":
                polys.append(self.cast([{**s, "kind": "loft"}], view))
                continue
            if k == "poly":
                pts = [p[:2] for p in s["points"]]
            elif k == "ellipse":
                th = np.linspace(0, 2 * math.pi, 49)[:-1]
                rot = math.radians(s.get("rotationDeg", 0))
                pts = [[s["cx"] + s["rx"] * math.cos(t) * math.cos(rot) - s["ry"] * math.sin(t) * math.sin(rot), s["cy"] + s["rx"] * math.cos(t) * math.sin(rot) + s["ry"] * math.sin(t) * math.cos(rot)] for t in th]
            elif k == "capsule":
                g = MultiPoint(list(Polygon(_disc(s["x0"], s["y0"], s["r0"])).exterior.coords) + list(Polygon(_disc(s["x1"], s["y1"], s["r1"])).exterior.coords)).convex_hull
                pts = list(g.exterior.coords)[:-1]
            else:
                raise ValueError("shape kind " + k)
            sol = s.get("solid")
            if sol and sol["kind"] == "revolved":
                pts3 = np.array([[p[0], p[1], 0] for p in pts] + [[p[0], -p[1], 0] for p in pts])
                o, r = self.rest[s["bone"]]
                if view == "plan":
                    rad = max(abs(p[1]) for p in pts)
                    c = o + r[:, 0] * 0
                    polys.append(Polygon(_disc(c[0], c[2], rad)))
                    continue
                wpts = pts3 @ r.T + o
                half = wpts[: len(pts)]
                if view == "elevation":
                    polys.append(unary_union([Polygon(half[:, [0, 1]]).buffer(0), Polygon(wpts[len(pts):][:, [0, 1]]).buffer(0)]))
                else:
                    lat = np.array([abs(p[1]) for p in pts])
                    polys.append(unary_union([Polygon(np.column_stack([o[2] + lat, half[:, 1]])).buffer(0), Polygon(np.column_stack([o[2] - lat, half[:, 1]])).buffer(0)]))
                continue
            if sol:
                raise ValueError("solid placement " + sol["kind"] + " is not drawn on this board")
            if view == "elevation":
                pts = [self.world(s["bone"], *p) for p in pts]
            if s.get("closed", True) and s["filled"]:
                polys.append(Polygon(pts).buffer(0))
            elif not only_filled:
                pen = s.get("penMm", 0.13) * denominator / 1000
                line = LineString(pts + ([pts[0]] if s.get("closed", True) else []))
                polys.append(line.buffer(pen / 2))
        return unary_union(polys)


def _disc(cx, cy, r, m=48):
    return [[cx + r * math.cos(2 * math.pi * i / m), cy + r * math.sin(2 * math.pi * i / m)] for i in range(m)]


def _ball(c, r, ls=np.ones(3)):
    pts = []
    for i in range(-6, 7):
        phi = math.pi / 2 * i / 6
        for j in range(24):
            th = 2 * math.pi * j / 24
            pts.append([math.sin(phi), math.cos(phi) * math.cos(th), math.cos(phi) * math.sin(th)])
    return c + np.array(pts) * r * ls


def _rings(sections, m=32):
    cs = [np.asarray(s["at"], float) for s in sections]
    rings = []
    for i, s in enumerate(sections):
        if "rotation" in s:
            r = qmat(s["rotation"])
            x, y = r[:, 0], r[:, 1]
        else:
            t = cs[min(i + 1, len(cs) - 1)] - cs[max(i - 1, 0)]
            t = t / np.linalg.norm(t)
            x = np.array([1.0, 0, 0]) - t * t[0]
            if np.linalg.norm(x) < 1e-6:
                x = np.array([0, 0, 1.0])
            x = x / np.linalg.norm(x)
            y = np.cross(t, x)
        e = 2 / s.get("exponent", 2)
        th = np.linspace(0, 2 * math.pi, m, endpoint=False)
        c, sn = np.cos(th), np.sin(th)
        rings.append(cs[i] + np.outer(np.sign(c) * np.abs(c) ** e * s["rx"], x) + np.outer(np.sign(sn) * np.abs(sn) ** e * s["ry"], y))
    return rings


# ---------------------------------------------------------------- reading the board
def box(g):
    return [round(v, 3) for v in g.bounds]


def compare(body, drawing):
    """Intersection over union and the largest edge deviation of the boxes (share of the extent of the body)."""
    b, d = body.bounds, drawing.bounds
    w, h = b[2] - b[0], b[3] - b[1]
    dev = max(abs(d[0] - b[0]) / w, abs(d[2] - b[2]) / w, abs(d[1] - b[1]) / h, abs(d[3] - b[3]) / h)
    return round(body.intersection(drawing).area / body.union(drawing).area, 3), round(100 * dev, 1)


def guide(g, tolerance=0.02):
    """The outline of a cast body, thinned, as plain numbers to draw against."""
    g = g.simplify(tolerance)
    parts = list(g.geoms) if hasattr(g, "geoms") else [g]
    return [[[round(x, 2), round(y, 2)] for x, y in p.exterior.coords[:-1]] for p in sorted(parts, key=lambda p: -p.area) if p.area > 1e-4]


def rows(g, step, vertical=False):
    """Spans of an outline per height (or per forward position with `vertical`)."""
    x0, y0, x1, y1 = g.bounds
    out = []
    lo, hi = (x0, x1) if vertical else (y0, y1)
    at = math.floor(hi / step) * step
    while at >= lo - 1e-9:
        line = LineString([(at + 1e-4, y0 - 1), (at + 1e-4, y1 + 1)]) if vertical else LineString([(x0 - 1, at + 1e-4), (x1 + 1, at + 1e-4)])
        cut = g.intersection(line)
        segs = [s for s in (list(cut.geoms) if hasattr(cut, "geoms") else [cut]) if s.geom_type == "LineString" and s.length > 0]
        i = 1 if vertical else 0
        spans = sorted((round(min(s.coords[0][i], s.coords[-1][i]), 2), round(max(s.coords[0][i], s.coords[-1][i]), 2)) for s in segs)
        out.append("%.2f: %s" % (at, " ".join("%.2f..%.2f" % s for s in spans)))
        at -= step
    return out


def picture(path, layers, cell=0.005, zoom=1):
    """PNG of filled outlines: `layers` is a list of (geometry, (r, g, b)); later layers are mixed over earlier ones."""
    from shapely import vectorized
    geoms = [g for g, _ in layers if not g.is_empty]
    x0 = min(g.bounds[0] for g in geoms) - 0.05
    y0 = min(g.bounds[1] for g in geoms) - 0.05
    x1 = max(g.bounds[2] for g in geoms) + 0.05
    y1 = max(g.bounds[3] for g in geoms) + 0.05
    w, h = int((x1 - x0) / cell), int((y1 - y0) / cell)
    xs, ys = np.meshgrid(x0 + (np.arange(w) + 0.5) * cell, y1 - (np.arange(h) + 0.5) * cell)
    img = np.full((h, w, 3), 255.0)
    for g, colour in layers:
        if g.is_empty:
            continue
        mask = vectorized.contains(g, xs, ys)
        alpha = colour[3] if len(colour) > 3 else 0.55
        img[mask] = img[mask] * (1 - alpha) + np.array(colour[:3]) * alpha
    img = np.repeat(np.repeat(img.astype(np.uint8), zoom, axis=0), zoom, axis=1)
    raw = b"".join(b"\x00" + img[j].tobytes() for j in range(img.shape[0]))
    def chunk(tag, data):
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", img.shape[1], img.shape[0], 8, 2, 0, 0, 0)) + chunk(b"IDAT", zlib.compress(raw, 6)) + chunk(b"IEND", b""))


# ---------------------------------------------------------------- the surgical writer
def _skip_ws(t, i):
    while t[i] in " \t\r\n":
        i += 1
    return i


def _value_end(t, i):
    """Index just after the JSON value that starts at t[i]."""
    c = t[i]
    if c == '"':
        i += 1
        while t[i] != '"':
            i += 2 if t[i] == "\\" else 1
        return i + 1
    if c in "{[":
        depth = 0
        while True:
            c = t[i]
            if c == '"':
                i = _value_end(t, i)
                continue
            if c in "{[":
                depth += 1
            elif c in "}]":
                depth -= 1
                if depth == 0:
                    return i + 1
            i += 1
    while t[i] not in ",}] \t\r\n":
        i += 1
    return i


def _members(t, i):
    """Yields (key, key_start, value_start, value_end) of the object that starts at t[i]."""
    assert t[i] == "{"
    i = _skip_ws(t, i + 1)
    while t[i] != "}":
        ks = i
        ke = _value_end(t, i)
        key = json.loads(t[ks:ke])
        i = _skip_ws(t, ke)
        assert t[i] == ":"
        vs = _skip_ws(t, i + 1)
        ve = _value_end(t, vs)
        yield key, ks, vs, ve
        i = _skip_ws(t, ve)
        if t[i] == ",":
            i = _skip_ws(t, i + 1)


def _find(t, keys):
    i = _skip_ws(t, 0)
    for key in keys:
        for k, _, vs, _ in _members(t, i):
            if k == key:
                i = vs
                break
        else:
            raise KeyError(key)
    return i


def put_scale(path, keys, scale, value):
    """Replaces the member `"<scale>"` of the object at `keys` by `value` (inserted after the last member when it is new); every other byte stays."""
    with open(path, encoding="utf8") as f:
        t = f.read()
    start = _find(t, keys)
    members = list(_members(t, start))
    body = json.dumps(value, ensure_ascii=False)
    hit = [m for m in members if m[0] == str(scale)]
    if hit:
        _, _, vs, ve = hit[0]
        new = t[:vs] + body + t[ve:]
    else:
        _, ks, _, ve = members[-1]
        line = t.rfind("\n", 0, ks)
        indent = t[line + 1:ks] if line >= 0 and t[line + 1:ks].strip() == "" else None
        new = t[:ve] + ("," + ("\n" + indent if indent is not None else " ") + json.dumps(str(scale)) + ": " + body) + t[ve:]
    json.loads(new)
    with open(path, encoding="utf8") as f:
        if f.read() != t:
            raise RuntimeError("file changed while writing: " + path)
    with open(path, "w", encoding="utf8") as f:
        f.write(new)
    return len(new) - len(t)


# ---------------------------------------------------------------- a styled solid stated as its own drawing
def _moved(solid, sections):
    """Sections with the transform of their solid applied (a shape has none)."""
    t = solid.get("transform") or {}
    out = []
    for s in sections:
        at = np.asarray(s["at"], float)
        rx, ry = s["rx"], s["ry"]
        q = s.get("rotation")
        if "scale" in t:
            raise ValueError("scaled loft " + solid["id"])
        if "rotation" in t:
            at = qmat(t["rotation"]) @ at
            q = qmul(t["rotation"], q) if q is not None else list(t["rotation"])  # as the manga hand states it
        if "translation" in t:
            at = at + np.asarray(t["translation"], float)
        e = {"at": [n(v, 5) for v in at], "rx": n(rx, 5), "ry": n(ry, 5)}
        if "exponent" in s:
            e["exponent"] = s["exponent"]
        if q == "path":
            raise ValueError("turned loft without section rotation " + solid["id"])
        if q is not None:
            e["rotation"] = [n(v, 6) for v in q]
        out.append(e)
    return out


BALL = (-78, -60, -42, -22, 0, 22, 42, 60, 78)


def sections_of(solid, caps=True):
    """The sections that state a loft, a ball or a hose as one soft body for the three views."""
    k = solid["kind"]
    if k == "loft":
        return _moved(solid, solid["sections"])
    if k == "ellipsoid":
        ru, rv, rw = solid["radii"]
        return _moved(solid, [{"at": [ru * math.sin(math.radians(a)), 0, 0], "rx": rv * math.cos(math.radians(a)), "ry": rw * math.cos(math.radians(a)), "rotation": LIMB} for a in BALL])
    if k == "capsule":
        p0, p1 = np.asarray(solid["p0"], float), np.asarray(solid["p1"], float)
        d = p1 - p0
        length = float(np.linalg.norm(d))
        d = d / length
        ls = solid.get("lateralScale", 1)
        along = abs(d[1]) < 1e-9 and abs(d[2]) < 1e-9
        if ls != 1 and not along:
            raise ValueError("flattened hose off its bone " + solid["id"])
        secs = []
        def sec(p, r):
            e = {"at": list(p), "rx": r, "ry": r * ls}
            if along:
                e["rotation"] = LIMB if d[0] > 0 else [0.5, -0.5, 0.5, -0.5] if False else LIMB
            secs.append(e)
        r0, r1 = solid["r0"], solid["r1"]
        if not caps:
            r0c, r1c, r0, r1 = r0, r1, 0, 0
            sec(p0, r0c)
            sec(p1, r1c)
        if r0 > 0:
            for a in (60, 30):
                sec(p0 - d * r0 * math.sin(math.radians(a)), r0 * math.cos(math.radians(a)))
        if caps:
            sec(p0, max(r0, 1e-4))
            sec(p1, max(r1, 1e-4))
        if r1 > 0:
            for a in (30, 60):
                sec(p1 + d * r1 * math.sin(math.radians(a)), r1 * math.cos(math.radians(a)))
        if not along and "rotation" in (solid.get("transform") or {}):
            t = dict(solid["transform"])
            rot = t.pop("rotation")
            secs = [{**e, "at": list(qmat(rot) @ np.asarray(e["at"], float))} for e in secs]
            return _moved({**solid, "transform": t}, secs)
        return _moved(solid, secs)
    raise ValueError("no sections for " + k)


def flat_of(a, solid):
    """A prism or a turned body stated as its profile with the placement that carries it (`poly` with `solid`)."""
    k = solid["kind"]
    t = solid.get("transform") or {}
    if set(t) - {"translation"}:
        raise ValueError("turned prism " + solid["id"])
    tu, tv, tw = t.get("translation", [0, 0, 0])
    if k == "revolve":
        if list(solid.get("axis", [1, 0, 0])) != [1, 0, 0] or any(abs(v) > 1e-9 for v in solid.get("origin", [0, 0, 0])[1:]) or tv or tw:
            raise ValueError("revolve off the bone axis " + solid["id"])
        ou = solid.get("origin", [0, 0, 0])[0] + tu
        placed = {"kind": "revolved", "axisBone": solid["bone"], "axis": "u", "axisX": 0, "mirror": True}
        if solid.get("lateralScale", 1) != 1:
            placed["lateralScale"] = solid["lateralScale"]
        return [[n(p[0] + ou, 5), n(p[1], 5)] for p in solid["profile"]], placed
    prof = np.asarray(solid["profile"], float)
    plane = solid.get("plane", "xy")
    if plane == "xy":
        z = float(a.rest[solid["bone"]][0][2])
        return [[n(p[0] + tu, 5), n(p[1] + tv, 5)] for p in prof], {"kind": "extruded", "sweep": "w", "z0": n(z + solid["from"] + tw, 5), "z1": n(z + solid["to"] + tw, 5)}
    if plane == "zx":
        return [[n(p[1] + tu, 5), n(p[0] + tw, 5)] for p in prof], {"kind": "extruded", "sweep": "v", "z0": n(solid["from"] + tv, 5), "z1": n(solid["to"] + tv, 5)}
    c = np.asarray(Polygon(prof).centroid.coords[0])
    if abs(c[0]) > 2e-3 or abs(c[1]) > 2e-3 or tv or tw:
        raise ValueError("frustum off the bone axis " + solid["id"])
    rv, rw = float(np.abs(prof[:, 0]).max()), float(np.abs(prof[:, 1]).max())
    t0, t1 = solid.get("taperTo", [1, 1])
    placed = {"kind": "revolved", "axisBone": solid["bone"], "axis": "u", "axisX": 0.0, "axisZ": 0.0, "mirror": True}
    if abs(rw / rv - 1) > 1e-3:
        placed["lateralScale"] = n(rw / rv, 4)
    return [[n(solid["from"] + tu, 5), 0.0], [n(solid["from"] + tu, 5), n(rv * t0, 5)], [n(solid["to"] + tu, 5), n(rv * t1, 5)], [n(solid["to"] + tu, 5), 0.0]], placed


def stacks(body):
    """Turned stacks of the futuristic hand (`name`, `name-1`, `name-2` on one bone, frusta along the bone) as one part each: [(first solid, [pieces])]."""
    import re
    by = {s["id"]: s for s in body}
    groups, taken = [], set()
    for s in body:
        base = re.sub(r"-\d+$", "", s["id"])
        if base != s["id"] and base in by and by[base]["kind"] == "extrude" and by[base].get("plane") == "yz" and s.get("plane") == "yz" and by[base]["bone"] == s["bone"]:
            continue
        pieces = [s] + [t for t in body if t["id"] != s["id"] and re.sub(r"-\d+$", "", t["id"]) == s["id"] and t["id"] != re.sub(r"-\d+$", "", t["id"]) and t.get("kind") == "extrude" and t.get("plane") == "yz" and s.get("plane") == "yz" and t["bone"] == s["bone"]]
        groups.append((s, sorted(pieces, key=lambda t: t["from"]) if len(pieces) > 1 else pieces))
    return groups


def stack_shape(a, pieces, z, pen):
    """One profile for a stack of frusta: the turned body the three views show."""
    main = max(pieces, key=lambda t: t["to"] - t["from"])
    points, placed = [], None
    for t in pieces:
        pts, pl = flat_of(a, t)
        placed = placed or pl
        if points and abs(points[-1][0] - pts[1][0]) < 1e-6:
            points.pop()
            if abs(points[-1][1] - pts[1][1]) < 1e-6:
                pts = pts[1:]
            points.extend(pts[1:])
        else:
            points.extend(pts)
    head = {"id": pieces[0]["id"], "bone": main["bone"], "role": main["role"], "z": z, "filled": True, "tone": main["tone"], "swatch": main["swatch"]}
    if pen is not None:
        head["penMm"] = pen
    head.update(kind="poly", points=points, closed=True, solid=placed)
    return head


def shape_of(a, style, solid, z, pen=None):
    """The 2D shape of one styled solid: the same sections or the same profile, on the same bone, in the same swatch."""
    head = {"id": solid["id"], "bone": solid["bone"], "role": solid["role"], "z": z, "filled": True, "tone": solid["tone"], "swatch": solid["swatch"]}
    if pen is not None:
        head["penMm"] = pen
    if solid["kind"] in ("loft", "ellipsoid", "capsule"):
        head.update(kind="loft", sections=sections_of(solid, caps=style != "manga"))
        if "weights" in solid:
            head["weights"] = solid["weights"]
    else:
        points, placed = flat_of(a, solid)
        head.update(kind="poly", points=points, closed=True, solid=placed)
    return head


NEAR = {"elevation": lambda p: -float(p[:, 2].min()), "front": lambda p: float(p[:, 0].max()), "plan": lambda p: float(p[:, 1].max())}


def _shape(a, style, pieces, z, pen):
    return stack_shape(a, pieces, z, pen) if len(pieces) > 1 else shape_of(a, style, pieces[0], z, pen)


def styled(a, style, scale, decisions, valid, pen=None, ground=None, drop=(), extra=None):
    """`rendition.representations[scale]` of a style: every solid of the styled body of that scale drawn as its own sections, painted far to near."""
    rend = a.rendition(style)
    body = [s for s in rend["volumes"][str(scale)]["body"] if s["id"] not in drop]
    groups = stacks(body) if style == "futuristic" else [(s, [s]) for s in body]
    group = {g[0]["id"]: g[1] for g in groups}
    whole = body
    body = [g[0] for g in groups]
    finer = [k for k in sorted(rend["representations"], key=int) if int(k) < scale]
    known = {v: {s["id"]: s["z"] for s in rend["representations"][finer[-1]]["geometry"][v]} for v in VIEWS} if finer else {v: {} for v in VIEWS}
    keep_now, keep_lift = a.now, a.lift
    a.now, a.lift = a.rest, 0.0
    geometry = {}
    for v in VIEWS:
        near = {}
        for s in body:
            pcs = [p[1] if isinstance(p, tuple) else p for t in group[s["id"]] for p in a.pieces(t)]
            near[s["id"]] = max(NEAR[v](p) for p in pcs)
        hits = [s for s in body if s["id"] in known[v]]
        shapes = []
        if len(hits) >= 0.6 * len(body):  # the parts of the finer drawing keep their place in the paint order; a new part goes just after the known part it stands nearest behind
            for s in body:
                if s["id"] in known[v]:
                    z = known[v][s["id"]]
                else:
                    mates = [h for h in hits if h["bone"] == s["bone"]]  # the known parts of its own bone place it first: their order holds in every pose
                    if mates:
                        behind = [h for h in mates if near[h["id"]] <= near[s["id"]]]
                        z = round(max(known[v][h["id"]] for h in behind) + 0.0005 if behind else min(known[v][h["id"]] for h in mates) - 0.0005, 4)
                    else:
                        behind = [h for h in hits if near[h["id"]] <= near[s["id"]]]
                        z = round((max(known[v][h["id"]] for h in behind) if behind else min(known[v].values()) - 0.002) + 0.001, 4)
                shapes.append(_shape(a, style, group[s["id"]], z, pen))
        else:
            order = sorted(body, key=lambda s: near[s["id"]])
            for i, s in enumerate(order):
                z = {"manga": round(near[s["id"]], 3), "futuristic": round(30 + 10 * near[s["id"]], 2)}.get(style, i + 1)
                shapes.append(_shape(a, style, group[s["id"]], z, pen))
        shapes.sort(key=lambda s: s["z"])
        if ground is not None:
            shapes.insert(0, ground[v])
        if extra is not None:
            shapes.extend(extra.get(v, []))
        geometry[v] = shapes
    a.now, a.lift = keep_now, keep_lift
    return {"status": "authored", "denominator": scale, "validRange": {"minDenominator": valid[0], "maxDenominator": valid[1]}, "geometry": geometry, "decisions": decisions}


def selftest(a, style):
    """States the finest drawn scale of a rendition again from its solids and counts the shapes whose geometry differs from what its hand wrote."""
    rend = a.rendition(style)
    k = sorted(rend["representations"], key=int)[-1]
    solids = {s["id"]: s for s in rend["volumes"][k]["body"]}
    same = differ = 0
    first = None
    for sh in rend["representations"][k]["geometry"]["elevation"]:
        so = solids.get(sh["id"])
        if so is None:
            continue
        try:
            mine = shape_of(a, style, so, 0)
        except ValueError as e:
            differ += 1
            first = first or str(e)
            continue
        if mine["kind"] != sh["kind"]:
            differ += 1
            first = first or (sh["id"] + " kind " + sh["kind"])
            continue
        if mine["kind"] == "poly":
            ok = len(mine["points"]) == len(sh["points"]) and np.allclose(np.asarray(mine["points"], float), np.asarray([p[:2] for p in sh["points"]], float), atol=2e-3) and all(abs(mine["solid"].get(f, 0) - sh["solid"].get(f, 0)) < 2e-3 for f in ("z0", "z1")) and mine["solid"]["kind"] == sh["solid"]["kind"] and mine["solid"].get("sweep") == sh["solid"].get("sweep")
        else:
            ga = unary_union([MultiPoint(np.vstack([r1, r2])[:, :2]).convex_hull for r1, r2 in zip(_rings(mine["sections"])[:-1], _rings(mine["sections"])[1:])])
            gb = unary_union([MultiPoint(np.vstack([r1, r2])[:, :2]).convex_hull for r1, r2 in zip(_rings(sh["sections"])[:-1], _rings(sh["sections"])[1:])])
            ok = ga.symmetric_difference(gb).area <= 0.03 * max(gb.area, 1e-6)
        same += ok
        differ += not ok
        if not ok and first is None:
            first = sh["id"] + " " + json.dumps(mine)[:200] + " != " + json.dumps(sh)[:200]
    return k, same, differ, first


def wash_path(points):
    """A closed freehand outline through placed points (Catmull-Rom as cubic segments), as the `d` of a `path` shape."""
    m = len(points)
    d = "M%s,%s" % (n(points[0][0]), n(points[0][1]))
    for i in range(m):
        p0, p1, p2, p3 = points[(i - 1) % m], points[i], points[(i + 1) % m], points[(i + 2) % m]
        c1 = (p1[0] + (p2[0] - p0[0]) / 6, p1[1] + (p2[1] - p0[1]) / 6)
        c2 = (p2[0] - (p3[0] - p1[0]) / 6, p2[1] - (p3[1] - p1[1]) / 6)
        d += "C%s,%s %s,%s %s,%s" % (n(c1[0]), n(c1[1]), n(c2[0]), n(c2[1]), n(p2[0]), n(p2[1]))
    return d + "Z"


def swatches(style):
    with open(os.path.join(CATALOG, "🎭️styles", style, "🔣️.json"), encoding="utf8") as f:
        doc = json.load(f)
    reg = doc.get("style", doc)
    return {k: tuple(int(v["light"][i:i + 2], 16) for i in (1, 3, 5)) for k, v in reg["swatches"].items()}, reg


def style_picture(a, style, rep, path, scale, cell=0.004, zoom=1):
    """The three views of a styled drawing in its swatches (rest pose or the pose set on the asset), side by side."""
    from shapely import affinity
    sw, _ = swatches(style)
    rend = a.rendition(style)
    solids = {s["id"]: s for s in rend["volumes"][str(scale)]["body"]}
    layers, dx = [], 0.0
    for v in VIEWS:
        gs = []
        for sh in rep["geometry"][v]:
            if sh["id"] in solids:
                gs.append((a.cast([solids[sh["id"]]], v), sw[sh["swatch"]]))
        x0 = min(g.bounds[0] for g, _ in gs)
        x1 = max(g.bounds[2] for g, _ in gs)
        for g, c in gs:
            layers.append((affinity.translate(g.buffer(0.004), dx - x0), (60, 60, 60, 1.0)))
            layers.append((affinity.translate(g, dx - x0), c + (1.0,)))
        dx += x1 - x0 + 0.12
    picture(path, layers, cell=cell, zoom=zoom)


def representation(scale, valid, pens, geometry, decisions):
    return {"status": "authored", "denominator": scale, "validRange": {"minDenominator": valid[0], "maxDenominator": valid[1]}, "pens": pens, "hatches": [], "geometry": geometry, "decisions": decisions}


def run(a, realistic, styles, argv):
    """`look` (default): compares every drawing with the body it stands for and writes pictures; `write`: puts the scales into the asset file and the rendition files."""
    from shapely import affinity
    mode = argv[1] if len(argv) > 1 else "look"
    only = argv[2:] or None
    for scale, rep in realistic.items():
        body = a.asset["volumes"][str(scale)]["body"]
        pose = a.asset["presentation"]["defaultPose"]
        if next(p for p in a.asset["poses"] if p["id"] == pose)["bones"]:
            a.pose(pose, body)
        if mode == "look" and (only is None or "realistic" in only):
            layers, dx = [], 0.0
            for v in VIEWS:
                cast = a.cast(body, v)
                draw = a.drawn(rep["geometry"][v], v, scale)
                print("%s 1:%s %-9s %d shapes  body %s  drawing %s  IoU %.3f  edge %.1f %%" % (a.slug, scale, v, len(rep["geometry"][v]), box(cast), box(draw), *compare(cast, draw)))
                x0 = min(cast.bounds[0], draw.bounds[0])
                for sh in sorted(rep["geometry"][v], key=lambda s: s["z"]):
                    g = a.drawn([sh], v, scale)
                    t = int(40 + 190 * sh["tone"])
                    layers.append((affinity.translate(g.buffer(0.006), dx - x0), (30, 30, 30, 1.0)))
                    layers.append((affinity.translate(g, dx - x0), (t, t, t, 1.0)))
                layers.append((affinity.translate(cast, dx - x0), (255, 0, 170, 0.35)))
                dx += max(cast.bounds[2], draw.bounds[2]) - x0 + 0.12
            picture(os.path.join(GENERATED, "%s-realistic-%s.png" % (a.slug, scale)), layers, cell=scale / 1e5, zoom=1)
        if mode == "write" and (only is None or "realistic" in only):
            print("realistic", scale, put_scale(a.path, ["asset", "representations"], scale, rep), "bytes")
    for scale, per in styles.items():
        for style, rep in per.items():
            if only is not None and style not in only:
                continue
            if mode == "look":
                print("%s 1:%s %-10s %s" % (a.slug, scale, style, {v: len(rep["geometry"][v]) for v in VIEWS}))
                style_picture(a, style, rep, os.path.join(GENERATED, "%s-%s-%s.png" % (a.slug, style, scale)), scale, cell=scale / 1e5)
            else:
                print(style, scale, put_scale(a.style_path(style), ["rendition", "representations"], scale, rep), "bytes")


def poly(id, bone, tone, material, z, points, region=None, regions=None, filled=True, pen=None, closed=True, solid=None, role="body"):
    """One realistic `poly` shape in the member order the asset files keep."""
    s = {"id": id, "bone": bone, "role": role, "filled": filled, "tone": tone}
    if region:
        s["region"] = region
    if regions:
        s["regions"] = regions
    s["material"] = material
    if pen:
        s["penMm"] = pen
    s.update(z=z, kind="poly", points=[list(p) for p in points], closed=closed)
    if solid:
        s["solid"] = solid
    return s


def decide(essence, proportions, simplified, omitted):
    return {"essence": text(*essence), "proportions": text(*proportions), "simplified": text(*simplified), "omitted": text(*omitted)}


def ground_wash(id, bone, d):
    return {"id": id, "bone": bone, "role": "ground", "groundProjection": True, "z": 0, "filled": True, "tone": 0.8, "swatch": "shadow-blue", "kind": "path", "d": d}


def load_board():
    return sys.modules[__name__]


def suit(a, rep, scale, min_feature=0.2, quiet=False):
    """Offline estimate of the `feature` check of the print profile: the visible part of every filled shape, in every pose, view and at both ends of the valid range."""
    from shapely import affinity
    body = a.asset["volumes"][str(scale)]["body"]
    worst = {}
    for pose in [p for p in a.asset["poses"] if not p.get("key")]:
        if pose["bones"] or pose.get("ground") == "auto":
            a.pose(pose["id"], body)
        for v in VIEWS:
            shapes = [s for s in rep["geometry"][v] if s.get("filled") and s.get("role") != "ground" and s.get("closed", True)]
            shapes = sorted(shapes, key=lambda s: s["z"])
            outs = [a.drawn([s], v, scale) for s in shapes]
            pens = [s.get("penMm") or rep["pens"][s["role"]] for s in shapes]
            for den in sorted({rep["validRange"]["minDenominator"], scale, rep["validRange"]["maxDenominator"]}):
                k = 1000 / den
                for i, s in enumerate(shapes):
                    g = affinity.scale(outs[i], k, k, origin=(0, 0))
                    covers = [affinity.scale(outs[j], k, k, origin=(0, 0)).buffer(pens[j] / 2) for j in range(i + 1, len(shapes)) if shapes[j]["z"] > s["z"] or j > i]
                    vis = g.difference(unary_union(covers)) if covers else g
                    parts = [p for p in (vis.geoms if hasattr(vis, "geoms") else [vis]) if p.area >= (min_feature / 2) ** 2]
                    if not parts:
                        continue
                    vis = unary_union(parts)
                    x0, y0, x1, y1 = vis.bounds
                    side = min(x1 - x0, y1 - y0)
                    raw, tol = 0.0, max(0.01 * vis.area, (min_feature / 2) ** 2)
                    if side < min_feature:
                        lo, hi = 0.0, side
                        for _ in range(12):
                            mid = (lo + hi) / 2
                            lost = vis.area - vis.buffer(-mid / 2).buffer(mid / 2).area
                            if lost <= tol + 4 * (1 - math.pi / 4) * (mid / 2) ** 2:
                                lo = mid
                            else:
                                hi = mid
                        raw = lo
                    width = max(raw, min(side, min_feature)) + pens[i]
                    if width < min_feature - 1e-9 and width < worst.get(s["id"], (9,))[0]:
                        worst[s["id"]] = (round(width, 3), pose["id"], v, den)
    if not quiet:
        print("%s 1:%s offline feature estimate: %s" % (a.slug, scale, worst or "clean"))
    return worst


def envelope(a, realistic, scale, tolerances={"goofy": 0.25, "aquarell": 0.08, "manga": 0.05, "futuristic": 0.06, "retro": 0.1}):
    """Offline estimate of `style-envelope`: the box of every styled body in the default pose against the box of the realistic drawing, per view (largest edge deviation relative to the realistic extent)."""
    body = a.asset["volumes"][str(scale)]["body"]
    pose = a.asset["presentation"]["defaultPose"]
    spec = next(p for p in a.asset["poses"] if p["id"] == pose)
    if spec["bones"] or spec.get("ground") == "auto":
        a.pose(pose, body)
    out = {}
    for style, tol in tolerances.items():
        solids = a.rendition(style)["volumes"][str(scale)]["body"]
        worst = 0.0
        for v in VIEWS:
            r = a.drawn(realistic["geometry"][v], v, scale).bounds
            s = a.cast(solids, v).bounds
            w, h = r[2] - r[0], r[3] - r[1]
            worst = max(worst, abs(s[0] - r[0]) / w, abs(s[2] - r[2]) / w, abs(s[1] - r[1]) / h, abs(s[3] - r[3]) / h)
        out[style] = (round(100 * worst, 1), "ok" if worst <= tol else "OVER %s" % (100 * tol))
    print("%s 1:%s offline envelope estimate %%: %s" % (a.slug, scale, out))
    return out
