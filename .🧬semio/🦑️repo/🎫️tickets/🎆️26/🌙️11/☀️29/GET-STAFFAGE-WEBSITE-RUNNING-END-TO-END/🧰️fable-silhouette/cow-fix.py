"""🐄 Hand fix of the dairy cow drawings against its body, edited in place as text so that every other byte of the asset stays: far fore dewclaws and far point of the elbow in the 1:50 elevation, two claws per hoof in the 1:50 and 1:100 plan and for the far fore hoof of the 1:50 front view, the croup patch of the front view as the body strap at 1:50 and 1:100. usage: cow-fix.py <asset json> <backup json>"""
import json
import math
import shutil
import sys

DECODER = json.JSONDecoder()
HALF = [0.5, 0.5, 0.5, 0.5]


def skip(text, i):
    """⏭️ Index of the first character at or after i that is not white space."""
    while text[i] in " \t\r\n":
        i += 1
    return i


def span(text, start, path):
    """🔎 Start and end of the value that `path` (keys and list indices) reaches from the value starting at `start`."""
    start = skip(text, start)
    if not path:
        return start, DECODER.raw_decode(text, start)[1]
    i, index = skip(text, start + 1), 0
    while True:
        if text[start] == "{":
            key, i = DECODER.raw_decode(text, i)
            i = skip(text, skip(text, i) + 1)
        else:
            key = index
        if key == path[0]:
            return span(text, i, path[1:])
        i = skip(text, DECODER.raw_decode(text, i)[1])
        if text[i] != ",":
            raise KeyError(path)
        i, index = skip(text, i + 1), index + 1


def block(text, at, shape):
    """🧱 A shape as text, indented like the list element that starts at `at`."""
    indent = " " * (at - text.rfind("\n", 0, at) - 1)
    return json.dumps(shape, indent=2, ensure_ascii=False).replace("\n", "\n" + indent)


def ellipsoid(solid, steps=9):
    """🥚 Loft sections of an axis-aligned ellipsoid along bone u."""
    (cu, cv, cw), (a, b, c) = solid["transform"]["translation"], solid["radii"]
    out = []
    for j in range(steps):
        t = math.radians(10 + 160 * j / (steps - 1))
        out.append({"at": [round(cu - a * math.cos(t), 5), cv, cw], "rx": round(b * math.sin(t), 5), "ry": round(c * math.sin(t), 5), "rotation": HALF, "exponent": 2})
    return out


def main(path, backup):
    text = open(path, encoding="utf-8").read()
    shutil.copyfile(path, backup)
    asset = json.loads(text)["asset"]
    edits = []

    def drawn(scale, view):
        return asset["representations"][scale]["geometry"][view]

    def body(scale, name):
        return next(s for s in asset["volumes"][scale]["body"] if s["id"] == name)

    def place(scale, view, name, shapes, keep):
        index = next(i for i, s in enumerate(drawn(scale, view)) if s["id"] == name)
        a, b = span(text, 0, ["asset", "representations", scale, "geometry", view, index])
        edits.append((b if keep else a, b, (",\n" + " " * (a - text.rfind("\n", 0, a) - 1) if keep else "") + (",\n" + " " * (a - text.rfind("\n", 0, a) - 1)).join(block(text, a, s) for s in shapes)))

    pastern = next(s for s in drawn("50", "elevation") if s["id"] == "far-fore-pastern")
    look = {k: pastern[k] for k in ("bone", "role", "z", "filled", "tone", "region")}
    place("50", "elevation", "far-fore-pastern", [{"id": f"far-fore-dewclaw-{side}", **look, "kind": "loft", "sections": ellipsoid(body("50", f"far-fore-dewclaw-{side}"))} for side in ("inner", "outer")], True)
    forearm = next(s for s in drawn("50", "elevation") if s["id"] == "far-forearm")
    look = {k: forearm[k] for k in ("bone", "role", "z", "filled", "tone", "region")}
    place("50", "elevation", "far-forearm", [{"id": "far-olecranon", **look, "kind": "loft", "sections": ellipsoid(body("50", "far-olecranon"))}], True)
    legs = ("near-fore", "near-hind", "far-fore", "far-hind")
    for scale, view, leg in [(scale, "plan", leg) for scale in ("50", "100") for leg in legs] + [("50", "front", "far-fore")]:
        hoof = next(s for s in drawn(scale, view) if s["id"] == f"{leg}-hoof")
        look = {k: v for k, v in hoof.items() if k not in ("id", "sections")}
        place(scale, view, f"{leg}-hoof", [{"id": f"{leg}-claw-{side}", **look, "sections": body(scale, f"{leg}-claw-{side}")["sections"]} for side in ("inner", "outer")], False)
    for scale, reach in (("50", 1.0), ("100", 0.21)):
        patch = next(s for s in drawn(scale, "front") if s["id"] == "patch-rump")
        look = {k: v for k, v in patch.items() if k not in ("kind", "points", "closed")}
        place(scale, "front", "patch-rump", [{**look, "kind": "loft", "sections": [s for s in body(scale, "patch-croup")["sections"] if abs(s["at"][2]) <= reach]}], False)
    for a, b, new in sorted(edits, reverse=True):
        text = text[:a] + new + text[b:]
    json.loads(text)
    open(path, "w", encoding="utf-8").write(text)
    print(f"{len(edits)} edits, {len(text)} characters")


main(*sys.argv[1:])
