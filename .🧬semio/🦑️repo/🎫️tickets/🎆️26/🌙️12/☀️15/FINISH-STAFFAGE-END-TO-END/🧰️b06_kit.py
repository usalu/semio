"""🧰️ Batch b06 kit: surgical text edits of one representation object and the styled sheet of a rendition.

Nothing here invents geometry. `put_real` replaces the text of `asset.representations[k]` of an asset file with the hand-typed drawing of its
per-asset script `🧰️<slug>.py`; `put_style` inserts `rendition.representations[k]`. `style_rep` lays the hand-typed 1:500 part list of a
rendition (the parts its style artist typed for that scale, stored as `volumes[k].body`) on the drawing sheet exactly as the kit of that style
wrote its finer scales (one typed part stands in the drawing and in the body): the frame change and serialisation only, verified by reproducing
the existing 1:200 drawing of the same rendition from its 1:200 parts (`verify`).
"""
import json, math, os, re, sys, importlib.util
HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "../../../../../../.."))
S = os.path.join(ROOT, "🎓️teaching/🏛️architecture/🧍️staffage")
CATS = {"used-insulated-copper-coils": "🧱️components", "used-panel-radiator-pallet": "🧱️components", "used-towel-radiator": "🧱️components", "used-wall-hung-gas-boiler": "🧱️components", "used-baby-cot": "🛋️furniture", "used-bedside-table": "🛋️furniture", "used-high-chair": "🛋️furniture", "cooking-pot": "🪑️objects"}
STYLES = ["goofy", "aquarell", "manga", "futuristic", "retro"]
_spec = importlib.util.spec_from_file_location("b06_sheet", os.path.join(HERE, "🧰️b06_sheet.py")); sheet = importlib.util.module_from_spec(_spec); _spec.loader.exec_module(sheet)

def path(slug, style=None):
    base = f"{S}/🗂️catalog/{CATS[slug]}/{slug}/"
    return base + "🔣️.json" if style is None else base + f"🎭️styles/{style}/🔣️.json"

def text(en, de): return {"en": en, "de": de}

# ---------- text surgery ----------
def _ws(t, i):
    while t[i] in " \t\r\n": i += 1
    return i
def _string(t, i):
    j = i + 1
    while t[j] != '"': j += 2 if t[j] == "\\" else 1
    return j + 1
def _value(t, i, want, here, found):
    i = _ws(t, i); start = i
    if t[i] == "{":
        i = _ws(t, i + 1)
        while t[i] != "}":
            k0 = i; i = _string(t, i); key = json.loads(t[k0:i]); i = _ws(t, i); assert t[i] == ":"; i = _value(t, i + 1, want, here + (key,), found); i = _ws(t, i)
            if t[i] == ",": i = _ws(t, i + 1)
        i += 1
    elif t[i] == "[":
        i = _ws(t, i + 1); n = 0
        while t[i] != "]":
            i = _value(t, i, want, here + (n,), found); n += 1; i = _ws(t, i)
            if t[i] == ",": i = _ws(t, i + 1)
        i += 1
    elif t[i] == '"': i = _string(t, i)
    else:
        while t[i] not in ",}] \t\r\n": i += 1
    if here == want: found.append((start, i))
    return i
def span(t, keys):
    found = []; _value(t, 0, tuple(keys), (), found)
    if len(found) != 1: raise SystemExit(f"span {keys}: {len(found)} matches")
    return found[0]

def _row(o): return json.dumps(o, ensure_ascii=False)
def fmt(rep, ind):
    """One representation object in the hand-kept layout of the catalog: fields on lines, one shape per line."""
    a, b, c, d = ind, ind + "  ", ind + "    ", ind + "      "
    out = ["{"]
    keys = list(rep)
    for n, k in enumerate(keys):
        v = rep[k]; end = "," if n < len(keys) - 1 else ""
        if k == "geometry":
            views = []
            for view in ("elevation", "front", "plan"):
                rows = (",\n").join(d + _row(s) for s in v[view])
                views.append(f'{c}"{view}": [\n{rows}\n{c}]' if v[view] else f'{c}"{view}": []')
            out.append(f'{b}"geometry": {{\n' + ",\n".join(views) + f"\n{b}}}{end}")
        elif k == "decisions":
            rows = ",\n".join(f"{c}{json.dumps(kk)}: {_row(vv)}" for kk, vv in v.items())
            out.append(f'{b}"decisions": {{\n{rows}\n{b}}}{end}')
        else: out.append(f"{b}{json.dumps(k)}: {_row(v)}{end}")
    out.append(a + "}")
    return "\n".join(out)

def _write(file, old, new, changed):
    before, after = json.loads(old), json.loads(new)
    def strip(doc):
        node = doc
        for key in changed[:-1]: node = node[key]
        node.pop(changed[-1], None); return doc
    if strip(before) != strip(after): raise SystemExit("surgery changed more than " + "/".join(changed))
    if open(file, encoding="utf8").read() != old: raise SystemExit("file changed while editing: " + file)
    with open(file, "w", encoding="utf8") as f: f.write(new)

def put_real(slug, k, rep):
    file = path(slug); t = open(file, encoding="utf8").read()
    s, e = span(t, ("asset", "representations", str(k)))
    line = t.rfind("\n", 0, s) + 1; ind = re.match(r"[ \t]*", t[line:s]).group(0)
    new = t[:s] + fmt(rep, ind) + t[e:]
    _write(file, t, new, ("asset", "representations", str(k)))
    print(f"realistic {slug} 1:{k}: " + ", ".join(f"{v} {len(rep['geometry'][v])}" for v in ("elevation", "front", "plan")))

def put_style(slug, style, k, rep):
    file = path(slug, style); t = open(file, encoding="utf8").read()
    doc = json.loads(t)
    if str(k) in doc["rendition"]["representations"]:
        s, e = span(t, ("rendition", "representations", str(k)))
        new = t[:s] + fmt(rep, "      ") + t[e:]
    else:
        s, e = span(t, ("rendition", "representations"))
        close = e - 1; last = close
        while t[last - 1] in " \t\r\n": last -= 1
        new = t[:last] + f',\n      "{k}": ' + fmt(rep, "      ") + t[last:]
    _write(file, t, new, ("rendition", "representations", str(k)))
    print(f"{style} {slug} 1:{k}: " + ", ".join(f"{v} {len(rep['geometry'][v])}" for v in ("elevation", "front", "plan")))

# ---------- rig ----------
def asset(slug): return json.load(open(path(slug), encoding="utf8"))["asset"]
def lateral(a):
    """The rest lateral offset (world z) of every bone: the sum of the `z` of its chain."""
    bones = {b["id"]: b for b in a["rig"]["bones"]}
    def z(id): b = bones[id]; return b.get("z", 0) + (z(b["parent"]) if b["parent"] else 0)
    return {id: z(id) for id in bones}

# ---------- styled sheet ----------
def _sibling(id, ids):
    best = max(ids, key=lambda other: (len(os.path.commonprefix([id, other])), -abs(len(other) - len(id))))
    return best
def style_rep(slug, style, k=500, pen=None, valid=None, drop=(), ground=None, finer="200", sections_like=True, role=None):
    a = asset(slug); lat = lateral(a)
    r = json.load(open(path(slug, style), encoding="utf8"))["rendition"]
    body = [s for s in r["volumes"][str(k)]["body"] if s["id"] not in drop]
    ref = r["representations"][finer]["geometry"]
    geometry = {}
    for view in ("elevation", "front", "plan"):
        byid = {s["id"]: s for s in ref[view]}
        rows = []
        for s in body:
            like = byid.get(s["id"]) or byid[_sibling(s["id"], [i for i in byid if byid[i]["bone"] == s["bone"] and byid[i].get("role") != "ground"] or list(byid))]
            if style == "retro" and s["kind"] == "ellipsoid":
                g = sheet.ellipsoid_retro(s, 5, n=len(like["sections"]) if like.get("kind") == "loft" and s["id"] in byid else 8)
            else: g = sheet.geometry(s, {"aquarell": 4, "retro": 5, "manga": 5}.get(style, 6), style=style)
            if style == "manga" and g["kind"] == "loft":
                for c in g["sections"]: c.setdefault("rotation", [0.0, 0.0, 0.0, 1.0])
            if g.get("solid", {}).get("kind") == "extruded" and g["solid"]["sweep"] == "w":
                g["solid"]["z0"] = round(g["solid"]["z0"] + lat[s["bone"]], 6); g["solid"]["z1"] = round(g["solid"]["z1"] + lat[s["bone"]], 6)
            g = {key: v for key, v in g.items() if not key.startswith("_")}
            shape = {"id": s["id"], "bone": s["bone"], "role": role or s["role"], "z": like["z"], "filled": True, "tone": s["tone"], "swatch": s["swatch"]}
            if pen is not None: shape["penMm"] = pen
            if "weights" in s: g["weights"] = s["weights"]
            shape.update(g)
            order = [key for key in like if key in shape] + [key for key in shape if key not in like]
            rows.append({key: shape[key] for key in order})
        if ground is None and style == "aquarell": rows += [dict(x) for x in ref[view] if x["id"] not in {b["id"] for b in r["volumes"][finer]["body"]}]
        elif ground: rows += [dict(x) for x in ground.get(view) or [x for x in ref[view] if x["role"] == "ground"]]
        geometry[view] = rows
    real = a["representations"][str(k)]
    return {"status": "authored", "denominator": k, "validRange": valid or real["validRange"], "geometry": geometry, "decisions": r["volumes"][str(k)]["decisions"]}

def verify(slug, style, k="200"):
    """Lay the finer parts on the sheet and compare with the finer drawing of the file: the largest number difference and the shapes that differ."""
    r = json.load(open(path(slug, style), encoding="utf8"))["rendition"]
    have = r["representations"][k]["geometry"]
    pens = {s.get("penMm") for s in have["elevation"]}
    ground = {v: [s for s in have[v] if s["id"] not in {b["id"] for b in r["volumes"][k]["body"]}] for v in have}
    made = style_rep(slug, style, int(k), pen=pens.pop() if len(pens) == 1 else None, valid=r["representations"][k]["validRange"], ground=ground, finer=k)["geometry"]
    worst = 0; bad = []
    for v in have:
        m = {s["id"]: s for s in made[v]}
        for s in have[v]:
            o = m.get(s["id"])
            if o is None: bad.append((v, s["id"], "missing")); continue
            fa, fb = sheet.flat({x: y for x, y in s.items() if x not in ("id",)}), sheet.flat({x: y for x, y in o.items() if x not in ("id",)})
            if len(fa) != len(fb) or set(s) != set(o): bad.append((v, s["id"], "shape", sorted(set(s) ^ set(o)))); continue
            d = max((min(abs(p - q), abs(p + q)) for p, q in zip(fa, fb)), default=0); worst = max(worst, d)
            if d > 1.1e-3: bad.append((v, s["id"], round(d, 5)))
        if len(made[v]) != len(have[v]): bad.append((v, "count", len(made[v]), len(have[v])))
    return worst, bad

# ---------- realistic drawing sheet: one typed part stands in the three views ----------
def frames(a):
    """Rest frame of every bone in the side plane: origin (x, y) and angle in degrees; lateral offset from `lateral`."""
    bones = {b["id"]: b for b in a["rig"]["bones"]}; out = {}
    def f(id):
        if id in out: return out[id]
        b = bones[id]
        if b["parent"] is None: px, py, pa = 0.0, 0.0, 0.0
        else: px, py, pa = f(b["parent"])
        c, s = math.cos(math.radians(pa)), math.sin(math.radians(pa))
        out[id] = (px + c * b["x"] - s * b["y"], py + s * b["x"] + c * b["y"], pa + b["angleDeg"]); return out[id]
    for id in bones: f(id)
    return out

class Sheet:
    """The drawing sheet of one asset at one scale. Every number of a part is typed in its per-asset script: the profile in the local frame of its bone
    (u along the bone, v its normal) and the lateral span in rest metres (left is +). The sheet only ranks the paint order by the nearest point of
    each part (side elevation: smallest lateral, front: largest x, plan: largest y) and writes the shapes."""
    def __init__(self, slug, k, pens):
        self.slug, self.k, self.pens = slug, k, pens
        self.a = asset(slug); self.f = frames(self.a); self.lat = lateral(self.a)
        self.views = {"elevation": [], "front": [], "plan": []}; self.n = 0
    def _world(self, bone, pts):
        ox, oy, ang = self.f[bone]; c, s = math.cos(math.radians(ang)), math.sin(math.radians(ang))
        return [(ox + c * u - s * v, oy + s * u + c * v) for u, v in pts]
    def _add(self, view, shape, depth):
        self.n += 1; shape["z"] = round(5 + depth + self.n * 0.00001, 5); self.views[view].append(shape)
    def _base(self, id, bone, tone, material, region, pen):
        s = {"id": id, "bone": bone, "role": "body", "z": 0, "filled": True, "tone": tone}
        if isinstance(region, (list, tuple)): s["regions"] = list(region)
        elif region: s["region"] = region
        s["material"] = material
        if pen: s["penMm"] = pen
        return s
    def part(self, id, bone, tone, material, region, profile, w0, w1, pen=None, views="efp", rings=None, holes=None, edge=None):
        """A prism: `profile` (u, v) points of the outline in the bone frame, swept laterally from `w0` to `w1`. `rings`: further separate outlines of the same
        part (islands), `holes`: openings through it. In the side elevation the part is one path; seen edge-on (front, plan) an opening does not show and
        every island is its own prism (`id`, `id-2`, ...), since one even-odd shape would cancel where their projections cross; `edge` is the one outline that stands for all islands edge-on."""
        pts = [[float(u), float(v)] for u, v in profile]
        islands = [pts] + [[[float(u), float(v)] for u, v in r] for r in (rings or [])]
        solid = {"kind": "extruded", "sweep": "w", "z0": w0, "z1": w1}
        if "e" in views:
            s = self._base(id, bone, tone, material, region, pen)
            if rings or holes: s.update({"kind": "path", "d": " ".join("M " + " L ".join(f"{u:g} {v:g}" for u, v in ring) + " Z" for ring in islands + [list(r) for r in (holes or [])])})
            else: s.update({"kind": "poly", "points": pts, "closed": True})
            self._add("elevation", s, -w0)
        for view, axis in (("front", 0), ("plan", 1)):
            if view[0] not in views: continue
            for n, ring in enumerate([[[float(u), float(v)] for u, v in edge]] if edge else islands):
                s = self._base(id if n == 0 else f"{id}-{n + 1}", bone, tone, material, region, pen); s.update({"kind": "poly", "points": [list(p) for p in ring], "closed": True, "solid": dict(solid)})
                self._add(view, s, max(p[axis] for p in self._world(bone, ring)))
    def box(self, id, bone, tone, material, region, u0, u1, v0, v1, w0, w1, pen=None, views="efp"):
        self.part(id, bone, tone, material, region, [(u0, v0), (u1, v0), (u1, v1), (u0, v1)], w0, w1, pen, views)
    def raw(self, view, id, bone, tone, material, region, geo, depth, pen=None):
        """A shape typed directly for one view (its own geometry keys in `geo`)."""
        s = self._base(id, bone, tone, material, region, pen); s.update(geo); self._add(view, s, depth)
    def rep(self, decisions, valid=(350, 1000)):
        for v in self.views: self.views[v].sort(key=lambda s: s["z"])
        return {"status": "authored", "denominator": self.k, "validRange": {"minDenominator": valid[0], "maxDenominator": valid[1]}, "pens": self.pens, "hatches": [], "geometry": self.views, "decisions": decisions}

def decisions(**kw):
    keys = ("silhouette", "retained", "merged", "omitted", "thinElements", "hatching", "styles", "overlays")
    return {key: text(*kw[key]) for key in keys}

def styles(slug, pens, only=None, **kw):
    """Lay the five styled sheets of the asset at 1:500. `pens`: style -> penMm of its shapes (None: the style states none)."""
    for style in STYLES:
        if only and style not in only: continue
        opts = dict(kw.get(style, {})); post = opts.pop("post", None)
        rep = style_rep(slug, style, 500, pen=pens.get(style), **opts)
        put_style(slug, style, 500, post(rep) if post else rep)

def run(slug, real, pens, **kw):
    """`python3 🧰️<slug>.py [real] [styles] [goofy,retro]`: writes the realistic drawing, the styled sheets or both (default)."""
    args = sys.argv[1:]; a = asset(slug)
    fine = a["representations"]["200"]
    if fine["status"] == "authored" and fine["validRange"]["maxDenominator"] != 350: raise SystemExit("1:200 range does not meet 350")
    if not args or "real" in args: put_real(slug, 500, real())
    only = [x for arg in args for x in arg.split(",") if x in STYLES]
    if not args or "styles" in args or only: styles(slug, pens, only or None, **kw)



# ---------- aquarell ground pool (the stamp of `garden.finish` of the aquarell kit, T2/🧰️aquarell) ----------
def _n(v): return round(v, 4) + 0.0
def _spline(points):
    """The closed brush spline of the aquarell board (`board.spline`): tangent along the chord of the neighbours, handles a third of the segment."""
    count = len(points); at = lambda i: points[i % count]
    def handle(i, sign, length):
        a, b = at(i - 1), at(i + 1); chord = math.hypot(b[0] - a[0], b[1] - a[1]) or 1.0
        return (at(i)[0] + sign * (b[0] - a[0]) / chord * length / 3, at(i)[1] + sign * (b[1] - a[1]) / chord * length / 3)
    d = f"M{_n(points[0][0])},{_n(points[0][1])}"
    for i in range(count):
        p1, p2 = at(i), at(i + 1); length = math.hypot(p2[0] - p1[0], p2[1] - p1[1]); c1, c2 = handle(i, 1, length), handle(i + 1, -1, length)
        d += f"C{_n(c1[0])},{_n(c1[1])} {_n(c2[0])},{_n(c2[1])} {_n(p2[0])},{_n(p2[1])}"
    return d + "Z"
def aquarell_pool(slug, root, x, z, rx, rz, h):
    """The side and front ground strokes of an aquarell rendition for the typed stamp (x, z, half length, half width, depth of the stroke)."""
    ox, oy, ang = frames(asset(slug))[root]; c, s = math.cos(math.radians(ang)), math.sin(math.radians(ang))
    def stroke(start, radius): return [(start - radius, 0), (start - radius * .38, h * .16), (start + radius * .52, 0), (start + radius, -h * .23), (start + radius * .16, -h), (start - radius * .7, -h * .69)]
    local = [((px - ox) * c + (py - oy) * s, -(px - ox) * s + (py - oy) * c) for px, py in stroke(x, rx)]
    make = lambda d: {"id": "ground-pool", "bone": root, "role": "ground", "groundProjection": True, "z": 0, "filled": True, "tone": 0.8, "swatch": "shadow-blue", "kind": "path", "d": d}
    return {"elevation": [make(_spline(local))], "front": [make(_spline(stroke(z, rz)))]}


def put_volume(slug, k, id, key, old, new):
    """Replace the numbers of one array `key` of the solid `id` inside `asset.volumes[k]` of the asset file (a change a validator demands), nothing else:
    `old` and `new` are the number lists; the layout of the file is kept."""
    file = path(slug, None); t = open(file, encoding="utf8").read()
    a, b = span(t, ["asset", "volumes", str(k)])
    piece = t[a:b]; at = [m.start() for m in re.finditer(r'"id":\s*"' + re.escape(id) + '"', piece)]
    if len(at) != 1: raise SystemExit(f"{slug}: {len(at)} solids {id}")
    m = re.compile(r'"' + key + r'":\s*\[([^\]]*)\]').search(piece, at[0])
    if m is None or "\"id\"" in piece[at[0] + 5:m.start()]: raise SystemExit(f"{slug}: no {key} in {id}")
    have = [float(x) for x in m.group(1).split(",")]
    if have == [float(x) for x in new]: print(f"volume {slug} 1:{k} {id}.{key}: already {new}"); return
    if have != [float(x) for x in old]: raise SystemExit(f"{slug}: {id}.{key} is {have}, not {old}")
    parts = re.split(r"(,)", m.group(1)); n = 0
    for j in range(0, len(parts), 2):
        parts[j] = re.sub(r"[-0-9.eE+]+", repr(new[n]) if not float(new[n]).is_integer() or "." in parts[j] else str(int(new[n])), parts[j], count=1); n += 1
    if open(file, encoding="utf8").read() != t: raise SystemExit("file changed meanwhile")
    open(file, "w", encoding="utf8").write(t[:a] + piece[:m.start(1)] + "".join(parts) + piece[m.end(1):] + t[b:]); print(f"volume {slug} 1:{k} {id}.{key}: {old} -> {new}")
