"""🧰️ Bench of batch b07 (ticket FINISH-STAFFAGE-END-TO-END): the shared mechanics of the per-asset sheets `🧰️<slug>.py`.

Nothing here holds geometry of an asset. It offers
- the rest frames of a rig and the world box of a solid (a ruler to draw by),
- `drawn(solid, ...)`: the drawing shape of one styled part that the style sheet typed once in space (the hand of every style states a part once and
  shows it in the three views: a loft is drawn as the loft, a turned part as its revolved profile, a plate as its extruded outline),
- the surgical writers that replace exactly one `"<scale>": {...}` object of a catalog file and leave every other byte as it is.
"""
import json, math, os, re

ROOT = "/Users/ueli/Documents/semio"
S = ROOT + "/🎓️teaching/🏛️architecture/🧍️staffage"
CAT = S + "/🗂️catalog"
T = ROOT + "/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️15/FINISH-STAFFAGE-END-TO-END"
STYLES = ["goofy", "aquarell", "manga", "futuristic", "retro"]


def text(en, de):
    return {"en": en, "de": de}


# ---------------------------------------------------------------- reading
def asset_path(cat, slug):
    return f"{CAT}/{cat}/{slug}/🔣️.json"


def style_path(cat, slug, style):
    return f"{CAT}/{cat}/{slug}/🎭️styles/{style}/🔣️.json"


def read(path):
    with open(path, encoding="utf8") as f:
        return json.load(f)


# ---------------------------------------------------------------- vectors
def mat_mul(a, b):
    return [[sum(a[i][k] * b[k][j] for k in range(3)) for j in range(3)] for i in range(3)]


def mat_vec(a, v):
    return [sum(a[i][k] * v[k] for k in range(3)) for i in range(3)]


def quat_mat(q):
    x, y, z, w = q
    n = math.sqrt(x * x + y * y + z * z + w * w)
    x, y, z, w = x / n, y / n, z / n, w / n
    return [[1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)],
            [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)],
            [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)]]


def quat_mul(a, b):
    ax, ay, az, aw = a
    bx, by, bz, bw = b
    return [aw * bx + ax * bw + ay * bz - az * by, aw * by - ax * bz + ay * bw + az * bx, aw * bz + ax * by - ay * bx + az * bw, aw * bw - ax * bx - ay * by - az * bz]


def mat_quat(m):
    t = m[0][0] + m[1][1] + m[2][2]
    if t > 0:
        s = math.sqrt(t + 1) * 2
        return [(m[2][1] - m[1][2]) / s, (m[0][2] - m[2][0]) / s, (m[1][0] - m[0][1]) / s, s / 4]
    if m[0][0] > m[1][1] and m[0][0] > m[2][2]:
        s = math.sqrt(1 + m[0][0] - m[1][1] - m[2][2]) * 2
        return [s / 4, (m[0][1] + m[1][0]) / s, (m[0][2] + m[2][0]) / s, (m[2][1] - m[1][2]) / s]
    if m[1][1] > m[2][2]:
        s = math.sqrt(1 + m[1][1] - m[0][0] - m[2][2]) * 2
        return [(m[0][1] + m[1][0]) / s, s / 4, (m[1][2] + m[2][1]) / s, (m[0][2] - m[2][0]) / s]
    s = math.sqrt(1 + m[2][2] - m[0][0] - m[1][1]) * 2
    return [(m[0][2] + m[2][0]) / s, (m[1][2] + m[2][1]) / s, s / 4, (m[1][0] - m[0][1]) / s]


def r(n, d=5):
    v = round(n, d)
    return 0.0 if v == 0 else v


# ---------------------------------------------------------------- rig at rest
def rest_frames(asset):
    """Bone id -> (origin, R) with the columns of R the axes u, v, w of the bone in the world (x ahead, y up, z left), README "Rest placement of a bone"."""
    bones = {b["id"]: b for b in asset["rig"]["bones"]}
    out = {}

    def solve(i):
        if i in out:
            return out[i]
        b = bones[i]
        if b.get("parent") is None:
            po, pr = [0, 0, 0], [[1, 0, 0], [0, 1, 0], [0, 0, 1]]
        else:
            po, pr = solve(b["parent"])
        a, ab, tw = (math.radians(b.get(k, 0) or 0) for k in ("angleDeg", "abductionDeg", "twistDeg"))
        rw = [[math.cos(a), -math.sin(a), 0], [math.sin(a), math.cos(a), 0], [0, 0, 1]]
        rv = [[math.cos(ab), 0, -math.sin(ab)], [0, 1, 0], [math.sin(ab), 0, math.cos(ab)]]
        ru = [[1, 0, 0], [0, math.cos(tw), math.sin(tw)], [0, -math.sin(tw), math.cos(tw)]]
        o = [p + q for p, q in zip(po, mat_vec(pr, [b.get("x", 0) or 0, b.get("y", 0) or 0, b.get("z", 0) or 0]))]
        out[i] = (o, mat_mul(pr, mat_mul(rw, mat_mul(rv, ru))))
        return out[i]

    for i in bones:
        solve(i)
    return out


def to_world(frame, p):
    o, m = frame
    return [a + b for a, b in zip(o, mat_vec(m, p))]


# ---------------------------------------------------------------- solids as point clouds (bone-local)
def _placed(solid, pts):
    t = solid.get("transform")
    if not t:
        return pts
    m = quat_mat(t["rotation"]) if "rotation" in t else [[1, 0, 0], [0, 1, 0], [0, 0, 1]]
    tr = t.get("translation", [0, 0, 0])
    if "scale" in t:
        raise ValueError("scale transform: " + solid["id"])
    return [[a + b for a, b in zip(mat_vec(m, p), tr)] for p in pts]


def section_frame(sections, i):
    """The x, y axes and normal of section i in the frame of the solid (README Volume, `loft`)."""
    s = sections[i]
    if "rotation" in s:
        m = quat_mat(s["rotation"])
        return [m[0][0], m[1][0], m[2][0]], [m[0][1], m[1][1], m[2][1]], [m[0][2], m[1][2], m[2][2]]
    a = sections[max(i - 1, 0)]["at"]
    b = sections[min(i + 1, len(sections) - 1)]["at"]
    d = [q - p for p, q in zip(a, b)]
    n = math.sqrt(sum(c * c for c in d)) or 1
    d = [c / n for c in d]
    x = [1 - d[0] * d[0], -d[0] * d[1], -d[0] * d[2]]
    xn = math.sqrt(sum(c * c for c in x))
    x = [0, 0, 1] if xn < 1e-9 else [c / xn for c in x]
    y = [d[1] * x[2] - d[2] * x[1], d[2] * x[0] - d[0] * x[2], d[0] * x[1] - d[1] * x[0]]
    return x, y, d


def cloud(solid, n=24):
    """Points on the surface of a solid in the frame of its bone; enough for boxes and outlines."""
    k = solid["kind"]
    pts = []
    if k == "loft":
        for i, s in enumerate(solid["sections"]):
            x, y, _ = section_frame(solid["sections"], i)
            e = 2 / s.get("exponent", 2)
            for j in range(n):
                a = 2 * math.pi * j / n
                c, sn = math.cos(a), math.sin(a)
                px = s["rx"] * math.copysign(abs(c) ** e, c)
                py = s["ry"] * math.copysign(abs(sn) ** e, sn)
                pts.append([s["at"][q] + px * x[q] + py * y[q] for q in range(3)])
    elif k == "ellipsoid":
        a, b, c = solid["radii"]
        for i in range(n + 1):
            th = math.pi * i / n
            for j in range(n):
                ph = 2 * math.pi * j / n
                pts.append([a * math.cos(th), b * math.sin(th) * math.cos(ph), c * math.sin(th) * math.sin(ph)])
    elif k == "capsule":
        for p, rad in ((solid["p0"], solid["r0"]), (solid["p1"], solid["r1"])):
            ls = solid.get("lateralScale", 1)
            for i in range(n + 1):
                th = math.pi * i / n
                for j in range(n):
                    ph = 2 * math.pi * j / n
                    pts.append([p[0] + rad * math.cos(th), p[1] + rad * math.sin(th) * math.cos(ph), p[2] + ls * rad * math.sin(th) * math.sin(ph)])
    elif k == "box":
        u, v, w = (c / 2 for c in solid["size"])
        pts = [[sx * u, sy * v, sz * w] for sx in (-1, 1) for sy in (-1, 1) for sz in (-1, 1)]
    elif k == "extrude":
        prof = solid["profile"]
        cx = sum(p[0] for p in prof) / len(prof)
        cy = sum(p[1] for p in prof) / len(prof)
        tp = solid.get("taperTo", [1, 1])
        for depth, sc in ((solid["from"], tp[0]), (solid["to"], tp[1])):
            for p in prof:
                a, b = cx + (p[0] - cx) * sc, cy + (p[1] - cy) * sc
                pts.append({"xy": [a, b, depth], "yz": [depth, a, b], "zx": [b, depth, a]}[solid.get("plane", "xy")])
    elif k == "revolve":
        ax = solid.get("axis", [1, 0, 0])
        og = solid.get("origin", [0, 0, 0])
        ls = solid.get("lateralScale", 1)
        e1 = [0, 1, 0] if abs(ax[1]) < 0.9 else [0, 0, 1]
        dot = sum(p * q for p, q in zip(e1, ax))
        e1 = [p - dot * q for p, q in zip(e1, ax)]
        ln = math.sqrt(sum(c * c for c in e1))
        e1 = [c / ln for c in e1]
        e2 = [ax[1] * e1[2] - ax[2] * e1[1], ax[2] * e1[0] - ax[0] * e1[2], ax[0] * e1[1] - ax[1] * e1[0]]
        for a, rad in solid["profile"]:
            for j in range(n):
                ph = 2 * math.pi * j / n
                pts.append([og[q] + a * ax[q] + rad * math.cos(ph) * e1[q] + ls * rad * math.sin(ph) * e2[q] for q in range(3)])
    else:
        raise ValueError("kind " + k)
    return _placed(solid, pts)


def world_box(solid, frames):
    pts = [to_world(frames[solid["bone"]], p) for p in cloud(solid)]
    return [min(p[i] for p in pts) for i in range(3)] + [max(p[i] for p in pts) for i in range(3)]


def box_of(solids, frames):
    bs = [world_box(s, frames) for s in solids]
    return [min(b[i] for b in bs) for i in range(3)] + [max(b[i] for b in bs) for i in range(3)]


NEAR = {"elevation": lambda b: -b[2], "front": lambda b: b[3], "plan": lambda b: b[4]}


# ---------------------------------------------------------------- one styled part, drawn
LIMB = [0.5, 0.5, 0.5, 0.5]
STATIONS = [math.radians(a) for a in (7, 24, 42, 62, 90, 118, 138, 156, 173)]


def _loft_sections(solid):
    secs = solid["sections"]
    t = solid.get("transform")
    out = []
    for i, s in enumerate(secs):
        o = {"at": [r(c) for c in _placed(solid, [s["at"]])[0]], "rx": s["rx"], "ry": s["ry"]}
        if "exponent" in s:
            o["exponent"] = s["exponent"]
        q = s.get("rotation")
        if t and "rotation" in t:
            if q is None and abs(s["rx"] - s["ry"]) < 1e-9:
                q = [0.0, 0.0, 0.0, 1.0]
            if q is None:
                x, y, d = section_frame(secs, i)
                q = mat_quat([[x[0], y[0], d[0]], [x[1], y[1], d[1]], [x[2], y[2], d[2]]])
            q = quat_mul(t["rotation"], q)
            q = [r(c, 6) for c in q]
        if q is not None:
            o["rotation"] = q
        out.append(o)
    return out


def _ball_sections(solid):
    a, b, c = solid["radii"]
    t = solid.get("transform", {})
    q = quat_mul(t["rotation"], LIMB) if "rotation" in t else LIMB
    out = []
    for th in STATIONS:
        at = _placed(solid, [[a * math.cos(th), 0, 0]])[0]
        out.append({"at": [r(v) for v in at], "rx": r(max(b * math.sin(th), 1e-5)), "ry": r(max(c * math.sin(th), 1e-5)), "rotation": [r(v, 6) for v in q]})
    return out


def _capsule_sections(solid):
    p0, p1, r0, r1 = solid["p0"], solid["p1"], solid["r0"], solid["r1"]
    if "lateralScale" in solid:
        raise ValueError("capsule lateralScale " + solid["id"])
    d = [b - a for a, b in zip(p0, p1)]
    n = math.sqrt(sum(c * c for c in d))
    if n < 1e-7:
        raise ValueError("capsule without length " + solid["id"])
    d = [c / n for c in d]
    out = []
    for deg in (12, 38, 64):
        if r0 > 0:
            th = math.radians(deg)
            out.append({"at": [r(p - c * r0 * math.cos(th)) for p, c in zip(p0, d)], "rx": r(r0 * math.sin(th)), "ry": r(r0 * math.sin(th))})
    out.append({"at": [r(c) for c in p0], "rx": r(max(r0, 2e-5)), "ry": r(max(r0, 2e-5))})
    out.append({"at": [r(c) for c in p1], "rx": r(max(r1, 2e-5)), "ry": r(max(r1, 2e-5))})
    for deg in (64, 38, 12):
        if r1 > 0:
            th = math.radians(deg)
            out.append({"at": [r(p + c * r1 * math.cos(th)) for p, c in zip(p1, d)], "rx": r(r1 * math.sin(th)), "ry": r(r1 * math.sin(th))})
    return _placed(solid, None) if False else out


def geometry_of(solid, frames):
    """The drawing geometry of one typed part: the fields after `kind` of its shape."""
    k = solid["kind"]
    if k == "loft":
        return {"kind": "loft", "sections": _loft_sections(solid)}
    if k == "ellipsoid":
        return {"kind": "loft", "sections": _ball_sections(solid)}
    if k == "capsule":
        if solid.get("transform"):
            raise ValueError("capsule transform " + solid["id"])
        return {"kind": "loft", "sections": _capsule_sections(solid)}
    if solid.get("transform"):
        raise ValueError("transform on " + k + " " + solid["id"])
    if k == "revolve":
        if solid.get("axis", [1, 0, 0]) != [1, 0, 0] or any(solid.get("origin", [0, 0, 0])) or "sweepRad" in solid or "lateralScale" in solid:
            raise ValueError("revolve off the bone axis " + solid["id"])
        prof = solid["profile"][:-1] if solid["profile"][0] == solid["profile"][-1] else solid["profile"]
        return {"kind": "poly", "points": prof, "closed": True, "solid": {"kind": "revolved", "axisBone": solid["bone"], "axis": "u", "axisX": 0, "mirror": True}}
    if k == "extrude":
        if solid.get("holes") or "taperTo" in solid:
            raise ValueError("extrude with holes or taper " + solid["id"])
        plane = solid.get("plane", "xy")
        if plane == "xy":
            z = frames[solid["bone"]][0][2]
            return {"kind": "poly", "points": solid["profile"], "closed": True, "solid": {"kind": "extruded", "sweep": "w", "z0": r(solid["from"] + z), "z1": r(solid["to"] + z)}}
        if plane == "zx":
            return {"kind": "poly", "points": [[p[1], p[0]] for p in solid["profile"]], "closed": True, "solid": {"kind": "extruded", "sweep": "v", "z0": solid["from"], "z1": solid["to"]}}
    raise ValueError("no drawing rule for " + k + " " + solid.get("plane", "") + " " + solid["id"])


def drawn(solid, frames, z, pen=None, role=None, geometry=None, extra=None):
    """The 2D shape of one styled solid in one view: the same id, bone, tone and swatch, paint order `z`."""
    shape = {"id": solid["id"], "bone": solid["bone"], "role": role or solid.get("role", "body"), "z": z, "filled": True, "tone": solid["tone"], "swatch": solid["swatch"]}
    if pen is not None:
        shape["penMm"] = pen
    shape.update(geometry or geometry_of(solid, frames))
    if "weights" in solid:
        shape["weights"] = solid["weights"]
    if extra:
        shape.update(extra)
    return shape


# ---------------------------------------------------------------- surgical writing
def _skip_ws(s, i):
    while s[i] in " \t\r\n":
        i += 1
    return i


_STR = re.compile(r'"(?:[^"\\]|\\.)*"', re.S)
_ATOM = re.compile(r'[-+0-9.eEa-z]+')


def _value_end(s, i):
    """Index after the JSON value that starts at i."""
    c = s[i]
    if c == '"':
        return _STR.match(s, i).end()
    if c in "{[":
        depth = 0
        while True:
            c = s[i]
            if c == '"':
                i = _STR.match(s, i).end()
                continue
            if c in "{[":
                depth += 1
            elif c in "}]":
                depth -= 1
                if depth == 0:
                    return i + 1
            i += 1
    return _ATOM.match(s, i).end()


def span(s, path):
    """(start, end) of the value at `path` (object keys only) in the JSON text, or None; for a missing last key returns ("missing", end of the parent object)."""
    i = _skip_ws(s, 0)
    for depth, key in enumerate(path):
        assert s[i] == "{", (path, depth)
        i = _skip_ws(s, i + 1)
        found = False
        while s[i] != "}":
            m = _STR.match(s, i)
            name = json.loads(m.group(0))
            i = _skip_ws(s, m.end())
            assert s[i] == ":"
            i = _skip_ws(s, i + 1)
            if name == key:
                found = True
                break
            i = _skip_ws(s, _value_end(s, i))
            if s[i] == ",":
                i = _skip_ws(s, i + 1)
        if not found:
            if depth == len(path) - 1:
                return ("missing", i)
            return None
    return (i, _value_end(s, i))


def dumps(o):
    return json.dumps(o, ensure_ascii=False)


def format_scale(obj, indent=6):
    """The text of one scale object in the hand-kept layout of the rendition files: fields on their own lines, one shape per line."""
    p1, p2, p3 = " " * (indent + 2), " " * (indent + 4), " " * (indent + 6)
    lines = ["{"]
    keys = list(obj)
    for n, key in enumerate(keys):
        comma = "," if n < len(keys) - 1 else ""
        v = obj[key]
        if key == "geometry":
            lines.append(f'{p1}"geometry": {{')
            views = list(v)
            for m, view in enumerate(views):
                lines.append(f'{p2}"{view}": [')
                for j, shape in enumerate(v[view]):
                    lines.append(p3 + dumps(shape) + ("," if j < len(v[view]) - 1 else ""))
                lines.append(p2 + "]" + ("," if m < len(views) - 1 else ""))
            lines.append(p1 + "}" + comma)
        elif key == "decisions" and isinstance(v, dict):
            lines.append(f'{p1}"decisions": {{')
            ks = list(v)
            for m, dk in enumerate(ks):
                lines.append(f'{p2}{dumps(dk)}: {dumps(v[dk])}' + ("," if m < len(ks) - 1 else ""))
            lines.append(p1 + "}" + comma)
        else:
            lines.append(f"{p1}{dumps(key)}: {dumps(v)}{comma}")
    lines.append(" " * indent + "}")
    return "\n".join(lines)


def _write_checked(path, old_text, new_text, changed_path):
    before, after = json.loads(old_text), json.loads(new_text)

    def strip(doc):
        d = doc
        for key in changed_path[:-1]:
            d = d[key]
        d.pop(changed_path[-1], None)
        return doc

    value = after
    for key in changed_path:
        value = value[key]
    assert strip(before) == strip(json.loads(new_text)), "another part of the file changed"
    tmp = path + ".b07.tmp"
    with open(tmp, "w", encoding="utf8") as f:
        f.write(new_text)
    with open(path, encoding="utf8") as f:
        assert f.read() == old_text, "file changed underneath: re-run"
    os.replace(tmp, path)
    return value


def put_scale(path, parent, scale, obj):
    """Replaces (or adds as the last key) `parent[scale]` of the JSON file with `obj`; every other byte stays."""
    with open(path, encoding="utf8") as f:
        old = f.read()
    where = span(old, parent + [scale])
    assert where is not None, (path, parent)
    body = format_scale(obj)
    if where[0] == "missing":
        end = where[1]
        j = end - 1
        while old[j] in " \t\r\n":
            j -= 1
        new = old[: j + 1] + ",\n      " + dumps(scale) + ": " + body + old[j + 1:]
    else:
        new = old[: where[0]] + body + old[where[1]:]
    return _write_checked(path, old, new, parent + [scale])


def order_keys(reps_path_doc):
    return reps_path_doc


# ---------------------------------------------------------------- sheets: realistic
def E(id, bone, tone, pts, z0, z1, sweep="w", **kw):
    """A prismatic part: its profile in the bone plane and the span it is swept over (README "Solid placements")."""
    return {"id": id, "bone": bone, "role": "body", "filled": True, "tone": tone, **kw, "kind": "poly", "points": pts, "closed": True, "solid": {"kind": "extruded", "sweep": sweep, "z0": z0, "z1": z1}}


def R(id, bone, tone, pts, **kw):
    """A turned part: its half profile about the bone axis."""
    return {"id": id, "bone": bone, "role": "body", "filled": True, "tone": tone, **kw, "kind": "poly", "points": pts, "closed": True, "solid": {"kind": "revolved", "axisBone": bone, "axis": "u", "axisX": 0, "axisZ": 0, "mirror": True}}


def P(id, bone, tone, pts, **kw):
    return {"id": id, "bone": bone, "role": "body", "filled": True, "tone": tone, **kw, "kind": "poly", "points": pts, "closed": True}


def views(parts):
    """parts: (shape, (z elevation, z front, z plan)); a part may be a dict {view: shape} when the views differ. z None leaves the part out of that view."""
    out = {"elevation": [], "front": [], "plan": []}
    for shape, zs in parts:
        for view, z in zip(out, zs):
            if z is None:
                continue
            s = shape[view] if "id" not in shape else shape
            first = {k: s[k] for k in ("id", "bone", "role") if k in s}
            out[view].append({**first, "z": z, **{k: v for k, v in s.items() if k not in first}})
    for view in out:
        out[view].sort(key=lambda s: s["z"])
    return out


def realistic(cat, slug, pens, geometry, decisions, hatches=()):
    keys = ["silhouette", "retained", "merged", "omitted", "thinElements", "hatching", "styles", "overlays"]
    assert list(decisions) == keys, list(decisions)
    rep = {"status": "authored", "denominator": 500, "validRange": {"minDenominator": 350, "maxDenominator": 1000}, "pens": pens, "hatches": list(hatches), "geometry": geometry, "decisions": decisions}
    put_scale(asset_path(cat, slug), ["asset", "representations"], "500", rep)
    return {v: len(geometry[v]) for v in geometry}


# ---------------------------------------------------------------- sheets: styles
def turned_stack(tiers):
    """Octagonal tiers stacked along the bone (`extrude` in the yz plane with a taper) drawn as the one turned outline they make: [axial, radius] through every tier."""
    pts = []
    for s in tiers:
        prof = s["profile"]
        cy = sum(p[0] for p in prof) / len(prof)
        cz = sum(p[1] for p in prof) / len(prof)
        assert abs(cy) < 1e-6 and abs(cz) < 1e-6, ("tier off the axis", s["id"], cy, cz)
        rad = max(abs(p[0]) for p in prof)
        t0, t1 = s.get("taperTo", [1, 1])
        for a, q in ((s["from"], rad * t0), (s["to"], rad * t1)):
            if not pts or abs(pts[-1][0] - a) > 1e-9 or abs(pts[-1][1] - q) > 1e-9:
                pts.append([r(a), r(q)])
    pts = [[pts[0][0], 0.0]] + pts + [[pts[-1][0], 0.0]]
    bone = tiers[0]["bone"]
    return {"kind": "poly", "points": pts, "closed": True, "solid": {"kind": "revolved", "axisBone": bone, "axis": "u", "axisX": 0.0, "axisZ": 0.0, "mirror": True}}


def _numbers(d):
    return [float(n) for n in re.findall(r"-?\d*\.?\d+(?:e-?\d+)?", d)]


def dash(x0, y0, x1, y1, lean=0.0):
    """A ground dash of five placed points between two corners, fuller on one side, as one closed wash outline."""
    w, h = x1 - x0, y1 - y0
    p = [(x0, y0 + h * (0.55 + lean)), (x0 + w * 0.3, y0 + h * 0.98), (x1 - w * 0.08, y0 + h * 0.78), (x1 - w * 0.2, y0 + h * 0.05), (x0 + w * 0.22, y0 + h * 0.12)]
    n = len(p)
    f = lambda v: format(r(v, 4), "g")
    d = f"M{f(p[0][0])},{f(p[0][1])}"
    for i in range(n):
        a, b, c, e = p[(i - 1) % n], p[i], p[(i + 1) % n], p[(i + 2) % n]
        c1 = (b[0] + (c[0] - a[0]) / 6, b[1] + (c[1] - a[1]) / 6)
        c2 = (c[0] - (e[0] - b[0]) / 6, c[1] - (e[1] - b[1]) / 6)
        d += f"C{f(c1[0])},{f(c1[1])} {f(c2[0])},{f(c2[1])} {f(c[0])},{f(c[1])}"
    return d + "Z"


def styled(cat, slug, style, pen=None, drop=(), special=None, merged=None, ground=None, z=None, note=None, dry=False, drop_below=0.0):
    """Draws the 1:500 sheet of one style: every part the style sheet typed for the 1:500 figure, shown in the three views in the paint order of the same hand at 1:200.
    `drop` parts too small to draw, `special` id -> geometry typed in the asset sheet, `merged` id -> ids of the tiers it stands for, `ground` view -> shape (aquarell), `z` id -> (ze, zf, zp)."""
    path = style_path(cat, slug, style)
    doc = read(path)["rendition"]
    asset = read(asset_path(cat, slug))["asset"]
    frames = rest_frames(asset)
    body = doc["volumes"]["500"]["body"]
    by_id = {s["id"]: s for s in body}
    finer = doc["representations"]["200"]["geometry"]
    special, merged, z = special or {}, merged or {}, z or {}
    small = [s["id"] for s in body for b in [world_box(s, frames)] if max(b[3] - b[0], b[4] - b[1], b[5] - b[2]) < drop_below]
    for bone in {s["bone"] for s in body}:
        mine = [s["id"] for s in body if s["bone"] == bone]
        if all(i in small or i in drop for i in mine):
            small = [i for i in small if i not in mine]
    hidden = set(drop) | set(small) | {i for ids in merged.values() for i in ids[1:]}
    geometry = {}
    for vi, view in enumerate(("elevation", "front", "plan")):
        z200 = {s["id"]: (s["z"], n) for n, s in enumerate(finer[view])}
        known = [(NEAR[view](world_box(s, frames)), z200[s["id"]][0]) for s in body if s["id"] in z200]
        shapes = []
        for n, solid in enumerate(body):
            i = solid["id"]
            if i in hidden:
                continue
            if i in z:
                zz, at = z[i][vi], n
            elif i in z200:
                zz, at = z200[i]
            else:
                near = NEAR[view](world_box(solid, frames))
                below = [k for k in known if k[0] <= near + 1e-9]
                zz, at = (max(below, key=lambda k: k[0])[1] if below else min(k[1] for k in known)) + 0.001, 1000 + n
            geo = special.get(i) or (turned_stack([by_id[j] for j in merged[i]]) if i in merged else geometry_of(solid, frames))
            shapes.append((zz, at, drawn(solid, frames, zz, pen, geometry=geo)))
        shapes.sort(key=lambda t: (t[0], t[1]))
        geometry[view] = [s for _, _, s in shapes]
        if ground:
            geometry[view].insert(0, ground[view])
    dec = doc["volumes"]["500"]["decisions"]
    decisions = {k: dec[k] for k in ("essence", "proportions", "simplified", "omitted")}
    if small or drop:
        gone = ", ".join(sorted(set(small) | set(drop)))
        decisions["omitted"] = text(decisions["omitted"]["en"].rstrip(". ") + f". The 1:500 drawing leaves out the parts under {round(drop_below * 1000)} mm ({round(drop_below * 2, 3)} mm on paper), which the body keeps: {gone}.", decisions["omitted"]["de"].rstrip(". ") + f". Die Zeichnung 1:500 lässt die Teile unter {round(drop_below * 1000)} mm ({str(round(drop_below * 2, 3)).replace('.', ',')} mm auf Papier) weg, die der Körper behält: {gone}.")
    if note:
        decisions["simplified"] = text(decisions["simplified"]["en"].rstrip(". ") + ". " + note[0], decisions["simplified"]["de"].rstrip(". ") + ". " + note[1])
    rep = {"status": "authored", "denominator": 500, "validRange": {"minDenominator": 350, "maxDenominator": 1000}, "geometry": geometry, "decisions": decisions}
    if not dry:
        put_scale(path, ["rendition", "representations"], "500", rep)
    return {v: len(geometry[v]) for v in geometry}


def pool_like(cat, slug, grow=1.0):
    """The ultramarine ground dash of the aquarell 1:500 sheet: where the 1:200 puddle lies, as a five-point dash, a little fuller."""
    finer = read(style_path(cat, slug, "aquarell"))["rendition"]["representations"]["200"]["geometry"]
    out = {}
    for view in finer:
        g = [s for s in finer[view] if s["role"] == "ground"]
        assert len(g) == 1 and g[0]["kind"] == "path", (slug, view)
        n = _numbers(g[0]["d"])
        xs, ys = n[0::2], n[1::2]
        cx, cy = (min(xs) + max(xs)) / 2, (min(ys) + max(ys)) / 2
        hx, hy = (max(xs) - min(xs)) / 2 * grow, (max(ys) - min(ys)) / 2 * grow
        out[view] = {**{k: v for k, v in g[0].items() if k != "d"}, "d": dash(cx - hx, cy - hy, cx + hx, cy + hy)}
    return out


PENS_18 = {"body": 0.18, "detail": None, "texture": None, "glazing": None, "ground": 0.25}
PENS_20 = {"body": 0.2, "detail": None, "texture": None, "glazing": None, "ground": 0.25}


def all_styles(cat, slug, goofy, retro, futuristic=0.08, below=0.03, **more):
    """The five styled 1:500 sheets of one asset; `goofy`, `retro`, `futuristic` are the pens (paper mm) of the small figure, `more` per style the typed exceptions."""
    out = {}
    pens = {"goofy": goofy, "aquarell": None, "manga": None, "futuristic": futuristic, "retro": retro}
    for style in STYLES:
        kw = dict(more.get(style, {}))
        if style == "aquarell":
            kw.setdefault("ground", pool_like(cat, slug))
        out[style] = styled(cat, slug, style, pen=pens[style], drop_below=below, **kw)
    return out


def run(real, styles):
    import sys
    what = sys.argv[1:] or ["real", "styles"]
    if "real" in what:
        print("realistic", real())
    if "styles" in what:
        print(styles())
