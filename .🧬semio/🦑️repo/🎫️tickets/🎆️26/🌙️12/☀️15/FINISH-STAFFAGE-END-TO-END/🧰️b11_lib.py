"""Batch b11 helpers (no geometry): rest frames, bounding boxes of solids and shapes for self-checks, surgical JSON text insertion."""
import json, math, os, re
ROOT = "/Users/ueli/Documents/semio"
CAT = ROOT + "/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🔌️appliances/"
STYLES = ["goofy", "aquarell", "manga", "futuristic", "retro"]

def asset_path(slug): return CAT + slug + "/🔣️.json"
def style_path(slug, style): return CAT + slug + "/🎭️styles/" + style + "/🔣️.json"
def load_asset(slug): return json.load(open(asset_path(slug)))["asset"]
def load_style(slug, style): return json.load(open(style_path(slug, style)))["rendition"]

def frames(asset):
    """Rest frames of a planar rig: id -> (ox, oy, oz, angleRad)."""
    bones = {b["id"]: b for b in asset["rig"]["bones"]}
    out = {}
    def f(i):
        if i in out: return out[i]
        b = bones[i]
        assert not b.get("abductionDeg") and not b.get("twistDeg"), i
        if b["parent"] is None:
            out[i] = (b["x"], b["y"], b.get("z", 0), math.radians(b["angleDeg"]))
        else:
            px, py, pz, pa = f(b["parent"])
            c, s = math.cos(pa), math.sin(pa)
            out[i] = (px + b["x"] * c - b["y"] * s, py + b["x"] * s + b["y"] * c, pz + b.get("z", 0), pa + math.radians(b["angleDeg"]))
        return out[i]
    for i in bones: f(i)
    return out

def to_world(fr, p):
    ox, oy, oz, a = fr
    c, s = math.cos(a), math.sin(a)
    return (ox + p[0] * c - p[1] * s, oy + p[0] * s + p[1] * c, oz + p[2])

def qrot(q, v):
    x, y, z, w = q
    vx, vy, vz = v
    tx, ty, tz = 2 * (y * vz - z * vy), 2 * (z * vx - x * vz), 2 * (x * vy - y * vx)
    return (vx + w * tx + (y * tz - z * ty), vy + w * ty + (z * tx - x * tz), vz + w * tz + (x * ty - y * tx))

def cross(a, b): return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])
def norm(a):
    l = math.sqrt(sum(x * x for x in a)) or 1
    return tuple(x / l for x in a)

def solid_points(s):
    k = s["kind"]; pts = []
    N = 24
    if k == "box":
        a, b, c = [x / 2 for x in s["size"]]
        pts = [(i * a, j * b, l * c) for i in (-1, 1) for j in (-1, 1) for l in (-1, 1)]
    elif k == "ellipsoid":
        a, b, c = s["radii"]
        for i in range(N):
            for j in range(N // 2 + 1):
                t, p = 2 * math.pi * i / N, math.pi * j / (N // 2)
                pts.append((a * math.sin(p) * math.cos(t), b * math.cos(p), c * math.sin(p) * math.sin(t)))
    elif k == "capsule":
        ls = s.get("lateralScale", 1)
        for p, r in ((s["p0"], s["r0"]), (s["p1"], s["r1"])):
            for d in ((1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)):
                pts.append((p[0] + d[0] * r, p[1] + d[1] * r, p[2] + d[2] * r * ls))
    elif k == "revolve":
        ax = norm(s.get("axis", [1, 0, 0])); o = s.get("origin", [0, 0, 0]); ls = s.get("lateralScale", 1)
        ref = (0, 0, 1) if abs(ax[2]) < 0.9 else (1, 0, 0)
        e1 = norm(cross(ax, ref)); e2 = cross(ax, e1)
        sweep = s.get("sweepRad", 2 * math.pi)
        for axial, radial in s["profile"]:
            for i in range(N + 1):
                t = sweep * i / N
                d = tuple(e1[j] * math.cos(t) + e2[j] * math.sin(t) for j in range(3))
                pts.append((o[0] + ax[0] * axial + d[0] * radial, o[1] + ax[1] * axial + d[1] * radial, o[2] + ax[2] * axial + d[2] * radial * ls))
    elif k == "extrude":
        pl = s["plane"]
        for a, b in s["profile"]:
            for t in (s["from"], s["to"]):
                pts.append({"xy": (a, b, t), "yz": (t, a, b), "zx": (b, t, a)}[pl])
    elif k == "loft":
        secs = s["sections"]
        for i, c in enumerate(secs):
            n = c.get("exponent", 2)
            if "rotation" in c:
                ex, ey = qrot(c["rotation"], (1, 0, 0)), qrot(c["rotation"], (0, 1, 0))
            else:
                a0 = secs[max(i - 1, 0)]["at"]; a1 = secs[min(i + 1, len(secs) - 1)]["at"]
                path = norm(tuple(a1[j] - a0[j] for j in range(3)))
                u = (1, 0, 0); d = sum(u[j] * path[j] for j in range(3))
                ex = tuple(u[j] - d * path[j] for j in range(3))
                ex = (0, 0, 1) if sum(x * x for x in ex) < 1e-9 else norm(ex)
                ey = cross(path, ex)
            for j in range(48):
                t = 2 * math.pi * j / 48
                ct, st = math.cos(t), math.sin(t)
                x = c["rx"] * math.copysign(abs(ct) ** (2 / n), ct); y = c["ry"] * math.copysign(abs(st) ** (2 / n), st)
                pts.append(tuple(c["at"][m] + ex[m] * x + ey[m] * y for m in range(3)))
    else:
        raise Exception("kind " + k)
    tr = s.get("transform")
    if tr:
        sc = tr.get("scale", [1, 1, 1]); sc = [sc] * 3 if isinstance(sc, (int, float)) else sc
        q = tr.get("rotation"); t = tr.get("translation", [0, 0, 0])
        o = []
        for p in pts:
            p = (p[0] * sc[0], p[1] * sc[1], p[2] * sc[2])
            if q: p = qrot(q, p)
            o.append((p[0] + t[0], p[1] + t[1], p[2] + t[2]))
        pts = o
    rp = s.get("repeat")
    if rp:
        allp = []
        for kk in range(rp["count"]):
            for p in pts:
                if "rotationRad" in rp:
                    ax = norm(rp.get("rotationAxis", [0, 1, 0])); og = rp.get("origin", [0, 0, 0]); ang = rp["rotationRad"] * kk
                    h = math.sin(ang / 2); q = (ax[0] * h, ax[1] * h, ax[2] * h, math.cos(ang / 2))
                    v = qrot(q, (p[0] - og[0], p[1] - og[1], p[2] - og[2])); p = (v[0] + og[0], v[1] + og[1], v[2] + og[2])
                tt = rp.get("translation", [0, 0, 0])
                allp.append((p[0] + tt[0] * kk, p[1] + tt[1] * kk, p[2] + tt[2] * kk))
        pts = allp
    return pts

def bb(points):
    return [(round(min(p[i] for p in points), 4), round(max(p[i] for p in points), 4)) for i in range(len(points[0]))]

def vol_report(asset, body, per_solid=True, label=""):
    fr = frames(asset); allp = []; bybone = {}
    lines = []
    for s in body:
        w = [to_world(fr[s["bone"]], p) for p in solid_points(s)]
        allp += w; bybone.setdefault(s["bone"], []).extend(w)
        if per_solid: lines.append("   %-20s %-12s %-18s X%s Y%s Z%s" % (s["id"], s["bone"], s.get("swatch", s.get("material")), *bb(w)))
    print("%s ALL X%s Y%s Z%s  (%d solids)" % (label, *bb(allp), len(body)))
    for b, w in bybone.items(): print("  bone %-12s X%s Y%s Z%s" % (b, *bb(w)))
    for l in lines: print(l)
    return bb(allp)

def shape_points(asset, sh, view):
    """World points (x ahead, y up, z left) a shape reaches; None for the axis a flat front/plan shape does not state."""
    fr = frames(asset)[sh["bone"]]
    k = sh["kind"]
    if k == "loft": return [to_world(fr, p) for p in solid_points(sh)]
    if k == "rect": prof = [(sh["x"], sh["y"]), (sh["x"] + sh["w"], sh["y"]), (sh["x"] + sh["w"], sh["y"] + sh["h"]), (sh["x"], sh["y"] + sh["h"])]
    elif k == "poly": prof = [tuple(p) for p in sh["points"]]
    elif k == "circle": prof = [(sh["cx"] + sh["r"] * math.cos(i * math.pi / 12), sh["cy"] + sh["r"] * math.sin(i * math.pi / 12)) for i in range(24)]
    elif k == "ellipse": prof = [(sh["cx"] + sh["rx"] * math.cos(i * math.pi / 12), sh["cy"] + sh["ry"] * math.sin(i * math.pi / 12)) for i in range(24)]
    elif k == "path":
        nums = [float(x) for x in re.findall(r"-?\d+\.?\d*(?:e-?\d+)?", sh["d"])]; prof = list(zip(nums[0::2], nums[1::2]))
    else: raise Exception("shape kind " + k)
    so = sh.get("solid")
    if so:
        if so["kind"] == "revolved":
            # a body of revolution about an axis of the bone frame: reach = largest radius of the profile
            ax = so["axis"]; ox = so.get("axisX", 0); oz = so.get("axisZ", 0); out = []
            for u, v in prof:
                if ax == "u": r = abs(v); out += [to_world(fr, (u, r, oz)), to_world(fr, (u, -r, oz)), to_world(fr, (u, 0, oz + r)), to_world(fr, (u, 0, oz - r))]
                elif ax == "v": r = abs(u - ox); out += [to_world(fr, (ox + r, v, oz)), to_world(fr, (ox - r, v, oz)), to_world(fr, (ox, v, oz + r)), to_world(fr, (ox, v, oz - r))]
                else: out += [to_world(fr, (u, v, oz))]
            return out
        assert so["kind"] == "extruded", so
        out = []
        if so["sweep"] == "w":
            for u, v in prof:
                for z in (so["z0"], so["z1"]):
                    x, y, _ = to_world(fr, (u, v, 0)); out.append((x, y, z))
        elif so["sweep"] == "v":
            for u, w in prof:
                for v in (so["z0"], so["z1"]):
                    out.append(to_world(fr, (u, v, w)))
        elif so["sweep"] == "u":
            for v, w in prof:
                for u in (so["z0"], so["z1"]):
                    out.append(to_world(fr, (u, v, w)))
        else: raise Exception("sweep")
        return out
    if view == "elevation": return [to_world(fr, (u, v, 0))[:2] + (None,) for u, v in prof]
    if view == "front": return [(None, y, z) for z, y in prof]
    return [(x, None, z) for x, z in prof]

def shapes_bbox(asset, shapes, view):
    pts = [p for sh in shapes if sh.get("role") != "ground" for p in shape_points(asset, sh, view)]
    out = []
    for i in range(3):
        v = [p[i] for p in pts if p[i] is not None]
        out.append((round(min(v), 4), round(max(v), 4)) if v else None)
    return out

def rep_report(asset, rep, label=""):
    for view in ("elevation", "front", "plan"):
        b = shapes_bbox(asset, rep["geometry"][view], view)
        print("%s %-9s n=%-2d X%s Y%s Z%s" % (label, view, len(rep["geometry"][view]), b[0], b[1], b[2]))

# ---------- text ----------
def _match(text, i):
    """Index after the JSON value that starts at text[i] ('{' or '[')."""
    depth = 0; ins = False; esc = False
    for j in range(i, len(text)):
        ch = text[j]
        if ins:
            if esc: esc = False
            elif ch == "\\": esc = True
            elif ch == '"': ins = False
        else:
            if ch == '"': ins = True
            elif ch in "{[": depth += 1
            elif ch in "}]":
                depth -= 1
                if depth == 0: return j + 1
    raise Exception("unbalanced")

def _find_key(text, key, start, end):
    """Position of the value of a direct member `key` of the object that starts at text[start] ('{')."""
    depth = 0; ins = False; esc = False; j = start; s0 = None
    while j < end:
        ch = text[j]
        if ins:
            if esc: esc = False
            elif ch == "\\": esc = True
            elif ch == '"':
                ins = False
                if depth == 1 and text[s0 + 1:j] == key:
                    m = re.match(r'\s*:\s*', text[j + 1:])
                    if m: return s0, j + 1 + m.end()
        else:
            if ch == '"': ins = True; s0 = j
            elif ch in "{[": depth += 1
            elif ch in "}]":
                depth -= 1
                if depth == 0: return None
        j += 1
    return None

def dumps_shape(o): return json.dumps(o, ensure_ascii=False)

def fmt_rep(rep, ind):
    """A representation as text: one shape per line."""
    p = " " * ind; q = p + " "; r = q + " "
    L = ["{"]
    keys = [k for k in rep if k not in ("geometry", "decisions")]
    for k in keys: L.append(q + json.dumps(k) + ": " + json.dumps(rep[k], ensure_ascii=False) + ",")
    L.append(q + '"geometry": {')
    views = list(rep["geometry"])
    for vi, v in enumerate(views):
        L.append(r + json.dumps(v) + ": [")
        g = rep["geometry"][v]
        for si, s in enumerate(g): L.append(r + " " + dumps_shape(s) + ("," if si < len(g) - 1 else ""))
        L.append(r + "]" + ("," if vi < len(views) - 1 else ""))
    L.append(q + "},")
    L.append(q + '"decisions": {')
    ks = list(rep["decisions"])
    for i, k in enumerate(ks): L.append(r + json.dumps(k) + ": " + json.dumps(rep["decisions"][k], ensure_ascii=False) + ("," if i < len(ks) - 1 else ""))
    L.append(q + "}")
    L.append(p + "}")
    return "\n".join(L)

def _put(path, root_key, k, rep):
    text = open(path, encoding="utf-8").read()
    before = json.loads(text)
    a = _find_key(text, root_key, 0, len(text)); assert a, root_key
    r = _find_key(text, "representations", a[1], len(text)); assert r
    rstart = r[1]; rend = _match(text, rstart)
    hit = _find_key(text, k, rstart, rend)
    if hit:
        ks, vs = hit; ve = _match(text, vs)
        line0 = text.rfind("\n", 0, ks) + 1; ind = ks - line0
        new = text[:vs] + fmt_rep(rep, ind) + text[ve:]
    else:
        # insert after the greatest smaller key
        prev = None
        for cand in ("50", "100", "200", "500"):
            if int(cand) < int(k):
                h = _find_key(text, cand, rstart, rend)
                if h: prev = h
        assert prev, "no finer scale"
        ks, vs = prev; ve = _match(text, vs)
        line0 = text.rfind("\n", 0, ks) + 1; ind = ks - line0
        new = text[:ve] + ",\n" + " " * ind + json.dumps(k) + ": " + fmt_rep(rep, ind) + text[ve:]
    after = json.loads(new)
    b2 = json.loads(json.dumps(before)); b2[root_key]["representations"][k] = json.loads(json.dumps(rep))
    assert json.dumps(after, sort_keys=True) == json.dumps(b2, sort_keys=True), "only the one representation may change"
    assert list(after[root_key]["representations"]) == sorted(after[root_key]["representations"], key=int)
    # re-read right before writing: the file must not have changed under us
    assert open(path, encoding="utf-8").read() == text, "file changed concurrently"
    open(path, "w", encoding="utf-8").write(new)
    print("wrote", os.path.relpath(path, CAT), k)

def put_real(slug, k, rep): _put(asset_path(slug), "asset", k, rep)
def put_style(slug, style, k, rep): _put(style_path(slug, style), "rendition", k, rep)

def T2(en, de): return {"en": en, "de": de}

# ---------- drawing primitives of the five hands (a slab or a prism stated by its rest box; every number is given by the asset script) ----------
def _r(x): return round(x, 4) + 0.0

def _local_dir(a, d):
    """World direction (x, y, z) in the frame of a bone at angle a."""
    c, s = math.cos(a), math.sin(a)
    return (d[0] * c + d[1] * s, -d[0] * s + d[1] * c, d[2])

def _local_pt(fr, p):
    ox, oy, oz, a = fr
    u, v, _ = _local_dir(a, (p[0] - ox, p[1] - oy, 0))
    return (u, v, p[2] - oz)

def _quat(ex, ey):
    ez = cross(ex, ey)
    m = [[ex[0], ey[0], ez[0]], [ex[1], ey[1], ez[1]], [ex[2], ey[2], ez[2]]]
    t = m[0][0] + m[1][1] + m[2][2]
    if t > 0:
        s = math.sqrt(t + 1) * 2; q = ((m[2][1] - m[1][2]) / s, (m[0][2] - m[2][0]) / s, (m[1][0] - m[0][1]) / s, s / 4)
    elif m[0][0] > m[1][1] and m[0][0] > m[2][2]:
        s = math.sqrt(1 + m[0][0] - m[1][1] - m[2][2]) * 2; q = (s / 4, (m[0][1] + m[1][0]) / s, (m[0][2] + m[2][0]) / s, (m[2][1] - m[1][2]) / s)
    elif m[1][1] > m[2][2]:
        s = math.sqrt(1 + m[1][1] - m[0][0] - m[2][2]) * 2; q = ((m[0][1] + m[1][0]) / s, s / 4, (m[1][2] + m[2][1]) / s, (m[0][2] - m[2][0]) / s)
    else:
        s = math.sqrt(1 + m[2][2] - m[0][0] - m[1][1]) * 2; q = ((m[0][2] + m[2][0]) / s, (m[1][2] + m[2][1]) / s, s / 4, (m[1][0] - m[0][1]) / s)
    return [round(x, 4) + 0.0 for x in q]

AXES = {"y": ((1, 0, 0), (0, 0, 1), 1, 0, 2), "x": ((0, 1, 0), (0, 0, 1), 0, 1, 2), "z": ((1, 0, 0), (0, 1, 0), 2, 0, 1)}

def slab(asset, bone, X, Y, Z, exponent, axis="y", stations=(0, 1), scales=None):
    """Loft sections (bone frame) of a slab that fills the rest box X, Y, Z (world metres), running along a world axis; `stations` 0..1 along it, `scales` the section scale at each."""
    fr = frames(asset)[bone]
    exw, eyw, pi, ai, bi = AXES[axis]
    box = (X, Y, Z)
    ex, ey = _local_dir(fr[3], exw), _local_dir(fr[3], eyw)
    q = _quat(ex, ey)
    mid = [(b[0] + b[1]) / 2 for b in box]
    rx, ry = (box[ai][1] - box[ai][0]) / 2, (box[bi][1] - box[bi][0]) / 2
    out = []
    for i, t in enumerate(stations):
        p = list(mid); p[pi] = box[pi][0] + t * (box[pi][1] - box[pi][0])
        k = scales[i] if scales else 1
        sec = {"at": [_r(x) for x in _local_pt(fr, p)], "rx": _r(rx * k), "ry": _r(ry * k)}
        if exponent is not None: sec["exponent"] = exponent
        sec["rotation"] = q
        out.append(sec)
    return out

def prism(asset, bone, X, Y, Z, chamfer=0, profile=None):
    """Elevation profile (bone frame) of a prism over the rest box X, Y, swept laterally over Z; `chamfer` cuts the four corners."""
    fr = frames(asset)[bone]
    (x0, x1), (y0, y1) = X, Y; c = chamfer
    ring = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)] if not c else [(x0, y0 + c), (x0 + c, y0), (x1 - c, y0), (x1, y0 + c), (x1, y1 - c), (x1 - c, y1), (x0 + c, y1), (x0, y1 - c)]
    if profile: ring = profile
    pts = [[_r(v) for v in _local_pt(fr, (x, y, 0))[:2]] for x, y in ring]
    return {"kind": "poly", "points": pts, "closed": True, "solid": {"kind": "extruded", "sweep": "w", "z0": _r(Z[0]), "z1": _r(Z[1])}}

def tone_table(slug, style):
    """The tone each swatch carries in the finer drawings of this rendition (its own hand), with the neighbouring washing machine as fallback."""
    t = {}
    for s in ("used-washing-machine", slug):
        r = load_style(s, style)
        for k in sorted(r["representations"], key=int, reverse=True):
            for sh in r["representations"][k]["geometry"]["elevation"]:
                if "swatch" in sh and sh.get("role") != "ground": t[sh["swatch"]] = sh["tone"]
    return t

def ranked(asset, shapes, biases):
    """Per view the shapes with `z` = paint rank by their nearest rest point (elevation: smallest lateral z, front: largest x, plan: largest y); a bias in metres lifts a surface part over its carrier."""
    out = {}
    for view, key in (("elevation", lambda p: -p[2]), ("front", lambda p: p[0]), ("plan", lambda p: p[1])):
        scored = []
        for i, sh in enumerate(shapes):
            pts = shape_points(asset, sh, view) if sh["kind"] == "loft" or "solid" in sh else None
            near = max(key(p) for p in pts) + biases.get(sh["id"], 0)
            scored.append((round(near, 4), i))
        order = sorted(scored)
        g = []
        for rank, (_, i) in enumerate(order):
            sh = dict(shapes[i]); head = {"id": sh.pop("id"), "bone": sh.pop("bone"), "role": sh.pop("role"), "z": rank + 1}
            head.update(sh); g.append(head)
        out[view] = g
    return out

HAND = {
    # style: how a part box becomes a shape in that hand at 1:500 / 1:200 (conventions read from the finished renditions of the category)
    "goofy": dict(kind="slab", exponent=7, stations=(0, 0.16, 0.84, 1), scales=(0.97, 1, 1, 0.97), pen={"500": 0.04, "200": 0.06}),
    "aquarell": dict(kind="slab", exponent=16, stations=(0, 1), scales=None, pen=None),
    "manga": dict(kind="slab", exponent=12, stations=(0, 1), scales=None, pen=None),
    "futuristic": dict(kind="prism", pen={"500": 0.08, "200": 0.09}),
    "retro": dict(kind="prism", pen={"500": 0.0018, "200": 0.0025}),
}

def styled_rep(asset, slug, style, k, valid, parts, decisions, ground=True):
    """parts: (id, bone, swatch, X, Y, Z[, opts]) with opts: axis, exponent, chamfer, bias, role, tone, stations, scales."""
    hand = HAND[style]; tones = tone_table(slug, style); shapes = []; biases = {}
    for p in parts:
        pid, bone, sw, X, Y, Z = p[:6]; o = p[6] if len(p) > 6 else {}
        sh = {"id": pid, "bone": bone, "role": o.get("role", "body"), "filled": True, "tone": o.get("tone", tones[sw]), "swatch": sw}
        if hand["pen"]: sh["penMm"] = hand["pen"][k]
        if "profile" not in o and (hand["kind"] == "slab" or "axis" in o or "exponent" in o):
            round_ = o.get("exponent", hand.get("exponent", 2)) == 2
            sh["kind"] = "loft"
            sh["sections"] = slab(asset, bone, X, Y, Z, o.get("exponent", hand.get("exponent", 2)), o.get("axis", "y"), o.get("stations", hand.get("stations", (0, 1))), o.get("scales", hand.get("scales")))
        else:
            sh.update(prism(asset, bone, X, Y, Z, o.get("chamfer", 0), o.get("profile")))
        if "bias" in o: biases[pid] = o["bias"]
        shapes.append(sh)
    geo = ranked(asset, shapes, biases)
    if style == "aquarell" and ground:
        r = load_style(slug, style)["representations"]
        finer = str(max(int(x) for x in r if int(x) < int(k)))
        for view in geo:
            geo[view] += [json.loads(json.dumps(s)) for s in r[finer]["geometry"][view] if s.get("role") == "ground"]
    return {"status": "authored", "denominator": int(k), "validRange": valid, "geometry": geo, "decisions": decisions}

def check_styled(asset, slug, style, k, rep, real_rep=None):
    r = load_style(slug, style)
    vb = vol_report(asset, r["volumes"][k]["body"], False, "") if False else None
    fr = frames(asset); allp = []
    for s in r["volumes"][k]["body"]: allp += [to_world(fr[s["bone"]], p) for p in solid_points(s)]
    vb = bb(allp); worst = 0; msg = []
    for view, axes in (("elevation", (0, 1)), ("front", (2, 1)), ("plan", (0, 2))):
        sb = shapes_bbox(asset, rep["geometry"][view], view)
        for ax in axes:
            ext = vb[ax][1] - vb[ax][0]
            d = max(abs(sb[ax][0] - vb[ax][0]), abs(sb[ax][1] - vb[ax][1])) / ext
            worst = max(worst, d)
            if d > 0.03: msg.append("%s %s 2D%s 3D%s" % (view, "XYZ"[ax], sb[ax], vb[ax]))
    print("  %-10s 1:%s shapes %s worst edge deviation vs styled body %.1f %% %s" % (style, k, "/".join(str(len(rep["geometry"][v])) for v in rep["geometry"]), worst * 100, "; ".join(msg)))
    return worst

def check_real(asset, k, rep):
    fr = frames(asset); allp = []
    for s in asset["volumes"][k]["body"]: allp += [to_world(fr[s["bone"]], p) for p in solid_points(s)]
    vb = bb(allp)
    for view, axes in (("elevation", (0, 1)), ("front", (2, 1)), ("plan", (0, 2))):
        sb = shapes_bbox(asset, rep["geometry"][view], view)
        print("  realistic 1:%s %-9s n=%d " % (k, view, len(rep["geometry"][view])) + " ".join("%s 2D%s 3D%s%s" % ("XYZ"[ax], sb[ax], vb[ax], "" if max(abs(sb[ax][0] - vb[ax][0]), abs(sb[ax][1] - vb[ax][1])) < 0.004 else " <<<") for ax in axes))
    d = asset["dimensions"]; print("  dims h %s w %s d %s" % (d["heightM"], d["widthM"], d["depthM"]))

def run(slug, k, real, styled, write):
    """real: the realistic representation or None (already written); styled: {style: representation}."""
    asset = load_asset(slug)
    if real is not None:
        check_real(asset, k, real)
        if write: put_real(slug, k, real)
    for style, rep in styled.items():
        check_styled(asset, slug, style, k, rep)
        if write: put_style(slug, style, k, rep)

def disc(cx, cy, r, n=16):
    """A regular n-gon for a round plate."""
    return [[_r(cx + r * math.cos(2 * math.pi * i / n)), _r(cy + r * math.sin(2 * math.pi * i / n))] for i in range(n)]

def main(slug, k, valid, real, parts, dec, argv):
    asset = load_asset(slug)
    only = [a.split("=")[1].split(",") for a in argv if a.startswith("--styles=")]
    styles = only[0] if only else STYLES
    styled = {s: styled_rep(asset, slug, s, k, valid, parts[s], dict(zip(("essence", "proportions", "simplified", "omitted"), dec[s]))) for s in styles}
    run(slug, k, None if "--styles-only" in argv else real, styled, "--write" in argv)
