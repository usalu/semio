"""🧊️ Writes `rendition.volumes["50"]` of the six manga renditions from the hand-modelled solid sheets `🧰️manga-volumes-<slug>.py`.

Every sheet types its solids by hand in grounded rest-pose metres (x ahead, y up, z left of the asset). This tool only changes the frame: each solid gets the
`transform` that carries it into the rest frame of the bone it is bound to (frames from the real rig solver through `🧰️manga-eval.ts`), rounds and serialises.
The rest of the rendition file is kept as it is.

Usage: python3 🧰️manga-volumes-author.py [--draft <dir>] [slug ...]   (`--draft` writes copies of the rendition files there instead of the catalog)
"""
import copy
import glob
import json
import math
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
STAFFAGE = os.path.normpath(os.path.join(HERE, "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage"))
ASSETS = {"standing-adult": "👤️humans", "apple-tree": "🌳️vegetation", "domestic-cat": "🐕️animals", "cafe-chair": "🛋️furniture", "city-car": "🚜️vehicles", "street-lamp": "🪑️objects"}
TONES = {"black": 0.04, "tone-dark": 0.5, "tone-light": 0.8, "white": 1.0}
VERTICAL = [0.70711, 0, 0, 0.70711]
AHEAD = [0.5, 0.5, 0.5, 0.5]


def text(en, de):
    return {"en": en, "de": de}


def multiply(a, b):
    return [[sum(a[i][k] * b[k][j] for k in range(3)) for j in range(3)] for i in range(3)]


def apply(m, p):
    return [sum(m[i][k] * p[k] for k in range(3)) for i in range(3)]


def turn(axis, deg):
    """🔄️ The rotation matrix about one world axis."""
    c, s = math.cos(math.radians(deg)), math.sin(math.radians(deg))
    return {"x": [[1, 0, 0], [0, c, -s], [0, s, c]], "y": [[c, 0, s], [0, 1, 0], [-s, 0, c]], "z": [[c, -s, 0], [s, c, 0], [0, 0, 1]]}[axis]


def quaternion(m):
    """🧭️ The unit quaternion [x, y, z, w] of a rotation matrix."""
    t = m[0][0] + m[1][1] + m[2][2]
    if t > 0:
        s = math.sqrt(t + 1) * 2
        q = [(m[2][1] - m[1][2]) / s, (m[0][2] - m[2][0]) / s, (m[1][0] - m[0][1]) / s, s / 4]
    elif m[0][0] > m[1][1] and m[0][0] > m[2][2]:
        s = math.sqrt(1 + m[0][0] - m[1][1] - m[2][2]) * 2
        q = [s / 4, (m[0][1] + m[1][0]) / s, (m[0][2] + m[2][0]) / s, (m[2][1] - m[1][2]) / s]
    elif m[1][1] > m[2][2]:
        s = math.sqrt(1 + m[1][1] - m[0][0] - m[2][2]) * 2
        q = [(m[0][1] + m[1][0]) / s, s / 4, (m[1][2] + m[2][1]) / s, (m[0][2] - m[2][0]) / s]
    else:
        s = math.sqrt(1 + m[2][2] - m[0][0] - m[1][1]) * 2
        q = [(m[0][2] + m[2][0]) / s, (m[1][2] + m[2][1]) / s, s / 4, (m[1][0] - m[0][1]) / s]
    n = math.sqrt(sum(v * v for v in q))
    return [v / n for v in q]


def rounded(value, digits=5):
    if isinstance(value, float):
        r = round(value, digits)
        return 0 if r == 0 else r
    if isinstance(value, (list, tuple)):
        return [rounded(v, digits) for v in value]
    if isinstance(value, dict):
        return {k: rounded(v, digits) for k, v in value.items()}
    return value


class Model:
    """🗿️ The hand-modelled solids of one asset, typed in grounded rest-pose metres."""

    def __init__(self, slug, frames, lift, materials):
        self.slug, self.frames, self.lift, self.materials, self.solids, self.material = slug, frames, lift, materials, [], materials[0]

    def put(self, id, bone, swatch, kind, fields, centre=(0, 0, 0), rot=(), role="body", material=None, weights=None, flags=(), repeat=None):
        """➕️ One solid; `repeat` is `(count, axis, radians)` about the origin of the bone."""
        fields = {**fields, **({"repeat": {"count": repeat[0], "rotationAxis": list(repeat[1]), "rotationRad": repeat[2], "origin": [0, 0, 0]}} if repeat else {})}
        self.solids.append({"id": id, "bone": bone, "swatch": swatch, "kind": kind, "fields": fields, "centre": list(centre), "rot": list(rot), "role": role, "material": material or self.material, "weights": weights, "flags": list(flags)})
        return self.solids[-1]

    def box(self, id, bone, swatch, centre, size, r=0.0, rot=(), **kw):
        """📦️ A box: centre, size along x, y, z, optional edge radius and turns `(axis, degrees)` applied in order."""
        return self.put(id, bone, swatch, "box", {"size": list(size), **({"cornerRadius": r} if r else {})}, centre, rot, **kw)

    def ball(self, id, bone, swatch, centre, radii, rot=(), **kw):
        """🥚️ An ellipsoid: centre and semi-axes along x, y, z."""
        return self.put(id, bone, swatch, "ellipsoid", {"radii": list(radii)}, centre, rot, **kw)

    def cap(self, id, bone, swatch, p0, p1, r0, r1, lateral=None, **kw):
        """💊️ A capsule or, with one radius 0, a spike."""
        return self.put(id, bone, swatch, "capsule", {"p0": list(p0), "p1": list(p1), "r0": r0, "r1": r1, **({"lateralScale": lateral} if lateral else {})}, **kw)

    def rev(self, id, bone, swatch, origin, axis, profile, lateral=None, sweep=None, **kw):
        """🏺️ A profile of (axial, radial) turned about an axis."""
        n = math.sqrt(sum(v * v for v in axis))
        return self.put(id, bone, swatch, "revolve", {"profile": [list(p) for p in profile], "axis": [v / n for v in axis], "origin": list(origin), **({"lateralScale": lateral} if lateral else {}), **({"sweepRad": sweep} if sweep else {})}, **kw)

    def ext(self, id, bone, swatch, plane, profile, start, end, taper=None, holes=None, centre=(0, 0, 0), rot=(), **kw):
        """🔪️ A polygon pushed through: plane `side` (x, y) along z, `front` (y, z) along x, `top` (z, x) along y."""
        fields = {"profile": [list(p) for p in profile], "plane": {"side": "xy", "front": "yz", "top": "zx"}[plane], "from": start, "to": end}
        if taper:
            fields["taperTo"] = list(taper)
        if holes:
            fields["holes"] = [[list(p) for p in hole] for hole in holes]
        return self.put(id, bone, swatch, "extrude", fields, centre, rot, **kw)

    def loft(self, id, bone, swatch, along, sections, exponent=None, caps=(True, True), **kw):
        """🥖️ Sections `(x, y, z, r1, r2[, exponent])` joined: along `y` r1 is the half depth (x) and r2 the half width (z); along `x` r1 is the half height (y) and r2 the half width (z); along `z` r1 is the half depth (x) and r2 the half height (y)."""
        rotation = {"y": VERTICAL, "x": AHEAD, "z": None}[along]
        out = []
        for s in sections:
            section = {"at": [s[0], s[1], s[2]], "rx": s[3], "ry": s[4]}
            e = s[5] if len(s) > 5 else exponent
            if e:
                section["exponent"] = e
            if rotation:
                section["rotation"] = rotation
            out.append(section)
        return self.put(id, bone, swatch, "loft", {"sections": out, "capStart": caps[0], "capEnd": caps[1]}, **kw)

    def mirror(self, solid, id, bone, weights=None):
        """🪞️ The same solid on the other side of the sagittal plane."""
        m = copy.deepcopy(solid)
        m["id"], m["bone"], m["weights"] = id, bone, weights
        f = m["fields"]
        m["centre"][2] *= -1
        m["rot"] = [(a, -d if a in "xy" else d) for a, d in m["rot"]]
        if m["kind"] == "capsule":
            f["p0"][2] *= -1
            f["p1"][2] *= -1
        elif m["kind"] == "revolve":
            f["origin"][2] *= -1
            f["axis"][2] *= -1
        elif m["kind"] == "loft":
            for s in f["sections"]:
                s["at"][2] *= -1
        elif m["kind"] == "extrude":
            if f["plane"] == "xy":
                f["from"], f["to"] = -f["to"], -f["from"]
                if "taperTo" in f:
                    f["taperTo"] = f["taperTo"][::-1]
            else:
                k = 1 if f["plane"] == "yz" else 0
                flip = lambda ring: [[-p[0], p[1]] if k == 0 else [p[0], -p[1]] for p in ring][::-1]
                f["profile"] = flip(f["profile"])
                if "holes" in f:
                    f["holes"] = [flip(h) for h in f["holes"]]
        self.solids.append(m)
        return m

    def serialise(self):
        out, seen = [], set()
        for s in self.solids:
            if s["id"] in seen:
                raise SystemExit(f"{self.slug}: duplicate solid {s['id']}")
            seen.add(s["id"])
            if s["bone"] not in self.frames:
                raise SystemExit(f"{self.slug}: unknown bone {s['bone']} of {s['id']}")
            if s["material"] not in self.materials:
                raise SystemExit(f"{self.slug}: unknown material {s['material']} of {s['id']}")
            frame = self.frames[s["bone"]]
            inverse = [frame["u"], frame["v"], frame["w"]]
            own = [[1, 0, 0], [0, 1, 0], [0, 0, 1]]
            for axis, deg in s["rot"]:
                own = multiply(turn(axis, deg), own)
            rotation = quaternion(multiply(inverse, own))
            translation = apply(inverse, [s["centre"][0] - frame["o"][0] - self.lift[0], s["centre"][1] - frame["o"][1] - self.lift[1], s["centre"][2] - frame["o"][2]])
            transform = {}
            if any(abs(v) > 1e-6 for v in translation):
                transform["translation"] = translation
            if abs(abs(rotation[3]) - 1) > 1e-9:
                transform["rotation"] = rotation
            solid = {"id": s["id"], "kind": s["kind"], "bone": s["bone"], "material": s["material"], "role": s["role"], "tone": TONES[s["swatch"]], "swatch": s["swatch"]}
            if s["weights"]:
                solid["weights"] = [{"bone": b, "weight": w} for b, w in s["weights"]]
            for flag in s["flags"]:
                solid[flag] = True
            solid.update(s["fields"])
            if transform:
                solid["transform"] = transform
            out.append(rounded(solid))
        return out


def dump(value, indent=0):
    """🧾️ JSON with one shape or solid per line, like the 2D author tool writes it."""
    pad = "  " * indent
    if isinstance(value, dict) and ("kind" in value and "bone" in value or set(value) == {"en", "de"} and len(json.dumps(value, ensure_ascii=False)) < 140 or all(not isinstance(v, (dict, list)) for v in value.values())):
        return json.dumps(value, ensure_ascii=False)
    if isinstance(value, dict):
        return "{\n" + ",\n".join(f"{pad}  {json.dumps(key, ensure_ascii=False)}: {dump(item, indent + 1)}" for key, item in value.items()) + f"\n{pad}}}"
    if isinstance(value, list) and value and isinstance(value[0], dict):
        return "[\n" + ",\n".join(f"{pad}  {dump(item, indent + 1)}" for item in value) + f"\n{pad}]"
    return json.dumps(value, ensure_ascii=False)


def frames_of(slug):
    path = os.path.join(HERE, "🗑️generated/manga-eval", f"{slug}.json")
    if not os.path.exists(path):
        bun = sorted(glob.glob(os.path.join(STAFFAGE, "../../../.cache/b/t/m/bun/*/bun")) + glob.glob(os.path.expanduser("~/Library/Caches/semio/runtimes/bun/*/bun")))
        subprocess.run([bun[0], os.path.join(HERE, "🧰️manga-eval.ts"), slug], check=True, capture_output=True)
    data = json.load(open(path))
    return data["frames"], data["lift"]


def main():
    args = sys.argv[1:]
    draft = None
    if "--draft" in args:
        draft = args[args.index("--draft") + 1]
        args = [a for i, a in enumerate(args) if a != "--draft" and (i == 0 or args[i - 1] != "--draft")]
    for slug, category in ASSETS.items():
        sheet = os.path.join(HERE, f"🧰️manga-volumes-{slug}.py")
        if (args and slug not in args) or not os.path.exists(sheet):
            continue
        folder = os.path.join(STAFFAGE, "🗂️catalog", category, slug)
        asset = json.load(open(os.path.join(folder, "🔣️.json")))["asset"]
        frames, lift = frames_of(slug)
        model = Model(slug, frames, lift, [m["id"] for m in asset["materials"]])
        scope = {"text": text, "math": math}
        exec(compile(open(sheet).read(), sheet, "exec"), scope)
        scope["model"](model)
        path = os.path.join(folder, "🎭️styles/manga/🔣️.json")
        document = json.load(open(path))
        document["rendition"]["volumes"] = {"50": {"status": "authored", "denominator": 50, "body": model.serialise(), "decisions": scope["DECISIONS"]}}
        target = path if draft is None else os.path.join(draft, f"{slug}.json")
        os.makedirs(os.path.dirname(target), exist_ok=True)
        open(target, "w").write(dump(document) + "\n")
        print("volumes", slug, len(model.solids), "solids ->", target)


main()
