"""🎨 The board of the aquarell hand for the roll-out: drawing board (2D) and modelling board (3D) of one asset at one scale.

A placed point with a third element (`K`) is a corner. Every coordinate in the sheets `<slug>.py` is placed by hand in rest-pose metres (side elevation: ahead, up; front: left, up; plan: ahead, left; solids: u, v, w of their bone).
The board only does what a board does: it lays a spline through the placed points, carries side-elevation strokes into the frame of their bone, rounds soft bodies like a loaded brush tip,
spells the solids as JSON and sets `representations[<scale>]` and `volumes[<scale>]` of the rendition (only the volume where the asset has no drawing at that scale), leaving every other scale of the file byte for byte as it is.

Usage in a sheet: `from board import *`, then `s = Sheet("<category>/<slug>", 100)`, strokes, `s.body([...])`, `s.write()`. Run: `python3 <slug>.py`.
Frames come from `frames.ts` (run automatically when the frames file of the asset is missing).
"""
import glob, json, math, os, subprocess

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "../../../../../../../.."))
CATALOG = os.path.join(ROOT, "🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog")
GENERATED = os.path.normpath(os.path.join(HERE, "../🗑️generated/aquarell"))
LIMB = [0.5, 0.5, 0.5, 0.5]
FLAT = [0.70711, 0, 0, 0.70711]
CROSS = [0.70711, 0, 0.70711, 0]
E_, F_, P_ = "elevation", "front", "plan"
K = "corner"
ALL = (E_, F_, P_)
AUTHOR = "Semio staffage aquarell modelling artist (Claude)"
CREATED = "2026-11-30"


def n(value):
    return round(value, 4) + 0.0


def r(value):
    return round(value, 5) + 0.0


def text(en, de):
    return {"en": en, "de": de}


def frames_of(path):
    """🦴 The frames file of an asset (bones, materials, ruler of every scale), made by `frames.ts` when missing."""
    file = os.path.join(GENERATED, "frames", os.path.basename(path) + ".json")
    if not os.path.exists(file):
        bun = sorted(glob.glob(os.path.expanduser("~/Library/Caches/semio/runtimes/bun/*/bun")) + glob.glob(os.path.expanduser("~/.cache/semio/runtimes/bun/*/bun")) + glob.glob(os.path.expandvars("%LOCALAPPDATA%/semio/runtimes/bun/*/bun.exe")))[0]
        subprocess.run(["repo", "capacity", "run", "--memory=1500", "--cpu=1", "--", bun, os.path.join(HERE, "frames.ts"), path], check=True)
    return json.load(open(file, encoding="utf-8"))


def spline(points, closed, corners=()):
    """🪢 A cubic Bézier path through the placed points: the tangent at a point runs along the chord of its neighbours and each handle is a third of its own segment, so unevenly spaced points never overshoot; a point whose index is in `corners` is a corner (the brush is lifted and set down again)."""
    count = len(points)
    at = (lambda i: points[i % count]) if closed else (lambda i: points[max(0, min(count - 1, i))])
    hard = (lambda i: (i % count) in corners) if closed else (lambda i: i in corners)

    def handle(i, sign, length):
        if hard(i): return at(i)
        a, b = at(i - 1), at(i + 1)
        chord = math.hypot(b[0] - a[0], b[1] - a[1]) or 1.0
        return (at(i)[0] + sign * (b[0] - a[0]) / chord * length / 3, at(i)[1] + sign * (b[1] - a[1]) / chord * length / 3)

    d = f"M{n(points[0][0])},{n(points[0][1])}"
    for i in range(count if closed else count - 1):
        p1, p2 = at(i), at(i + 1)
        length = math.hypot(p2[0] - p1[0], p2[1] - p1[1])
        c1, c2 = handle(i, 1, length), handle(i + 1, -1, length)
        d += f"C{n(c1[0])},{n(c1[1])} {n(c2[0])},{n(c2[1])} {n(p2[0])},{n(p2[1])}"
    return d + ("Z" if closed else "")


def flowing(sections, steps=3):
    """🌊 The placed sections of a soft body with `steps` sections laid between each pair by the spline of the strokes, so the body swells and tapers without corners."""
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


def ring(cx, cy, radii, squash=1.0, turn=0.0):
    """⭕ A freehand circle: one hand-chosen radius per equal step round the centre, counter-clockwise from the right (`turn` in degrees)."""
    step = 2 * math.pi / len(radii)
    return [(cx + q * math.cos(math.radians(turn) + i * step), cy + q * squash * math.sin(math.radians(turn) + i * step)) for i, q in enumerate(radii)]


def tipped(sections, cap=None):
    """🖌️ Hand-placed limb sections (u, v, w, rx, ry) with both ends rounded like a loaded brush tip; `cap` is the length of the tip at the start and the end (default half the smaller half extent, 0 a flat end)."""
    first, last = sections[0], sections[-1]
    tips = cap if cap is not None else (0.5 * min(first[3], first[4]), 0.5 * min(last[3], last[4]))
    out = [(first[0] - tips[0] * t, first[1], first[2], first[3] * k, first[4] * k, *first[5:]) for t, k in ((0.95, 0.31), (0.75, 0.66), (0.45, 0.89)) if tips[0] > 0]
    out += list(sections)
    out += [(last[0] + tips[1] * t, last[1], last[2], last[3] * k, last[4] * k, *last[5:]) for t, k in ((0.45, 0.89), (0.75, 0.66), (0.95, 0.31)) if tips[1] > 0]
    return out


def move(t=None, q=None, s=None):
    """🧭 A transform: scale, then rotation (quaternion x, y, z, w), then translation."""
    out = {}
    if t: out["translation"] = [r(c) for c in t]
    if q: out["rotation"] = [r(c) for c in q]
    if s: out["scale"] = [r(c) for c in s]
    return out


def turn(axis, deg):
    """🌀 The quaternion of a turn by `deg` about the bone axis u, v or w."""
    h = math.radians(deg) / 2
    q = [0, 0, 0, math.cos(h)]
    q["uvw".index(axis)] = math.sin(h)
    return q


def _solid(id, kind, bone, material, swatch, role, tone, extra):
    solid = {"id": id, "kind": kind, "bone": bone, "material": material, "role": role, "tone": tone, "swatch": swatch}
    for key in ("weights", "transform", "repeat", "slender", "sheet", "lateralScale", "sweepRad", "taperTo", "holes", "cornerRadius"):
        if extra.get(key) is not None:
            solid[key] = extra.pop(key)
        else:
            extra.pop(key, None)
    assert not extra, extra
    return solid


def blob(id, bone, material, swatch, at, radii, role="body", tone=0.5, q=None, **extra):
    """🫧 A soft ellipsoid at `at` with the semi-axes along u, v, w, optionally turned."""
    solid = _solid(id, "ellipsoid", bone, material, swatch, role, tone, extra)
    solid["radii"] = [r(c) for c in radii]
    solid["transform"] = move(at, q)
    return solid


def stroke(id, bone, material, swatch, p0, p1, r0, r1, role="body", tone=0.5, **extra):
    """🖌️ One brush stroke: a capsule from p0 to p1."""
    solid = _solid(id, "capsule", bone, material, swatch, role, tone, extra)
    solid.update(p0=[r(c) for c in p0], p1=[r(c) for c in p1], r0=r(r0), r1=r(r1))
    return solid


def soft(id, bone, material, swatch, sections, role="body", tone=0.5, limb=True, rot=None, caps=True, flow=0, tips=None, **extra):
    """🪶 A soft body: a loft through the hand-placed sections (u, v, w, rx, ry[, exponent]); a `limb` runs along u (rx the half depth along v, ry the half width along w); `rot` turns the sections otherwise (FLAT: a body rising along v, rx along u, ry along w; CROSS: a body running along u, rx the half width along w, ry the half height along v). `flow` lays that many sections between each placed pair, `tips` rounds the ends like the 2D soft bodies (None: flat caps)."""
    solid = _solid(id, "loft", bone, material, swatch, role, tone, extra)
    if flow: sections = flowing(sections, flow)
    if tips is not None: sections = tipped(sections, tips if tips != True else None)
    out = []
    for s in sections:
        section = {"at": [r(s[0]), r(s[1]), r(s[2])], "rx": max(r(s[3]), 0.0005), "ry": max(r(s[4]), 0.0005)}
        if len(s) > 5 and s[5] is not None: section["exponent"] = s[5]
        if rot: section["rotation"] = [r(c) for c in rot]
        elif limb: section["rotation"] = LIMB
        out.append(section)
    solid.update(sections=out, capStart=caps, capEnd=caps)
    return solid


def slab(id, bone, material, swatch, size, at, role="body", tone=0.5, round=0.0, q=None, **extra):
    """🧱 A box with softened edges."""
    solid = _solid(id, "box", bone, material, swatch, role, tone, extra)
    solid["size"] = [r(c) for c in size]
    if round: solid["cornerRadius"] = r(round)
    solid["transform"] = move(at, q)
    return solid


def lathe(id, bone, material, swatch, profile, axis, origin, role="body", tone=0.5, **extra):
    """🏺 A profile of [axial, radial] turned about an axis."""
    solid = _solid(id, "revolve", bone, material, swatch, role, tone, extra)
    solid.update(profile=[[r(a), r(b)] for a, b in profile], axis=axis, origin=[r(c) for c in origin])
    return solid


def cut(id, bone, material, swatch, profile, plane, lo, hi, role="body", tone=0.5, **extra):
    """✂️ A hand-drawn outline pushed through a thickness (plane xy: (u, v) along w; yz: (v, w) along u; zx: (w, u) along v)."""
    solid = _solid(id, "extrude", bone, material, swatch, role, tone, extra)
    solid.update(profile=[[r(a), r(b)] for a, b in profile], plane=plane)
    solid["from"], solid["to"] = r(lo), r(hi)
    return solid


def rim(centre, radii, direction, depth=0.0):
    """🍎 The point on the surface of a cloud (centre, radii) in a hand-chosen direction, sunk by `depth`."""
    length = math.sqrt(sum(c * c for c in direction))
    return [centre[k] + radii[k] * direction[k] / length * (1 - depth) for k in range(3)]


def _members(source, start):
    """🔎 The members of the JSON object that opens at `start`: key to (start, end) of its value, and the index after the closing brace."""
    assert source[start] == "{", source[start:start + 20]
    out, i, size = {}, start + 1, len(source)

    def skip(i):
        while source[i] in " \n\r\t,:": i += 1
        return i

    def string(i):
        j = i + 1
        while source[j] != '"': j += 2 if source[j] == "\\" else 1
        return j + 1

    def value(i):
        if source[i] == '"': return string(i)
        if source[i] in "{[":
            depth, j = 0, i
            while True:
                c = source[j]
                if c == '"': j = string(j); continue
                if c in "{[": depth += 1
                elif c in "}]":
                    depth -= 1
                    if depth == 0: return j + 1
                j += 1
        j = i
        while source[j] not in ",}] \n\r\t": j += 1
        return j

    while True:
        i = skip(i)
        if source[i] == "}": return out, i + 1
        end = string(i)
        key = json.loads(source[i:end])
        i = skip(end)
        stop = value(i)
        out[key] = (i, stop)
        i = stop


def _set(source, path, key, value):
    """🧷 Sets member `key` of the object at `path` (keys from the root) to the JSON text `value`, keeping every other member verbatim and the scale keys in order."""
    start = source.index("{")
    for name in path:
        start = _members(source, start)[0][name][0]
    members, end = _members(source, start)
    indent = " " * (2 * len(path) + 2)
    kept = {name: source[a:b] for name, (a, b) in members.items()}
    kept[key] = value
    order = sorted(kept, key=lambda name: (0, int(name)) if name.isdigit() else (1, list(kept).index(name)))
    return source[:start] + "{\n" + ",\n".join(f"{indent}{json.dumps(name)}: {kept[name]}" for name in order) + "\n" + indent[:-2] + "}" + source[end:]


class Sheet:
    """📄 One asset at one scale on the board: three views of strokes bound to bones and the body of solids."""

    def __init__(self, path, scale, lift=0.0):
        self.path, self.scale, self.lift = path, int(scale), lift
        self.asset = os.path.basename(path)
        data = frames_of(path)
        self.bones, self.materials, self.ruler = data["bones"], set(data["materials"]), data["ruler"]
        assert str(scale) in self.ruler, f"{self.asset}: neither drawing nor volume at 1:{scale}"
        self.drawn = self.ruler[str(scale)]["views"] is not None
        self.views = {E_: [], F_: [], P_: []}
        self.solids = []
        self.decisions = self.volume_decisions = self.notes = None

    def _add(self, view, shape):
        if shape["bone"] not in self.bones:
            raise SystemExit(f"{self.asset}: unknown bone {shape['bone']}")
        if any(other["id"] == shape["id"] for other in self.views[view]):
            raise SystemExit(f"{self.asset} {view}: duplicate id {shape['id']}")
        self.views[view].append(shape)

    def _local(self, view, bone, points):
        if view == E_:
            a, b, c, d, e, f = self.bones[bone]["affine"]
            det = a * d - b * c
            return [((d * (x - e) - c * (y - self.lift - f)) / det, (a * (y - self.lift - f) - b * (x - e)) / det) for x, y in points]
        if view == F_:
            return [(x, y - self.lift) for x, y in points]
        return points

    def _stroke(self, view, id, bone, points, swatch, tone, z, role, filled, curve, closed, hatch, holes=()):
        corners = [{i for i, p in enumerate(ring_) if len(p) > 2} for ring_ in (points, *holes)]
        rings = [self._local(view, bone, [p[:2] for p in ring_]) for ring_ in (points, *holes)]
        shape = {"id": id, "bone": bone, "role": role, "z": z, "filled": filled, "tone": tone, "swatch": swatch}
        if hatch:
            shape["hatch"] = hatch
        if curve or holes:
            shape.update(kind="path", d="".join(spline(ring_, closed, corners[k]) if curve else "M" + "L".join(f"{n(x)},{n(y)}" for x, y in ring_) + ("Z" if closed else "") for k, ring_ in enumerate(rings)))
        else:
            shape.update(kind="poly", points=[[n(x), n(y)] for x, y in rings[0]], closed=closed)
        self._add(view, shape)

    def wash(self, view, id, bone, points, swatch, tone, z, role="body", curve=True, hatch=None, holes=()):
        """💧 A first wash inside its graphite contour; `holes` are reserved as bare paper."""
        self._stroke(view, id, bone, points, swatch, tone, z, role, True, curve, True, hatch, holes)

    def glaze(self, view, id, bone, points, swatch, tone, z, curve=True, hatch=None):
        """🌊 A second wash laid over a first one: role `texture`, which the style leaves without a graphite line."""
        self._stroke(view, id, bone, points, swatch, tone, z, "texture", True, curve, True, hatch)

    def ground(self, view, id, bone, points, z=0):
        """🌫️ The ultramarine stroke on the ground under an object."""
        self._stroke(view, id, bone, points, "shadow-blue", 0.8, z, "ground", True, True, True, None)

    def pencil(self, view, id, bone, points, z, curve=True, closed=False):
        """✏️ A graphite stroke."""
        self._stroke(view, id, bone, points, "graphite", 0.35, z, "detail", False, curve, closed, None)

    def loft(self, id, bone, sections, swatch, tone, z, role="body", views=ALL, line=True, cap=None, flow=3):
        """🫧 One soft body for all three views: sections (u, v, w, half depth, half width[, exponent]) in the frame of the bone, in order along u, the spline of the strokes laid through them, both ends rounded like a loaded brush tip. `line=False` makes it a wash without graphite (role `texture`)."""
        shape = {"id": id, "bone": bone, "role": role if line else "texture", "z": z, "filled": True, "tone": tone, "swatch": swatch, "kind": "loft", "sections": []}
        for u, v, w, rv, rw, *exponent in tipped(flowing(sections, flow) if flow else sections, cap):
            section = {"at": [n(u), n(v), n(w)], "rx": max(n(rv), 0.0005), "ry": max(n(rw), 0.0005)}
            if exponent:
                section["exponent"] = exponent[0]
            section["rotation"] = LIMB
            shape["sections"].append(section)
        for view in views:
            self._add(view, dict(shape))

    def local(self, bone, point):
        """📍 A world point (x ahead, y up, z left) in the frame of a bone."""
        frame = self.bones[bone]["frame"]
        d = [point[k] - frame["o"][k] for k in range(3)]
        return [sum(d[k] * frame[axis][k] for k in range(3)) for axis in "uvw"]

    def cloud(self, id, bone, material, swatch, centre, radii, role="body", tone=0.5, tilt=0.0, **extra):
        """☁️ A wash cloud placed in the world: an ellipsoid at the world point `centre` with the semi-axes along world x, y, z (tilted by `tilt` degrees in the side elevation), carried into the frame of its bone (a bone that lies in the sagittal plane)."""
        frame = self.bones[bone]["frame"]
        assert abs(frame["w"][2] - 1) < 1e-6, bone
        angle = math.degrees(math.atan2(frame["u"][1], frame["u"][0]))
        return blob(id, bone, material, swatch, self.local(bone, centre), radii, role=role, tone=tone, q=turn("w", tilt - angle), **extra)

    def body(self, solids):
        """🧊 The solids of the body of this scale."""
        ids = [s["id"] for s in solids]
        assert len(ids) == len(set(ids)), [i for i in ids if ids.count(i) > 1]
        for solid in solids:
            assert solid["bone"] in self.bones, (solid["id"], solid["bone"])
            assert solid["material"] in self.materials, (solid["id"], solid["material"])
        self.solids = solids

    def write(self):
        """💾 Sets `representations[<scale>]` and `volumes[<scale>]` of the aquarell rendition, one shape and one solid per line; every other scale stays as it is."""
        scale = str(self.scale)
        for decisions in (self.decisions, self.volume_decisions) if self.drawn else (self.volume_decisions,):
            assert decisions and all(decisions[k]["en"].strip() and decisions[k]["de"].strip() for k in ("essence", "proportions", "simplified", "omitted")), "decisions"
        assert self.solids and (all(self.views[v] for v in ALL) if self.drawn else not any(self.views.values())), "a scale without a realistic drawing is modelled in 3D only"
        notes = lambda decisions, pad: "{\n" + ",\n".join(f'{pad}  "{k}": ' + json.dumps(decisions[k], ensure_ascii=False) for k in ("essence", "proportions", "simplified", "omitted")) + "\n" + pad + "}"
        lines = lambda items, pad: "[\n" + ",\n".join(pad + "  " + json.dumps(item, ensure_ascii=False) for item in items) + "\n" + pad + "]"
        geometry = "{\n" + ",\n".join(f'          "{view}": ' + lines(self.views[view], "          ") for view in ALL) + "\n        }"
        representation = None if not self.drawn else '{\n        "status": "authored",\n        "denominator": ' + scale + ',\n        "validRange": ' + json.dumps(self.ruler[scale]["validRange"]) + ',\n        "geometry": ' + geometry + ',\n        "decisions": ' + notes(self.decisions, "        ") + "\n      }"
        volume = '{\n        "status": "authored",\n        "denominator": ' + scale + ',\n        "body": ' + lines(self.solids, "        ") + ',\n        "decisions": ' + notes(self.volume_decisions, "        ") + "\n      }"
        folder = os.path.join(CATALOG, self.path, "🎭️styles", "aquarell")
        file = os.path.join(folder, "🔣️.json")
        if os.path.exists(file):
            source = open(file, encoding="utf-8").read()
        else:
            assert self.notes, "provenance notes"
            os.makedirs(folder, exist_ok=True)
            source = json.dumps({"$schema": "../../../../../🧬️schema/🎭️style/🔣️.json", "version": "semio.staffage-style/v1", "rendition": {"asset": self.asset, "style": "aquarell", "provenance": {"author": AUTHOR, "method": "handcrafted", "created": CREATED, "notes": self.notes}, "representations": {}, "volumes": {}}}, ensure_ascii=False, indent=2) + "\n"
        source = _set(source, ["rendition", "volumes"], scale, volume)
        if self.drawn:
            source = _set(source, ["rendition", "representations"], scale, representation)
        json.loads(source)
        open(file, "w", encoding="utf-8").write(source)
        print(f"{self.asset} 1:{scale}: " + ", ".join(f"{view} {len(shapes)}" for view, shapes in self.views.items()) + f", solids {len(self.solids)}")
