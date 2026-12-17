"""🧰️ Drawing board of batch b08 (FINISH-STAFFAGE-END-TO-END): frames, surgery and a measuring bench. No geometry lives here.

Every shape of a drawing is typed by hand in the per-asset sheet `🧰️<slug>.py` as literal numbers in rest-pose model metres
(side elevation: ahead x, up y; front: left z, up y; plan: ahead x, left z). This module only
- carries the side-elevation points into the (u, v) frame of their bone (`Board.el`), as the schema stores them,
- writes one `"k": {...}` object into the asset file or one `representations["k"]` into a rendition file as text surgery
  (every other byte of the file stays as it is; the parsed document is compared before and after),
- measures a drawing against the posed body meshes dumped by `🧰️b08-dump.ts` (IoU, boxes) and rasters a look sheet.

Run a sheet with the system python3 (needs numpy and shapely) from the repository root.
"""
import glob
import json
import math
import os
import struct
import zlib

import numpy as np
import shapely
from shapely.geometry import Polygon
from shapely.ops import unary_union

ROOT = "/Users/ueli/Documents/semio"
S = ROOT + "/🎓️teaching/🏛️architecture/🧍️staffage"
T = ROOT + "/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️15/FINISH-STAFFAGE-END-TO-END"
GEN = T + "/🗑️generated/b08"
STYLES = ["goofy", "aquarell", "manga", "futuristic", "retro"]
VIEWS = ["elevation", "front", "plan"]


def _rot(axis, deg):
    c, s = math.cos(math.radians(deg)), math.sin(math.radians(deg))
    if axis == "w":
        return np.array([[c, -s, 0], [s, c, 0], [0, 0, 1.0]])
    if axis == "v":  # u towards w
        return np.array([[c, 0, -s], [0, 1.0, 0], [s, 0, c]])
    return np.array([[1.0, 0, 0], [0, c, s], [0, -s, c]])  # u: v to -w, w to v


class Board:
    """The asset, its rest frames and the dumped bodies."""

    def __init__(self, slug):
        self.slug = slug
        self.path = glob.glob(S + "/🗂️catalog/*/" + slug + "/🔣️.json")[0]
        self.folder = os.path.dirname(self.path)
        self.text = open(self.path, encoding="utf8").read()
        self.asset = json.loads(self.text)["asset"]
        self.frames = {}
        bones = {b["id"]: b for b in self.asset["rig"]["bones"]}

        def frame(bid):
            if bid in self.frames:
                return self.frames[bid]
            b = bones[bid]
            if b["parent"] is None:
                rp, op = np.eye(3), np.zeros(3)
            else:
                rp, op = frame(b["parent"])
            o = op + rp @ np.array([b.get("x", 0), b.get("y", 0), b.get("z", 0)], float)
            r = rp @ _rot("w", b.get("angleDeg", 0)) @ _rot("v", b.get("abductionDeg", 0)) @ _rot("u", b.get("twistDeg", 0))
            self.frames[bid] = (r, o)
            return self.frames[bid]

        for bid in bones:
            frame(bid)
        # the frames of the default pose (the pose of the dumped bodies): rest placement, then the offset of the pose
        pose = next(q for q in self.asset["poses"] if q["id"] == self.asset["presentation"]["defaultPose"])["bones"]
        self.posed = {}

        def posed(bid):
            if bid in self.posed:
                return self.posed[bid]
            b = bones[bid]
            off = pose.get(bid, {})
            if b["parent"] is None:
                rp, op = np.eye(3), np.zeros(3)
            else:
                rp, op = posed(b["parent"])
            o = op + rp @ np.array([b.get("x", 0) + off.get("dx", 0), b.get("y", 0) + off.get("dy", 0), b.get("z", 0)], float)
            r = rp @ _rot("w", b.get("angleDeg", 0)) @ _rot("v", b.get("abductionDeg", 0)) @ _rot("u", b.get("twistDeg", 0)) @ _rot("w", off.get("angleDeg", 0)) @ _rot("v", off.get("abductionDeg", 0)) @ _rot("u", off.get("twistDeg", 0))
            self.posed[bid] = (r, o)
            return self.posed[bid]

        for bid in bones:
            posed(bid)
        dump = GEN + "/dump/" + slug + ".json"
        self.dump = json.load(open(dump)) if os.path.exists(dump) else None
        self._sil = {}

    # ---- frames
    def el(self, bone, pts):
        """Side-elevation points (x, y) -> (u, v) of the bone, by the projected axes of the bone. The points are typed in
        the rest pose, or (`typed = "posed"`, the styled sheets, which are measured against the default pose) in the default pose."""
        r, o = (self.posed if getattr(self, "typed", "rest") == "posed" else self.frames)[bone]
        a = np.array([[r[0, 0], r[0, 1]], [r[1, 0], r[1, 1]]])
        inv = np.linalg.inv(a)
        return [[round(float(q), 4) for q in inv @ (np.array(p[:2], float) - o[:2])] for p in pts]

    def el_world(self, bone, pts):
        r, o = self.posed[bone]
        return [(o[0] + r[0, 0] * p[0] + r[0, 1] * p[1], o[1] + r[1, 0] * p[0] + r[1, 1] * p[1]) for p in pts]

    # ---- bodies
    def silhouette(self, who, view, only=None):
        """Union of the projected triangles of the dumped body `who` ('realistic' or a style) in a view."""
        key = (who, view, None if only is None else tuple(only))
        if key in self._sil:
            return self._sil[key]
        ax = {"elevation": (0, 1), "front": (2, 1), "plan": (0, 2)}[view]
        polys = []
        for s in self.dump["bodies"][who]:
            if only is not None and s["id"] not in only:
                continue
            if s.get("texture"):
                continue
            p = np.array(s["positions"]).reshape(-1, 3)[:, ax]
            i = np.array(s["indices"]).reshape(-1, 3)
            tri = p[i]
            area = np.abs(np.cross(tri[:, 1] - tri[:, 0], tri[:, 2] - tri[:, 0]))
            tri = tri[area > 1e-10]
            if len(tri):
                polys.append(unary_union(shapely.polygons(tri)).buffer(0))
        g = unary_union(polys) if polys else Polygon()
        self._sil[key] = g
        return g

    def groups(self, who):
        """Compact list of the masses of a body: union box per (bone, swatch or material)."""
        out = {}
        for s in self.dump["bodies"][who]:
            p = np.array(s["positions"]).reshape(-1, 3)
            k = (s["bone"], s.get("swatch") or s.get("material"), s.get("role"))
            lo, hi, n, ids = out.get(k, (p.min(0), p.max(0), 0, []))
            out[k] = (np.minimum(lo, p.min(0)), np.maximum(hi, p.max(0)), n + 1, ids + [s["id"]])
        return out

    def solids(self, who):
        for s in self.dump["bodies"][who]:
            p = np.array(s["positions"]).reshape(-1, 3)
            yield s, p.min(0), p.max(0)


# ---- shapes ---------------------------------------------------------------------------------------------------------
def world_geom(board, view, shape):
    """The shapely geometry of an authored planar shape in rest-pose paper metres of its view."""
    k = shape["kind"]
    if "solid" in shape:
        return _solid_geom(board, view, shape)
    if k == "poly":
        pts = shape["points"]
    elif k == "rect":
        x, y, w, h = shape["x"], shape["y"], shape["w"], shape["h"]
        pts = [[x, y], [x + w, y], [x + w, y + h], [x, y + h]]
    elif k == "ellipse":
        pts = [[shape["cx"] + shape["rx"] * math.cos(t * math.pi / 24), shape["cy"] + shape["ry"] * math.sin(t * math.pi / 24)] for t in range(48)]
    elif k == "capsule":
        from shapely.geometry import LineString
        g = LineString([(shape["x0"], shape["y0"]), (shape["x1"], shape["y1"])]).buffer(max(shape["r0"], shape["r1"]), 8)
        pts = list(g.exterior.coords)[:-1]
    elif k == "path":
        g = Polygon()
        for ring in _path_rings(shape["d"]):
            if view == "elevation":
                ring = board.el_world(shape["bone"], ring)
            g = g.symmetric_difference(Polygon(ring).buffer(0))
        return g
    else:
        raise ValueError(k)
    if view == "elevation":
        pts = board.el_world(shape["bone"], pts)
    return Polygon(pts).buffer(0)


def _solid_geom(board, view, shape):
    """The outline of an extruded solid shape in a view: its profile swept along one axis of its bone, projected.
    Sweep v: profile (u, w), z0..z1 along v. Sweep u: profile (v, w), z0..z1 along u. Sweep w: profile (u, v), z0..z1
    the rest-pose world z of its two faces (so local w is counted from the origin of the bone)."""
    so = shape["solid"]
    assert so["kind"] == "extruded" and shape["kind"] == "poly"
    r, o = board.posed[shape["bone"]]
    oz = board.frames[shape["bone"]][1][2]
    def at(p, s):
        if so["sweep"] == "v":
            return (p[0], s, p[1])
        if so["sweep"] == "u":
            return (s, p[0], p[1])
        return (p[0], p[1], s - oz)
    ax = {"elevation": (0, 1), "front": (2, 1), "plan": (0, 2)}[view]
    faces = [[o + r @ np.array(at(p, s), float) for p in shape["points"]] for s in (so["z0"], so["z1"])]
    polys = [Polygon([(q[ax[0]], q[ax[1]]) for q in f]).buffer(0) for f in faces]
    n = len(shape["points"])
    for i in range(n):
        a, b, c, d = faces[0][i], faces[0][(i + 1) % n], faces[1][(i + 1) % n], faces[1][i]
        polys.append(Polygon([(q[ax[0]], q[ax[1]]) for q in (a, b, c, d)]).buffer(0))
    return unary_union(polys)


def SOL(sid, bone, z, tone, pts, sweep, z0, z1, role="body", **more):
    """An extruded solid shape: the same typed profile serves the three views (see `_solid_geom` for the axes)."""
    return {"id": sid, "bone": bone, "role": role, "z": z, "filled": True, "tone": tone, "kind": "poly", "points": [[float(p[0]), float(p[1])] for p in pts], "closed": True, "solid": {"kind": "extruded", "sweep": sweep, "z0": z0, "z1": z1}, **more}


def drawn(board, view, shapes):
    return unary_union([world_geom(board, view, s) for s in shapes if s["role"] != "ground" and s["filled"]])


def box_of(g):
    return g.bounds  # minx, miny, maxx, maxy


def measure(board, who, geometry, tolerance=None, ref2d=None):
    """Prints IoU and box edge deviation of a drawing against the dumped body; returns the lines for the report."""
    lines = []
    for v in VIEWS:
        d = drawn(board, v, geometry[v])
        b = board.silhouette(who, v)
        iou = d.intersection(b).area / d.union(b).area
        db, bb = d.bounds, b.bounds
        w, h = bb[2] - bb[0], bb[3] - bb[1]
        dev = max(abs(db[0] - bb[0]) / w, abs(db[2] - bb[2]) / w, abs(db[1] - bb[1]) / h, abs(db[3] - bb[3]) / h)
        line = f"{v}: {len(geometry[v])} shapes, IoU {iou:.3f}, box deviation {dev * 100:.1f} %"
        if dev > 0.02:
            line += " (drawn minus body, mm: left %+.0f right %+.0f bottom %+.0f top %+.0f)" % tuple(1000 * (db[i] - bb[i]) for i in (0, 2, 1, 3))
        if ref2d is not None:
            rb = ref2d[v].bounds
            rw, rh = rb[2] - rb[0], rb[3] - rb[1]
            env = max(abs(db[0] - rb[0]) / rw, abs(db[2] - rb[2]) / rw, abs(db[1] - rb[1]) / rh, abs(db[3] - rb[3]) / rh)
            line += f", envelope vs realistic 2D {env * 100:.1f} %" + (" ENVELOPE!" if tolerance is not None and env > tolerance else "")
        lines.append(line)
    return lines


def thin(board, geometry, pens, denominator=500, need=0.2):
    """Local estimate of the print minimum: the part of each filled shape thinner than (need - pen) mm of paper."""
    out = []
    for v in VIEWS:
        for s in geometry[v]:
            if s["role"] == "ground" or not s["filled"]:
                continue
            pen = s.get("penMm", pens[s["role"]])
            g = world_geom(board, v, s)
            r = max(0.0, (need - pen)) * denominator / 1000 / 2
            if r <= 0:
                continue
            opened = g.buffer(-r).buffer(r)
            lost = g.area - opened.area
            tol = max(0.01 * g.area, (need / 2 * denominator / 1000) ** 2) + 4 * (1 - math.pi / 4) * r * r
            if lost > tol:
                out.append(f"{v} {s['id']}: thinner than {need} mm with pen {pen}")
    return out


# ---- constructors ----------------------------------------------------------------------------------------------------
def P(board, view, sid, bone, z, tone, pts, role="body", local=False, **more):
    """A filled polygon typed in rest-pose metres of its view (`local`: side-elevation points typed in the frame of the bone)."""
    pts = [[round(float(p[0]), 4), round(float(p[1]), 4)] for p in pts]
    if view == "elevation" and not local:
        pts = board.el(bone, pts)
    return {"id": sid, "bone": bone, "role": role, "z": z, "filled": True, "tone": tone, "kind": "poly", "points": pts, "closed": True, **more}


def E(board, view, sid, bone, z, tone, cx, cy, rx, ry, role="body", n=None, **more):
    """An ellipse; in the side elevation of a turned bone it is typed as a polygon of n points."""
    if view == "elevation":
        r, o = board.frames[bone]
        if n is None and abs(r[0, 0] - 1) < 1e-9 and abs(r[2, 2] - 1) < 1e-9:
            c = board.el(bone, [[cx, cy]])[0]
            return {"id": sid, "bone": bone, "role": role, "z": z, "filled": True, "tone": tone, "kind": "ellipse", "cx": c[0], "cy": c[1], "rx": rx, "ry": ry, **more}
        n = n or 16
        return P(board, view, sid, bone, z, tone, [[cx + rx * math.cos(2 * math.pi * i / n), cy + ry * math.sin(2 * math.pi * i / n)] for i in range(n)], role, **more)
    return {"id": sid, "bone": bone, "role": role, "z": z, "filled": True, "tone": tone, "kind": "ellipse", "cx": cx, "cy": cy, "rx": rx, "ry": ry, **more}


def _path_rings(d, n=6):
    """The rings of a path written by `W` or `PH` (M, L, C and Z, absolute)."""
    import re
    rings = []
    for cmd, args in re.findall(r"([MLCZ])([^MLCZ]*)", d):
        v = [float(x) for x in re.findall(r"-?\d+\.?\d*(?:e-?\d+)?", args)]
        if cmd == "M":
            rings.append([(v[0], v[1])])
        elif cmd == "L":
            rings[-1] += [(v[i], v[i + 1]) for i in range(0, len(v), 2)]
        elif cmd == "C":
            for i in range(0, len(v), 6):
                p0 = rings[-1][-1]
                c1, c2, p3 = (v[i], v[i + 1]), (v[i + 2], v[i + 3]), (v[i + 4], v[i + 5])
                for j in range(1, n + 1):
                    s = j / n
                    rings[-1].append(tuple((1 - s) ** 3 * p0[q] + 3 * (1 - s) ** 2 * s * c1[q] + 3 * (1 - s) * s * s * c2[q] + s ** 3 * p3[q] for q in (0, 1)))
    return rings


def PH(board, view, sid, bone, z, tone, outer, hole, role="body", **more):
    """A filled polygon with one hole (even-odd path of two rings), typed in rest-pose metres of its view."""
    f = lambda v: ("%.4f" % v).rstrip("0").rstrip(".") if abs(v) >= 5e-5 else "0"
    rings = [outer, hole]
    if view == "elevation":
        rings = [board.el(bone, r) for r in rings]
    d = " ".join("M" + " L".join(f(p[0]) + "," + f(p[1]) for p in r) + "Z" for r in rings)
    return {"id": sid, "bone": bone, "role": role, "z": z, "filled": True, "tone": tone, "kind": "path", "d": d, **more}


def W(board, view, sid, bone, z, tone, pts, role="body", tension=1 / 6, **more):
    """A brush mark: the closed curve through hand-placed points (a point with a third element is a corner where the brush lifts)."""
    q = [(float(p[0]), float(p[1])) for p in pts]
    corner = [len(p) > 2 for p in pts]
    if view == "elevation":
        q = [tuple(x) for x in board.el(bone, q)]
    n = len(q)
    f = lambda v: ("%.4f" % v).rstrip("0").rstrip(".") if abs(v) >= 5e-5 else "0"
    d = "M" + f(q[0][0]) + "," + f(q[0][1])
    for i in range(n):
        a, b0, c, e = q[(i - 1) % n], q[i], q[(i + 1) % n], q[(i + 2) % n]
        c1 = b0 if corner[i] else (b0[0] + (c[0] - a[0]) * tension, b0[1] + (c[1] - a[1]) * tension)
        c2 = c if corner[(i + 1) % n] else (c[0] - (e[0] - b0[0]) * tension, c[1] - (e[1] - b0[1]) * tension)
        d += "C" + f(c1[0]) + "," + f(c1[1]) + " " + f(c2[0]) + "," + f(c2[1]) + " " + f(c[0]) + "," + f(c[1])
    return {"id": sid, "bone": bone, "role": role, "z": z, "filled": True, "tone": tone, "kind": "path", "d": d + "Z", **more}


def C(board, view, sid, bone, z, tone, x0, y0, x1, y1, r0, r1=None, role="body", **more):
    """A capsule (a hose or a fat stroke) between two points of the rest pose."""
    if view == "elevation":
        (x0, y0), (x1, y1) = board.el(bone, [[x0, y0], [x1, y1]])
    return {"id": sid, "bone": bone, "role": role, "z": z, "filled": True, "tone": tone, "kind": "capsule", "x0": x0, "y0": y0, "x1": x1, "y1": y1, "r0": r0, "r1": r0 if r1 is None else r1, **more}


# ---- surgery ---------------------------------------------------------------------------------------------------------
def _match(text, start):
    """Index after the object or array that opens at `start`."""
    depth, i, in_str = 0, start, False
    while i < len(text):
        c = text[i]
        if in_str:
            if c == "\\":
                i += 1
            elif c == '"':
                in_str = False
        elif c == '"':
            in_str = True
        elif c in "{[":
            depth += 1
        elif c in "}]":
            depth -= 1
            if depth == 0:
                return i + 1
        i += 1
    raise ValueError("unbalanced")


def _member(text, obj_start, key):
    """(start, end) of the value of `key` directly inside the object opening at obj_start, or None."""
    depth, i, in_str = 0, obj_start, False
    while i < len(text):
        c = text[i]
        if in_str:
            if c == "\\":
                i += 1
            elif c == '"':
                in_str = False
        elif c == '"':
            if depth == 1:
                j = text.index('"', i + 1)
                while text[j - 1] == "\\":
                    j = text.index('"', j + 1)
                k = j + 1
                while text[k] in " \n\r\t":
                    k += 1
                if text[k] == ":" and text[i + 1 : j] == key:
                    k += 1
                    while text[k] in " \n\r\t":
                        k += 1
                    if text[k] in "{[":
                        return k, _match(text, k)
                    raise ValueError("scalar member")
                if text[k] == ":":
                    i = k
                    in_str = False
                else:
                    i = j
            else:
                in_str = True
        elif c in "{[":
            depth += 1
        elif c in "}]":
            depth -= 1
            if depth == 0:
                return None
        i += 1
    return None


def _dump(value, indent, step):
    """JSON text with nested indentation; number pairs and short leaves stay on one line."""
    def leaf(v):
        return json.dumps(v, ensure_ascii=False)

    def go(v, level):
        pad, inner = indent + step * level, indent + step * (level + 1)
        if isinstance(v, dict):
            if not v:
                return "{}"
            if all(not isinstance(x, (dict, list)) for x in v.values()) and len(leaf(v)) < 110:
                return leaf(v)
            return "{\n" + ",\n".join(inner + json.dumps(k, ensure_ascii=False) + ": " + go(x, level + 1) for k, x in v.items()) + "\n" + pad + "}"
        if isinstance(v, list):
            if all(not isinstance(x, (dict, list)) for x in v) or (all(isinstance(x, list) and all(not isinstance(y, (dict, list)) for y in x) for x in v) and len(leaf(v)) < 400):
                return leaf(v)
            return "[\n" + ",\n".join(inner + go(x, level + 1) for x in v) + "\n" + pad + "]"
        return leaf(v)

    return go(value, 0)


def _indent_of(text, at):
    line = text.rfind("\n", 0, at) + 1
    return text[line:at] if text[line:at].strip() == "" else text[line : line + len(text[line:at]) - len(text[line:at].lstrip())]


def write_asset(board, k, representation):
    """Replaces asset.representations[k] of the asset file, text surgery, verified."""
    text = open(board.path, encoding="utf8").read()
    before = json.loads(text)
    a0, _ = _member(text, text.index("{"), "asset")
    r0, _ = _member(text, a0, "representations")
    span = _member(text, r0, k)
    key_at = text.rfind('"' + k + '"', r0, span[0])
    indent = _indent_of(text, key_at)
    step = "  " if len(indent) % 2 == 0 and len(indent) >= 6 else " "
    new = text[: span[0]] + _dump(representation, indent, step) + text[span[1] :]
    after = json.loads(new)
    before["asset"]["representations"][k] = representation
    assert json.dumps(before, sort_keys=True) == json.dumps(after, sort_keys=True), "surgery changed more than the representation"
    open(board.path, "w", encoding="utf8").write(new)


def edit_solids(board, k, edits):
    """Sets fields of single solids of asset.volumes[k] (`edits`: {(list, id): {field: value}}), text surgery on the one
    object of each solid, verified: the parsed file differs in those fields only. The file is read right before writing."""
    text = open(board.path, encoding="utf8").read()
    before = json.loads(text)
    for (lst, sid), fields in edits.items():
        a0, _ = _member(text, text.index("{"), "asset")
        v0, _ = _member(text, a0, "volumes")
        k0, _ = _member(text, v0, k)
        l0, l1 = _member(text, k0, lst)
        at = l0
        while True:
            at = text.index("{", at + 1, l1)
            end = _match(text, at)
            solid = json.loads(text[at:end])
            if solid["id"] == sid:
                break
            at = end - 1
        solid.update(fields)
        text = text[:at] + json.dumps(solid, ensure_ascii=False) + text[end:]
        target = next(s for s in before["asset"]["volumes"][k][lst] if s["id"] == sid)
        target.update(fields)
    assert json.dumps(before, sort_keys=True) == json.dumps(json.loads(text), sort_keys=True), "surgery changed more than the solids"
    open(board.path, "w", encoding="utf8").write(text)


def write_rendition(board, style, k, representation):
    """Sets rendition.representations[k] of a rendition file, text surgery, verified."""
    path = board.folder + "/🎭️styles/" + style + "/🔣️.json"
    text = open(path, encoding="utf8").read()
    before = json.loads(text)
    d0, _ = _member(text, text.index("{"), "rendition")
    r0, r1 = _member(text, d0, "representations")
    span = _member(text, r0, k)
    if span is not None:
        key_at = text.rfind('"' + k + '"', r0, span[0])
        indent = _indent_of(text, key_at)
        new = text[: span[0]] + _dump(representation, indent, " ") + text[span[1] :]
    else:
        first = text.index('"', r0)
        indent = _indent_of(text, first)
        if "\n" not in text[r0:first]:
            indent = None
        end = r1 - 1
        body_end = len(text[:end].rstrip())
        if indent is None:
            new = text[:body_end] + ', "' + k + '": ' + json.dumps(representation, ensure_ascii=False) + text[body_end:]
        else:
            new = text[:body_end] + ",\n" + indent + '"' + k + '": ' + _dump(representation, indent, " ") + text[body_end:]
    after = json.loads(new)
    before["rendition"]["representations"][k] = representation
    assert json.dumps(before, sort_keys=True) == json.dumps(after, sort_keys=True), "surgery changed more than the representation"
    open(path, "w", encoding="utf8").write(new)


def rendition(board, style):
    return json.load(open(board.folder + "/🎭️styles/" + style + "/🔣️.json", encoding="utf8"))["rendition"]


# ---- look sheet ------------------------------------------------------------------------------------------------------
def _png(path, img):
    h, w, _ = img.shape
    raw = b"".join(b"\x00" + img[y].tobytes() for y in range(h))

    def chunk(tag, data):
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)

    open(path, "wb").write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0)) + chunk(b"IDAT", zlib.compress(raw, 6)) + chunk(b"IEND", b""))


def _hex(c):
    return [int(c[i : i + 2], 16) for i in (1, 3, 5)]


def look(board, rows, path, px=420):
    """One PNG: a row per (label, who, geometry, colour-of-shape); three views each; the body outline in magenta over the fills."""
    cells = []
    for label, who, geometry, colour in rows:
        for v in VIEWS:
            body = board.silhouette(who, v)
            shapes = sorted([s for s in geometry[v] if s["role"] != "ground"], key=lambda s: s["z"])
            geoms = [(world_geom(board, v, s), colour(s)) for s in shapes]
            b = unary_union([body] + [g for g, _ in geoms]).bounds
            span = max(b[2] - b[0], b[3] - b[1]) * 1.12
            cx, cy = (b[0] + b[2]) / 2, (b[1] + b[3]) / 2
            xs = cx - span / 2 + (np.arange(px) + 0.5) * span / px
            ys = cy + span / 2 - (np.arange(px) + 0.5) * span / px
            gx, gy = np.meshgrid(xs, ys)
            img = np.full((px, px, 3), 255, np.uint8)
            for g, c in geoms:
                if g.is_empty:
                    continue
                m = shapely.contains_xy(g, gx, gy)
                img[m] = c
                edge = shapely.contains_xy(g.boundary.buffer(span / px * 0.8), gx, gy)
                img[edge] = (40, 40, 40)
            if not body.is_empty:
                edge = shapely.contains_xy(body.boundary.buffer(span / px * 0.6), gx, gy)
                img[edge] = (255, 0, 170)
            img[0, :] = img[:, 0] = (200, 200, 200)
            cells.append(img)
    n = len(rows)
    sheet = np.concatenate([np.concatenate(cells[3 * i : 3 * i + 3], axis=1) for i in range(n)], axis=0)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    _png(path, sheet)


def grey(shape):
    t = int(255 * shape["tone"])
    return (t, t, t)
