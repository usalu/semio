"""🪵 The modelling board of the aquarell 3D volumes: shorthand for the six solid kinds and the writer that sets `rendition.volumes["50"]` of one aquarell rendition file (every number is placed by hand in the sheets `🧰️aquarell-volumes-<asset>.py`; the board only spells the JSON).

Frames: metres in the rest frame of `bone`, u along the bone, v its normal in the sagittal plane, w lateral (left +).
"""
import json, math, os

CATALOG = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/"
LIMB = [0.5, 0.5, 0.5, 0.5]
FLAT = [0.70711, 0, 0, 0.70711]
CROSS = [0.70711, 0, 0.70711, 0]
MARK = ',\n    "volumes": '


def r(x):
    return round(x, 5)


def base(id, kind, bone, material, swatch, role, tone, extra):
    solid = {"id": id, "kind": kind, "bone": bone, "material": material, "role": role, "tone": tone, "swatch": swatch}
    for key in ("weights", "transform", "repeat", "texture", "slender", "sheet", "lateralScale", "sweepRad", "taperTo", "holes", "cornerRadius"):
        if extra.get(key) is not None:
            solid[key] = extra.pop(key)
        else:
            extra.pop(key, None)
    assert not extra, extra
    return solid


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
    k = "uvw".index(axis)
    q = [0, 0, 0, math.cos(h)]
    q[k] = math.sin(h)
    return q


def blob(id, bone, material, swatch, at, radii, role="body", tone=0.5, q=None, **extra):
    """🫧 A soft ellipsoid at `at` with the semi-axes along u, v, w, optionally turned."""
    solid = base(id, "ellipsoid", bone, material, swatch, role, tone, extra)
    solid["radii"] = [r(c) for c in radii]
    solid["transform"] = move(at, q)
    return solid


def stroke(id, bone, material, swatch, p0, p1, r0, r1, role="body", tone=0.5, **extra):
    """🖌️ One brush stroke: a capsule from p0 to p1."""
    solid = base(id, "capsule", bone, material, swatch, role, tone, extra)
    solid.update(p0=[r(c) for c in p0], p1=[r(c) for c in p1], r0=r(r0), r1=r(r1))
    return solid


def soft(id, bone, material, swatch, sections, role="body", tone=0.5, limb=True, rot=None, caps=True, **extra):
    """🪶 A soft body: a loft through the hand-placed sections (u, v, w, rx, ry[, exponent]); a `limb` runs along u, every section turned so rx is the half depth along v and ry the half width along w; `rot` turns the sections otherwise (FLAT: a body rising along v, rx along u, ry along w; CROSS: a body running along u, rx the half width along w, ry the half height along v)."""
    solid = base(id, "loft", bone, material, swatch, role, tone, extra)
    out = []
    for s in sections:
        section = {"at": [r(s[0]), r(s[1]), r(s[2])], "rx": r(s[3]), "ry": r(s[4])}
        if len(s) > 5 and s[5] is not None: section["exponent"] = s[5]
        if len(s) > 6: section["rotation"] = [r(c) for c in s[6]]
        elif rot: section["rotation"] = [r(c) for c in rot]
        elif limb: section["rotation"] = LIMB
        out.append(section)
    solid.update(sections=out, capStart=caps, capEnd=caps)
    return solid


def slab(id, bone, material, swatch, size, at, role="body", tone=0.5, round=0.0, q=None, **extra):
    """🧱 A box with softened edges."""
    solid = base(id, "box", bone, material, swatch, role, tone, extra)
    solid["size"] = [r(c) for c in size]
    if round: solid["cornerRadius"] = r(round)
    solid["transform"] = move(at, q)
    return solid


def lathe(id, bone, material, swatch, profile, axis, origin, role="body", tone=0.5, **extra):
    """🏺 A profile of [axial, radial] turned about an axis."""
    solid = base(id, "revolve", bone, material, swatch, role, tone, extra)
    solid.update(profile=[[r(a), r(b)] for a, b in profile], axis=axis, origin=[r(c) for c in origin])
    return solid


def cut(id, bone, material, swatch, profile, plane, lo, hi, role="body", tone=0.5, **extra):
    """✂️ A hand-drawn outline pushed through a thickness (plane xy: (u, v) along w; yz: (v, w) along u; zx: (w, u) along v)."""
    solid = base(id, "extrude", bone, material, swatch, role, tone, extra)
    solid.update(profile=[[r(a), r(b)] for a, b in profile], plane=plane)
    solid["from"], solid["to"] = r(lo), r(hi)
    return solid


def write(path, body, decisions):
    """💾 Sets `rendition.volumes["50"]` of the aquarell rendition of the asset at `path` (category/slug), one solid per line, leaving the rest of the file as it is."""
    ids = [s["id"] for s in body]
    assert len(ids) == len(set(ids)), [i for i in ids if ids.count(i) > 1]
    file = CATALOG + path + "/🎭️styles/aquarell/🔣️.json"
    text = open(file, encoding="utf-8").read()
    if MARK in text: text = text[: text.index(MARK)] + "\n  }\n}\n"
    tail = "\n  }\n}\n"
    assert text.endswith(tail), repr(text[-40:])
    lines = ",\n".join("          " + json.dumps(s, ensure_ascii=False) for s in body)
    notes = ",\n".join(f'          "{k}": ' + json.dumps(decisions[k], ensure_ascii=False) for k in ("essence", "proportions", "simplified", "omitted"))
    volume = '{\n      "50": {\n        "status": "authored",\n        "denominator": 50,\n        "body": [\n' + lines + '\n        ],\n        "decisions": {\n' + notes + "\n        }\n      }\n    }"
    text = text[: -len(tail)] + MARK + volume + tail
    json.loads(text)
    open(file, "w", encoding="utf-8").write(text)
    print(path, len(body), "solids")


def frames_of(asset):
    """🦴 The rest frames of the bones of an asset (from `bun 🧰️aquarell-frames.ts 🗑️generated/aq-frames.json`), to carry a point placed in the world into the frame of its bone."""
    here = os.path.dirname(os.path.abspath(__file__))
    return {bone: entry["frame"] for bone, entry in json.load(open(os.path.join(here, "🗑️generated", "aq-frames.json"), encoding="utf-8"))[asset].items()}


def local(frame, point):
    """📍 A world point (x ahead, y up, z left) in the frame of a bone."""
    d = [point[k] - frame["o"][k] for k in range(3)]
    return [sum(d[k] * frame[axis][k] for k in range(3)) for axis in "uvw"]


def cloud(id, frames, bone, material, swatch, centre, radii, role="body", tone=0.5, tilt=0.0, **extra):
    """☁️ A wash cloud placed in the world: an ellipsoid at the world point `centre` with the semi-axes along world x, y, z (tilted by `tilt` degrees in the side elevation), carried into the frame of its bone (a bone that lies in the sagittal plane)."""
    frame = frames[bone]
    assert abs(frame["w"][2] - 1) < 1e-6, bone
    angle = math.degrees(math.atan2(frame["u"][1], frame["u"][0]))
    return blob(id, bone, material, swatch, local(frame, centre), radii, role=role, tone=tone, q=turn("w", tilt - angle), **extra)


def rim(centre, radii, direction, depth=0.0):
    """🍎 The point on the surface of a cloud (centre, radii) in a hand-chosen direction, sunk by `depth`."""
    n = math.sqrt(sum(c * c for c in direction))
    return [centre[k] + radii[k] * direction[k] / n * (1 - depth) for k in range(3)]


def brush(sections, start=True, end=True):
    """🖌️ Rounds the ends of hand-placed limb sections (u, v, w, rx, ry) like a loaded brush tip, the same tip the 2D drawing board gives its soft bodies."""
    tip = [(0.345, 0.31), (0.273, 0.66), (0.164, 0.89)]
    out = list(sections)
    if start:
        u, v, w, rx, ry = sections[0][:5]
        out = [(u - k * rx, v, w, rx * s, ry * s) + tuple(sections[0][5:]) for k, s in tip] + out
    if end:
        u, v, w, rx, ry = sections[-1][:5]
        out = out + [(u + k * rx, v, w, rx * s, ry * s) + tuple(sections[-1][5:]) for k, s in reversed(tip)]
    return out
