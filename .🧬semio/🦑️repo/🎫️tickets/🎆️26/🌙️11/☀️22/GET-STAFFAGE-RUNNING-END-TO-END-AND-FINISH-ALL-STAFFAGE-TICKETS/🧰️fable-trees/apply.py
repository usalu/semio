"""🌳 Writes the handcrafted volumes and drawings of the fig tree and the honey locust: apply.py <slug> <source asset json> <target asset json>.
Per asset (`SPEC`): the outermost foliage of each scale is set to the extent that `dimensions` states (the box of 1:200), the 1:500 crown solids are stated in the frame of the first leader segment and carried by their limb (skin weight 1) so that one `body` shape draws the crown as one outline in every pose, every foliage cluster and limb of 1:200, 1:100 and 1:50 becomes a `body` shape of its own solids, and the honey locust gets its leader spray moved up (at 1:500 the lower leader mass is the core spray alone and the upper one the two sprays of the last leader segment) and the two plan gaps of 1:500 closed, and four 1:500 masses thickened by 0.1 to 0.3 m (`grow`, found with search.py) so that no see-through island is left inside the foliage in elevation and front.
Only the lists that change are rewritten; every other byte of the asset stays."""
import json
import math
import re
import sys

import geo

SPEC = {
    "fig-tree": {
        "shift": {
            "500": {"m-main-4-b": (0.0608, 0, 0), "m-main-1-b": (-0.0658, 0, 0), "m-upper-2": (0, -0.0531, 0), "m-main-5-b": (0, 0, 0.0536), "m-main-2-b": (0, 0, -0.0091)},
            "100": {"cl-m4-4": (-0.07, 0, 0), "cl-m1-4": (0.0096, 0, 0), "cl-u2-2": (0, 0.0215, 0), "cl-m5-4": (0, 0, -0.0665), "cl-m2-4": (0, 0, 0.0665)},
            "50": {"cl-m4-4": (-0.06, 0, 0), "cl-m1-4": (0.06, 0, 0), "cl-u2-2": (0, 0.0298, 0), "cl-m5-4": (0, 0, 0.0142), "cl-m2-4": (0, 0, 0.0025)},
        },
    },
    "honey-locust": {
        "shift": {
            "500": {"m-main-3-b": (-0.0234, 0, 0), "m-main-1-b": (0.0145, 0, 0), "m-top-b": (0, 0.0275, 0), "m-main-4-b": (0, 0, 0.0805), "m-main-2-b": (0, 0, -0.0962)},
            "100": {"cl-m3-4": (-0.0644, 0, 0), "cl-m1-4": (0.0088, 0, 0), "cl-leader-top": (0, 0.0474, 0), "cl-m4-4": (0, 0, -0.0616), "cl-m2-4": (0, 0, 0.0616)},
            "50": {"cl-m3-4": (-0.0552, 0, 0), "cl-m1-4": (0.0552, 0, 0), "cl-leader-top": (0, -0.0033, 0), "cl-m4-4": (0, 0, -0.0528), "cl-m2-4": (0, 0, 0.0024)},
        },
        "spray": {"cluster": "cl-leader-high", "bone": "leader-3", "along": 0.95, "masses": {"m-top-a": (0, 2.0, 0.95), "m-top-b": (2, 3.5016, 1.5)}, "anchor": "tp-sun-6", "emitter": "th-tp-sun-6", "load": "wind-leader-3"},
        "close": {"m-main-4-a": 0.45, "m-main-2-a": 0.45},
        "grow": {"m-main-1-a": {1: 0.2, 2: 0.1}, "m-main-3-a": {2: 0.1}, "m-riser-2-a": {2: 0.3}, "m-riser-4-a": {1: 0.1}},
    },
}
CROWN_TEXT = {
    "en": " The crown solids are stated in the frame of the first leader segment and each is carried by its own limb (skin weight 1), so the one crown outline of the drawing is their projection in every pose.",
    "de": " Die Kronenkörper sind im Rahmen des ersten Abschnitts der Stammverlängerung angegeben und werden je von ihrem eigenen Ast getragen (Hautgewicht 1), so ist der eine Kronenumriss der Zeichnung in jeder Pose ihre Projektion.",
}
GEOMETRY_KEYS = ("d", "cx", "cy", "rx", "ry", "rotationDeg", "x0", "y0", "x1", "y1", "r0", "r1", "followTip")
DECODER = json.JSONDecoder()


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


def plain(match):
    """🔢 A number in exponent notation written out in decimals."""
    return f"{float(match.group(0)):.12f}".rstrip("0").rstrip(".")


def dumps(value):
    """🖨️ Compact JSON as the catalog writes it."""
    return re.sub(r"-?\d+(?:\.\d+)?e-?\d+", plain, json.dumps(value, ensure_ascii=False, separators=(",", ":")))


def rounded(values, digits=4):
    """🎯 Numbers rounded for the asset, whole numbers without a fraction."""
    return [int(v) if (v := round(x, digits)) == int(v) else v for x in values]


def members(solids, name):
    """🍃 The solids a drawn part names: the solid of its id, or the core and lobes of a cluster."""
    return [s for s in solids if s["id"] == name or (s["id"].startswith(name + "-") and re.fullmatch(r"core|l\d+", s["id"][len(name) + 1:]))]


def translate(solid, frame, world):
    """➡️ A solid moved by a world vector."""
    local = geo.direction_local(frame, world)
    transform = solid["transform"]
    transform["translation"] = rounded(transform["translation"][k] + local[k] for k in range(3))


def move_path(shape, dx, dy):
    """✍️ A texture path of absolute M and L commands moved in its plane."""
    numbers = iter(re.findall(r"-?[\d.]+", shape["d"]))
    shape["d"] = " ".join(f"{c} {round(float(next(numbers)) + dx, 4):g} {round(float(next(numbers)) + dy, 4):g}" for c in re.findall(r"[ML]", shape["d"]))


def move_marks(asset, frames, cluster, bone, world):
    """🖋️ The 1:50 texture marks of a cluster moved with it: local in the elevation, lateral and height in the front, ahead and lateral in the plan."""
    local = geo.direction_local(frames[bone], world)
    for view, (dx, dy) in {"elevation": (local[0], local[1]), "front": (world[2], world[1]), "plan": (world[0], world[2])}.items():
        for shape in asset["representations"]["50"]["geometry"][view]:
            if shape["id"].startswith(cluster + "-mark-"):
                assert shape["bone"] == bone and shape["kind"] == "path", shape["id"]
                move_path(shape, dx, dy)


def crown(asset, frames):
    """👑 The 1:500 crown: every solid but the stem in the frame of the first leader segment, carried by its limb, and one body shape per view."""
    body = asset["volumes"]["500"]["body"]
    home = frames["leader-1"]
    names = []
    for solid in body:
        if solid["id"] in ("root-flare", "trunk"):
            continue
        names.append(solid["id"])
        bone = solid["bone"]
        if bone == "leader-1":
            continue
        frame = frames[bone]
        if solid["kind"] == "capsule":
            for end in ("p0", "p1"):
                solid[end] = rounded(geo.to_local(home, geo.to_world(frame, solid[end])))
        else:
            half = math.radians(frame["angle"] - home["angle"]) / 2
            transform = solid["transform"]
            transform["rotation"] = rounded(geo.quat_multiply([0, 0, math.sin(half), math.cos(half)], transform.get("rotation", [0, 0, 0, 1])), 6)
            transform["translation"] = rounded(geo.to_local(home, geo.to_world(frame, transform["translation"])))
        solid["bone"] = "leader-1"
        solid["weights"] = [{"bone": bone, "weight": 1}]
    for view in ("elevation", "front", "plan"):
        shapes = asset["representations"]["500"]["geometry"][view]
        drawn = next(s for s in shapes if s["id"] == "crown")
        assert drawn["bone"] == "leader-1" and drawn["kind"] == "path"
        del drawn["d"]
        drawn["kind"], drawn["of"] = "body", names
    text = asset["volumes"]["500"]["decisions"][0]
    for language in ("en", "de"):
        text[language] += CROWN_TEXT[language]


def bodies(asset, scale):
    """🌿 Every drawn foliage cluster and limb of a scale as the body shape of its own solids."""
    solids = asset["volumes"][scale]["body"]
    for view in ("elevation", "front", "plan"):
        for shape in asset["representations"][scale]["geometry"][view]:
            if shape["role"] != "body" or shape["kind"] not in ("ellipse", "path", "capsule") or shape["id"] == "root-flare":
                continue
            named = members(solids, shape["id"])
            assert named and all(s["bone"] == shape["bone"] for s in named), (scale, view, shape["id"])
            for key in GEOMETRY_KEYS:
                shape.pop(key, None)
            shape["kind"], shape["of"] = "body", [s["id"] for s in named]


def main(slug, source, target):
    text = open(source, encoding="utf-8").read()
    asset = json.loads(text)["asset"]
    spec = SPEC[slug]
    frames = geo.rest_frames(asset)
    changed = [["volumes", s, "body"] for s in ("500", "200", "100", "50")] + [["representations", s, "geometry", v] for s in ("500", "200", "100", "50") for v in ("elevation", "front", "plan")] + [["volumes", "500", "decisions"]]
    for path in changed:
        a, b = span(text, 0, ["asset", *path])
        value = asset
        for key in path:
            value = value[key]
        if dumps(value) != text[a:b]:
            print("note: not byte-identical when rewritten unchanged:", path)
    for scale, moves in spec["shift"].items():
        for name, world in moves.items():
            named = members(asset["volumes"][scale]["body"], name)
            assert named, name
            for solid in named:
                translate(solid, frames[solid["bone"]], world)
            if scale == "50":
                move_marks(asset, frames, name, named[0]["bone"], world)
    if "spray" in spec:
        spray = spec["spray"]
        frame = frames[spray["bone"]]
        world = tuple(spray["along"] * frame["u"][k] for k in range(3))
        for scale in ("200", "100", "50"):
            named = members(asset["volumes"][scale]["body"], spray["cluster"])
            assert named and all(s["bone"] == spray["bone"] for s in named)
            for solid in named:
                translate(solid, frame, world)
        move_marks(asset, frames, spray["cluster"], spray["bone"], world)
        for name, (axis, along, radius) in spray["masses"].items():
            mass = next(s for s in asset["volumes"]["500"]["body"] if s["id"] == name)
            mass["radii"][axis], mass["transform"]["translation"][0] = radius, along
        anchor = next(i for i, a in enumerate(asset["anchors"]) if a["id"] == spray["anchor"])
        asset["anchors"][anchor]["x"] = round(asset["anchors"][anchor]["x"] + spray["along"], 4)
        changed.append(["anchors", anchor, "x"])
        for scale in ("500", "200", "100", "50"):
            index = next(i for i, s in enumerate(asset["volumes"][scale]["thermal"]) if s["id"] == spray["emitter"])
            emitter = asset["volumes"][scale]["thermal"][index]
            emitter["transform"]["translation"][0] = round(emitter["transform"]["translation"][0] + spray["along"], 4)
            changed.append(["volumes", scale, "thermal", index, "transform", "translation"])
        for p, pose in enumerate(asset["poses"]):
            for i, load in enumerate(pose["loads"]):
                if load["id"] == spray["load"]:
                    load["x"] = round(load["x"] + spray["along"] / 2, 4)
                    changed.append(["poses", p, "loads", i, "x"])
    for name, by in spec.get("close", {}).items():
        solid = next(s for s in asset["volumes"]["500"]["body"] if s["id"] == name)
        centre, _ = geo.ellipsoid_world(frames[solid["bone"]], solid)
        reach = math.hypot(centre[0], centre[2])
        translate(solid, frames[solid["bone"]], (-centre[0] / reach * by, 0, -centre[2] / reach * by))
        solid["radii"][0] = round(solid["radii"][0] + by, 4)
    for name, axes in spec.get("grow", {}).items():
        solid = next(s for s in asset["volumes"]["500"]["body"] if s["id"] == name)
        for axis, by in axes.items():
            solid["radii"][axis] = round(solid["radii"][axis] + by, 4)
    crown(asset, frames)
    for scale in ("200", "100", "50"):
        bodies(asset, scale)
    edits = []
    for path in changed:
        a, b = span(text, 0, ["asset", *path])
        value = asset
        for key in path:
            value = value[key]
        edits.append((a, b, dumps(value)))
    for a, b, new in sorted(edits, reverse=True):
        text = text[:a] + new + text[b:]
    assert json.loads(text)["asset"] == asset
    open(target, "w", encoding="utf-8").write(text)
    print(f"{slug}: {len(edits)} values written")


if __name__ == "__main__":
    main(*sys.argv[1:])
