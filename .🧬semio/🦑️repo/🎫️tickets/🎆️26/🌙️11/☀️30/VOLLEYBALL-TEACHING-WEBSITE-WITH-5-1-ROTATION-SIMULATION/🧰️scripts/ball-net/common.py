"""🧰️ Shared helpers of the ball and net generators: bilingual texts, rounding, radial meshes, asset and manifest writing.

Usage: imported by `ball.py` and `net.py`; `python3 ball.py`, `python3 net.py` write the catalog assets.
"""
import json
import math
import os
import tempfile

STAFFAGE = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage"
CATALOG = STAFFAGE + "/🗂️catalog"
OBJECTS = CATALOG + "/🪑️objects"
EXPORTS = ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"]
SCALES = (50, 100, 200, 500)
BANDS = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}


def T(en, de):
    """🌍️ A bilingual text."""
    return {"en": en, "de": de}


def R(value, digits=6):
    """🔢️ Rounds numbers, lists and dicts recursively."""
    if isinstance(value, float):
        rounded = float(f"{value:.6g}") if 0 < abs(value) < 1e-3 else round(value, digits)
        return 0.0 if rounded == 0 else rounded
    if isinstance(value, (list, tuple)):
        return [R(item, digits) for item in value]
    if isinstance(value, dict):
        return {key: R(item, digits) for key, item in value.items()}
    return value


def linspace(a, b, n):
    """📏️ n + 1 values from a to b."""
    return [a + (b - a) * i / n for i in range(n + 1)]


def box_mesh(point, nj, nk):
    """🧊️ The closed mesh of the image of a box: `point(j, k, t)` with t 0 (inner) or 1 (outer); coincident vertices are welded and collapsed faces dropped."""
    vertices, index, triangles = [], {}, []

    def vid(p):
        key = tuple(round(c, 6) + 0.0 for c in p)
        if key not in index:
            index[key] = len(vertices)
            vertices.append(list(key))
        return index[key]

    def tri(a, b, c):
        if len({a, b, c}) == 3:
            triangles.append([a, b, c])

    def face(get, np_, nq):
        for p in range(np_):
            for q in range(nq):
                a, b, c, d = get(p, q), get(p + 1, q), get(p + 1, q + 1), get(p, q + 1)
                tri(a, b, c)
                tri(a, c, d)

    face(lambda j, k: vid(point(j, k, 1)), nj, nk)
    face(lambda k, j: vid(point(j, k, 0)), nk, nj)
    face(lambda k, t: vid(point(nj, k, t)), nk, 1)
    face(lambda t, k: vid(point(0, k, t)), 1, nk)
    face(lambda t, j: vid(point(j, nk, t)), 1, nj)
    face(lambda j, t: vid(point(j, 0, t)), nj, 1)
    volume = sum(det3(vertices[a], vertices[b], vertices[c]) for a, b, c in triangles) / 6
    if volume < 0:
        triangles = [[a, c, b] for a, b, c in triangles]
    edges = {}
    for a, b, c in triangles:
        for e in ((a, b), (b, c), (c, a)):
            edges[e] = edges.get(e, 0) + 1
    bad = [e for e, n in edges.items() if n != 1 or edges.get((e[1], e[0]), 0) != 1]
    if bad:
        raise ValueError(f"mesh not closed: {len(bad)} edges")
    return vertices, triangles, abs(volume)


def det3(a, b, c):
    """🧮️ The triple product a · (b × c)."""
    return a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0])


def tri_area(a, b, c):
    """📐️ The area of a triangle."""
    u = [b[i] - a[i] for i in range(3)]
    v = [c[i] - a[i] for i in range(3)]
    n = (u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0])
    return 0.5 * math.sqrt(sum(x * x for x in n))


def write_asset(asset):
    """💾️ Writes `🪑️objects/<id>/🔣️.json` atomically."""
    folder = f"{OBJECTS}/{asset['id']}"
    os.makedirs(folder, exist_ok=True)
    document = {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": R(asset)}
    atomic(f"{folder}/🔣️.json", json.dumps(document, ensure_ascii=False, indent=1) + "\n")
    return f"{folder}/🔣️.json"


def atomic(path, text):
    """✍️ Replaces a file in one step."""
    handle, temporary = tempfile.mkstemp(dir=os.path.dirname(path), prefix=".tmp-")
    with os.fdopen(handle, "w", encoding="utf-8") as out:
        out.write(text)
    os.chmod(temporary, 0o644)
    os.replace(temporary, path)


def manifest_row(asset, power, analytics, distinction):
    """📋️ The manifest row of an asset."""
    return {
        "id": asset["id"],
        "category": asset["category"],
        "styles": ["realistic"],
        "title": asset["title"],
        "heightM": asset["dimensions"]["heightM"],
        "widthM": asset["dimensions"]["widthM"],
        "powerW": power,
        "poses": [pose["id"] for pose in asset["poses"] if not pose.get("key")],
        "clips": [clip["id"] for clip in asset["clips"]],
        "representations": {str(s): asset["representations"][str(s)]["status"] for s in SCALES},
        "symbols": [symbol["id"] for symbol in asset["symbols"]],
        "analytics": analytics,
        "exports": EXPORTS,
        "distinction": distinction,
        "completion": asset["completion"],
    }
