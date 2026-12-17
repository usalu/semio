"""🧰️ Bench of batch b05 (1:500 drawings): surgical text edits of one `"500": {...}` object and the 2D twin of a styled solid.

Nothing here invents a form. The realistic drawing of an asset is typed shape by shape in its own script `🧰️<slug>.py`.
A styled drawing follows the hand of its rendition: every part of the styled 1:500 body (typed once in space by the style's
modeller) is drawn as its 2D twin, exactly as the boards of the roll-out ticket wrote the finer scales (a loft solid is the
same loft shape in the three views, an extruded plate its profile with a `solid` placement, a ball or hose a loft of round
sections). The per-asset script states which parts are painted, in which order, with which pen, the ground stroke and the
decisions. `write_*` replace the text of that one object only; every other byte of the file stays as it is.
"""
import json
import math
import os

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../../../.."))
S = os.path.join(ROOT, "🎓️teaching/🏛️architecture/🧍️staffage")
STYLES = ("goofy", "aquarell", "manga", "futuristic", "retro")
VIEWS = ("elevation", "front", "plan")
RANGE = {"minDenominator": 350, "maxDenominator": 1000}


def text(en, de):
    return {"en": en, "de": de}


def asset_path(cat, slug):
    return os.path.join(S, "🗂️catalog", cat, slug, "🔣️.json")


def style_path(cat, slug, style):
    return os.path.join(S, "🗂️catalog", cat, slug, "🎭️styles", style, "🔣️.json")


def read(path):
    with open(path, encoding="utf8") as file:
        return file.read()


# ---------------------------------------------------------------- text surgery

def _skip_string(t, i):
    i += 1
    while t[i] != '"':
        i += 2 if t[i] == "\\" else 1
    return i + 1


def _value_end(t, i):
    """Index after the JSON value that starts at t[i]."""
    if t[i] == '"':
        return _skip_string(t, i)
    if t[i] in "{[":
        depth = 0
        while True:
            c = t[i]
            if c == '"':
                i = _skip_string(t, i)
                continue
            if c in "{[":
                depth += 1
            elif c in "}]":
                depth -= 1
                if depth == 0:
                    return i + 1
            i += 1
    while t[i] not in ",}] \n\r\t":
        i += 1
    return i


def _members(t, start):
    """(key, key_start, value_start, value_end) of every member of the object that starts at t[start] == '{'."""
    assert t[start] == "{"
    i = start + 1
    out = []
    while True:
        while t[i] in " \n\r\t,":
            i += 1
        if t[i] == "}":
            return out, i
        ks = i
        ke = _skip_string(t, i)
        key = json.loads(t[ks:ke])
        i = ke
        while t[i] in " \n\r\t:":
            i += 1
        ve = _value_end(t, i)
        out.append((key, ks, i, ve))
        i = ve


def _descend(t, path):
    i = t.index("{")
    for key in path:
        members, _ = _members(t, i)
        hit = [m for m in members if m[0] == key]
        if len(hit) != 1:
            raise KeyError(f"{key} of {path}")
        i = hit[0][2]
    return i


def _indent_of(t, i):
    line = t.rfind("\n", 0, i) + 1
    return t[line:i] if t[line:i].strip() == "" else t[line:line + len(t[line:i]) - len(t[line:i].lstrip())]


def _dump_rep(rep, pad, unit):
    """One representation object: one member per line, one shape per line."""
    one = lambda v: json.dumps(v, ensure_ascii=False)
    lines = ["{"]
    keys = list(rep.keys())
    for n, key in enumerate(keys):
        comma = "," if n < len(keys) - 1 else ""
        value = rep[key]
        if key == "geometry":
            lines.append(f"{pad}{unit}{one(key)}: {{")
            for m, view in enumerate(VIEWS):
                lines.append(f"{pad}{unit * 2}{one(view)}: [")
                shapes = value[view]
                for k, shape in enumerate(shapes):
                    lines.append(f"{pad}{unit * 3}{one(shape)}{',' if k < len(shapes) - 1 else ''}")
                lines.append(f"{pad}{unit * 2}]{',' if m < 2 else ''}")
            lines.append(f"{pad}{unit}}}{comma}")
        elif key == "decisions":
            lines.append(f"{pad}{unit}{one(key)}: {{")
            names = list(value.keys())
            for k, name in enumerate(names):
                lines.append(f"{pad}{unit * 2}{one(name)}: {one(value[name])}{',' if k < len(names) - 1 else ''}")
            lines.append(f"{pad}{unit}}}{comma}")
        else:
            lines.append(f"{pad}{unit}{one(key)}: {one(value)}{comma}")
    lines.append(f"{pad}}}")
    return "\n".join(lines)


def _unit(t, pad_at):
    """The indentation step of the file near an index: the difference between the indent of a member and of its parent."""
    line_start = t.rfind("\n", 0, pad_at) + 1
    here = len(t[line_start:pad_at]) - len(t[line_start:pad_at].lstrip(" "))
    nxt = t.index("\n", pad_at) + 1
    there = len(t[nxt:]) - len(t[nxt:].lstrip(" "))
    return " " * max(1, there - here)


def _same_but(before, after, path):
    a, b = json.loads(before), json.loads(after)
    x, y = a, b
    for key in path[:-1]:
        x, y = x[key], y[key]
    x = dict(x)
    y = dict(y)
    x.pop(path[-1], None)
    new = y.pop(path[-1])
    if list(x.keys()) != [k for k in y.keys()]:
        raise AssertionError("member order changed")
    probe_a, probe_b = json.loads(before), json.loads(after)
    pa, pb = probe_a, probe_b
    for key in path[:-1]:
        pa, pb = pa[key], pb[key]
    pa.pop(path[-1], None)
    pb.pop(path[-1], None)
    if probe_a != probe_b:
        raise AssertionError("something else than the one object changed")
    return new


def write_realistic(cat, slug, rep):
    """Replaces the text of `asset.representations["500"]` (unavailable, or an earlier drawing of this batch) by `rep`."""
    path = asset_path(cat, slug)
    t = read(path)
    reps = _descend(t, ["asset", "representations"])
    members, _ = _members(t, reps)
    key, ks, vs, ve = [m for m in members if m[0] == "500"][0]
    old = json.loads(t[vs:ve])
    if not (old.get("status") == "unavailable" or (old.get("status") == "authored" and old.get("denominator") == 500)):
        raise AssertionError("unexpected 1:500 object")
    pad = _indent_of(t, ks)
    out = t[:vs] + _dump_rep(rep, pad, _unit(t, ks)) + t[ve:]
    _same_but(t, out, ["asset", "representations", "500"])
    if read(path) != t:
        raise AssertionError("file changed while writing")
    with open(path, "w", encoding="utf8") as file:
        file.write(out)


def write_styled(cat, slug, style, rep):
    """Inserts (or replaces, on a second run) the text of `rendition.representations["500"]`."""
    path = style_path(cat, slug, style)
    t = read(path)
    reps = _descend(t, ["rendition", "representations"])
    members, close = _members(t, reps)
    hit = [m for m in members if m[0] == "500"]
    last = members[-1]
    pad = _indent_of(t, last[1])
    unit = _unit(t, last[1])
    body = _dump_rep(rep, pad, unit)
    if hit:
        out = t[:hit[0][2]] + body + t[hit[0][3]:]
    else:
        if last[0] != "200":
            raise AssertionError(f"last drawn scale is {last[0]}")
        out = t[:last[3]] + ",\n" + pad + '"500": ' + body + t[last[3]:]
    _same_but(t, out, ["rendition", "representations", "500"])
    if read(path) != t:
        raise AssertionError("file changed while writing")
    with open(path, "w", encoding="utf8") as file:
        file.write(out)


# ---------------------------------------------------------------- the rig at rest

def rest_origins(asset):
    """World rest origin (ahead, up, left) and rest angle of every bone."""
    bones = {b["id"]: b for b in asset["rig"]["bones"]}
    done = {}

    def of(i):
        if i in done:
            return done[i]
        b = bones[i]
        if b["parent"] is None:
            done[i] = ((b.get("x", 0), b.get("y", 0), b.get("z", 0)), b.get("angleDeg", 0))
        else:
            (px, py, pz), pa = of(b["parent"])
            c, s = math.cos(math.radians(pa)), math.sin(math.radians(pa))
            done[i] = ((px + c * b.get("x", 0) - s * b.get("y", 0), py + s * b.get("x", 0) + c * b.get("y", 0), pz + b.get("z", 0)), pa + b.get("angleDeg", 0))
        return done[i]

    for i in bones:
        of(i)
    return done


# ---------------------------------------------------------------- twins

def n(x, digits=5):
    v = round(float(x), digits)
    return 0.0 if v == 0 else v


GEO = ("id", "role", "tone", "swatch", "material", "texture", "z", "penMm", "filled", "region", "regions")


def geo(x):
    return {k: v for k, v in x.items() if k not in GEO}


def _moved(solid, at):
    t = (solid.get("transform") or {}).get("translation") or [0, 0, 0]
    return [n(at[0] + t[0]), n(at[1] + t[1]), n(at[2] + t[2])]


def twin_geometry(solid):
    """The drawing geometry of one styled solid, as the roll-out boards wrote it: loft, hose and ball are a loft of sections, a plate is its profile with an extruded placement, a turned body its profile with a revolved placement."""
    kind = solid["kind"]
    tr = solid.get("transform") or {}
    if tr.get("rotation") or tr.get("scale") or solid.get("repeat"):
        raise NotImplementedError(f"{solid['id']}: rotated, scaled or repeated {kind}")
    if kind == "loft":
        out = {"kind": "loft", "sections": [{**s, "at": _moved(solid, s["at"])} for s in solid["sections"]]}
        if "weights" in solid:
            out["weights"] = solid["weights"]
        return out
    if kind == "capsule":
        p0, p1 = _moved(solid, solid["p0"]), _moved(solid, solid["p1"])
        d = [p1[i] - p0[i] for i in range(3)]
        length = math.sqrt(sum(c * c for c in d)) or 1.0
        u = [c / length for c in d]
        r0, r1 = solid["r0"], solid["r1"]
        rows = ((p0, -0.85 * r0, 0.5 * r0), (p0, -0.5 * r0, 0.85 * r0), (p0, 0, r0), (p1, 0, r1), (p1, 0.5 * r1, 0.85 * r1), (p1, 0.85 * r1, 0.5 * r1))
        ls = solid.get("lateralScale", 1)
        return {"kind": "loft", "sections": [{"at": [n(p[i] + u[i] * a, 4) for i in range(3)], "rx": n(r, 4), "ry": n(r * ls, 4)} for p, a, r in rows]}
    if kind == "ellipsoid":
        a, b, c = solid["radii"]
        centre = _moved(solid, [0, 0, 0])
        rows = []
        for deg in (-78.5, -60.5, -42, -21, 0, 21, 42, 60.5, 78.5):
            sn, cs = math.sin(math.radians(deg)), math.cos(math.radians(deg))
            rows.append({"at": [n(centre[0], 4), n(centre[1] + b * sn, 4), n(centre[2], 4)], "rx": n(a * cs, 4), "ry": n(c * cs, 4), "rotation": [-0.707107, 0.0, 0.0, -0.707107]})
        return {"kind": "loft", "sections": rows}
    if kind == "extrude":
        if solid.get("holes") or solid.get("taperTo") or tr.get("translation"):
            raise NotImplementedError(f"{solid['id']}: extrude with holes, taper or translation")
        plane = solid["plane"]
        if plane == "xy":
            return {"kind": "poly", "points": [list(p) for p in solid["profile"]], "closed": True, "solid": {"kind": "extruded", "sweep": "w", "z0": solid["from"], "z1": solid["to"]}}
        if plane == "zx":
            return {"kind": "poly", "points": [[p[1], p[0]] for p in reversed(solid["profile"])], "closed": True, "solid": {"kind": "extruded", "sweep": "v", "z0": solid["from"], "z1": solid["to"]}}
        if plane == "yz":
            return {"kind": "poly", "points": [list(p) for p in solid["profile"]], "closed": True, "solid": {"kind": "extruded", "sweep": "u", "z0": solid["from"], "z1": solid["to"]}}
    if kind == "revolve":
        axis = {(1, 0, 0): "u", (0, 1, 0): "v", (0, 0, 1): "w"}.get(tuple(solid["axis"]))
        if axis is None or tuple(solid["origin"]) != (0, 0, 0) or solid.get("sweepRad") or solid.get("lateralScale"):
            raise NotImplementedError(f"{solid['id']}: revolve off the bone axis")
        return {"kind": "poly", "points": [list(p) for p in solid["profile"]], "closed": True, "solid": {"kind": "revolved", "axisBone": solid["bone"], "axis": axis, "axisX": 0, "mirror": True}}
    raise NotImplementedError(f"{solid['id']}: {kind}")


def close(a, b, tol=2e-4):
    if isinstance(a, dict) and isinstance(b, dict):
        return a.keys() == b.keys() and all(close(a[k], b[k], tol) for k in a)
    if isinstance(a, (list, tuple)) and isinstance(b, (list, tuple)):
        return len(a) == len(b) and all(close(x, y, tol) for x, y in zip(a, b))
    if isinstance(a, (int, float)) and isinstance(b, (int, float)) and not isinstance(a, bool):
        return abs(a - b) <= tol
    return a == b


def reach(geometry, origin, angle):
    """World box (min, max per axis ahead, up, left) of a twin geometry on a bone at rest; enough for the depth order of a view."""
    c, s = math.cos(math.radians(angle)), math.sin(math.radians(angle))
    pts = []
    if geometry["kind"] == "loft":
        for sec in geometry["sections"]:
            r = max(sec["rx"], sec["ry"])
            for du in (-r, r):
                for dv in (-r, r):
                    for dw in (-r, r):
                        pts.append((sec["at"][0] + du, sec["at"][1] + dv, sec["at"][2] + dw))
    else:
        sol = geometry["solid"]
        for p in geometry["points"]:
            if sol["kind"] == "revolved":
                r = abs(p[1])
                if sol["axis"] == "u":
                    pts += [(p[0], -r, -r), (p[0], r, r)]
                elif sol["axis"] == "v":
                    pts += [(-r, p[0], -r), (r, p[0], r)]
                else:
                    pts += [(-r, -r, p[0]), (r, r, p[0])]
            elif sol["sweep"] == "w":
                pts += [(p[0], p[1], sol["z0"] - origin[2]), (p[0], p[1], sol["z1"] - origin[2])]
            elif sol["sweep"] == "v":
                pts += [(p[0], sol["z0"], p[1]), (p[0], sol["z1"], p[1])]
            else:
                pts += [(sol["z0"], p[0], p[1]), (sol["z1"], p[0], p[1])]
    world = [(origin[0] + c * u - s * v, origin[1] + s * u + c * v, origin[2] + w) for u, v, w in pts]
    return [min(p[i] for p in world) for i in range(3)], [max(p[i] for p in world) for i in range(3)]


class Sheet:
    """One styled 1:500 drawing of one asset: the parts of the styled 1:500 body in the paint order the script states."""

    def __init__(self, cat, slug, style):
        self.cat, self.slug, self.style = cat, slug, style
        self.asset = json.loads(read(asset_path(cat, slug)))["asset"]
        self.rendition = json.loads(read(style_path(cat, slug, style)))["rendition"]
        self.body = {s["id"]: s for s in self.rendition["volumes"]["500"]["body"]}
        self.finer_body = {s["id"]: s for s in self.rendition["volumes"]["200"]["body"]}
        self.finer = {view: {s["id"]: s for s in self.rendition["representations"]["200"]["geometry"][view]} for view in VIEWS}
        self.rest = rest_origins(self.asset)
        self.views = {view: [] for view in VIEWS}
        self.used = set()

    def same_as_finer(self, ids):
        return all(i in self.finer_body and geo(self.body[i]) == geo(self.finer_body[i]) for i in ids)

    def part(self, id, z, pen=None, of=None, role=None, geometry=None):
        """Draws the part `id` of the 1:500 body in the three views. `z` is the paint order per view (elevation, front, plan). `of` names the solids a turned shape of the finer scale stands for (default: the solid of the same id)."""
        solids = [self.body[i] for i in (of or [id])]
        self.used.update(s["id"] for s in solids)
        first = solids[0]
        if geometry is None:
            if id in self.finer["elevation"] and self.same_as_finer([s["id"] for s in solids]):
                geometry = geo({k: v for k, v in self.finer["elevation"][id].items() if k != "bone"})
            else:
                geometry = twin_geometry(first)
        for view, order in zip(VIEWS, z):
            shape = {"id": id, "bone": first["bone"], "role": role or first["role"], "z": order, "filled": True, "tone": first["tone"], "swatch": first["swatch"]}
            if pen is not None:
                shape["penMm"] = pen
            shape.update(json.loads(json.dumps(geometry)))
            self.views[view].append(shape)

    def depth(self, id, of=None, geometry=None):
        """(elevation, front, plan) nearest world coordinate of a part at rest: -left, ahead, up."""
        first = self.body[(of or [id])[0]]
        if geometry is None:
            geometry = geo({k: v for k, v in self.finer["elevation"][id].items() if k != "bone"}) if id in self.finer["elevation"] and self.same_as_finer(of or [id]) else twin_geometry(first)
        origin, angle = self.rest[first["bone"]]
        lo, hi = reach(geometry, origin, angle)
        return -lo[2], hi[0], hi[1]

    def ground(self, bone, paths, swatch="shadow-blue", tone=0.8):
        for view in VIEWS:
            self.views[view].insert(0, {"id": "ground-pool", "bone": bone, "role": "ground", "groundProjection": True, "z": 0, "filled": True, "tone": tone, "swatch": swatch, "kind": "path", "d": paths[view]})

    def write(self, decisions):
        missing = [i for i in self.body if i not in self.used]
        if missing:
            raise AssertionError(f"{self.slug}/{self.style}: body parts not drawn and not stated as dropped: {missing}")
        rep = {"status": "authored", "denominator": 500, "validRange": dict(RANGE), "geometry": self.views, "decisions": decisions}
        write_styled(self.cat, self.slug, self.style, rep)
        return {view: len(self.views[view]) for view in VIEWS}

    def drop(self, *ids):
        """States that parts of the body are not drawn at 1:500 (hidden inside another part or below the smallest drawn feature)."""
        self.used.update(ids)


# ---------------------------------------------------------------- the realistic sheet

class Real:
    """The realistic 1:500 drawing of one asset. Every mass is typed by hand in the asset's script, either as its extent in model metres at rest (ahead x0..x1, up y0..y1, left z0..z1; `box` writes the rectangle each view sees and ranks it by its nearest face, like the finer scales do: 5 + nearness) or as one shape of one view (`shape`)."""

    def __init__(self, cat, slug, pens, hatches=()):
        self.cat, self.slug, self.pens, self.hatches = cat, slug, pens, list(hatches)
        self.asset = json.loads(read(asset_path(cat, slug)))["asset"]
        self.rest = rest_origins(self.asset)
        self.views = {view: [] for view in VIEWS}

    def local(self, bone, x0, x1, y0, y1):
        (ox, oy, _), angle = self.rest[bone]
        turn = round(angle) % 360
        if turn == 0:
            return n(x0 - ox), n(y0 - oy), n(x1 - x0), n(y1 - y0)
        if turn == 90:
            return n(y0 - oy), n(-(x1 - ox)), n(y1 - y0), n(x1 - x0)
        raise NotImplementedError(f"bone {bone} rests at {angle}")

    def head(self, id, bone, z, tone, material, region, role="body", pen=None, filled=True):
        shape = {"id": id, "bone": bone, "role": role, "z": n(z, 3), "filled": filled, "tone": tone}
        if isinstance(region, (list, tuple)):
            shape["regions"] = list(region)
        elif region is not None:
            shape["region"] = region
        if material is not None:
            shape["material"] = material
        if pen is not None:
            shape["penMm"] = pen
        return shape

    def box(self, id, bone, ext, tone, material, region, views="efp", pen=None, role="body"):
        x0, x1, y0, y1, z0, z1 = ext
        if "e" in views:
            u, v, w, h = self.local(bone, x0, x1, y0, y1)
            self.views["elevation"].append({**self.head(id, bone, 5 - z0, tone, material, region, role, pen), "kind": "rect", "x": u, "y": v, "w": w, "h": h})
        if "f" in views:
            self.views["front"].append({**self.head(id, bone, 5 + x1, tone, material, region, role, pen), "kind": "rect", "x": n(z0), "y": n(y0), "w": n(z1 - z0), "h": n(y1 - y0)})
        if "p" in views:
            self.views["plan"].append({**self.head(id, bone, 5 + y1, tone, material, region, role, pen), "kind": "rect", "x": n(x0), "y": n(z0), "w": n(x1 - x0), "h": n(z1 - z0)})

    def shape(self, view, id, bone, z, tone, material, region, geometry, role="body", pen=None, filled=True):
        self.views[view].append({**self.head(id, bone, z, tone, material, region, role, pen, filled), **geometry})

    def write(self, decisions):
        rep = {"status": "authored", "denominator": 500, "validRange": dict(RANGE), "pens": self.pens, "hatches": self.hatches, "geometry": self.views, "decisions": decisions}
        write_realistic(self.cat, self.slug, rep)
        return {view: len(self.views[view]) for view in VIEWS}


def decisions(**kw):
    """The eight decisions of a realistic drawing, each (en, de)."""
    keys = ("silhouette", "retained", "merged", "omitted", "thinElements", "hatching", "styles", "overlays")
    assert set(kw) == set(keys), set(keys) ^ set(kw)
    return {k: text(*kw[k]) for k in keys}


def styled_decisions(essence, proportions, simplified, omitted):
    return {"essence": text(*essence), "proportions": text(*proportions), "simplified": text(*simplified), "omitted": text(*omitted)}


def follow(cat, slug, style, pen=None, of=None, geometry=None, after=None, drop=()):
    """Draws the styled 1:500 body of one rendition in the hand of its 1:200 drawing and writes it.

    Every part of the 1:500 body is drawn in the three views, in the order and on the layer (`z`) the 1:200 drawing of the same
    rendition gives the part of the same id; its tone and swatch are those of the 1:500 part. A part the modeller left unchanged
    keeps its 1:200 outline, a part the modeller rebuilt for 1:500 is drawn as the twin of the rebuilt solid. The script states:
    `pen` (the `penMm` of every shape, by the convention of the style), `of` (a turned shape that stands for several stacked
    solids), `geometry` (an outline typed by hand), `after` (a part the 1:200 drawing does not have: the sibling whose layer it
    shares) and `drop` (parts not drawn). The ground stroke of the 1:200 drawing stays.
    """
    of, geometry, after = of or {}, geometry or {}, after or {}
    sheet = Sheet(cat, slug, style)
    stood_for = {i for ids in of.values() for i in ids}
    sheet.drop(*drop)
    for view in VIEWS:
        out = []
        for old in sheet.rendition["representations"]["200"]["geometry"][view]:
            i = old["id"]
            if old["role"] == "ground":
                out.append(json.loads(json.dumps(old)))
                continue
            wanted = [i] + [new for new, sibling in after.items() if sibling == i]
            for j in wanted:
                if j not in sheet.body or j in drop or (j in stood_for and j not in of):
                    continue
                ids = of.get(j, [j])
                solid = sheet.body[ids[0]]
                sheet.used.update(ids)
                if j in geometry:
                    g = geometry[j]
                elif j == i and sheet.same_as_finer(ids):
                    g = geo({k: v for k, v in old.items() if k not in ("bone", "groundProjection")})
                else:
                    g = twin_geometry(solid)
                shape = {"id": j, "bone": solid["bone"], "role": solid["role"], "z": old["z"], "filled": True, "tone": solid["tone"], "swatch": solid["swatch"]}
                if pen is not None:
                    shape["penMm"] = pen
                shape.update(json.loads(json.dumps(g)))
                out.append(shape)
        sheet.views[view] = out
    return sheet.write(sheet.rendition["volumes"]["500"]["decisions"])
