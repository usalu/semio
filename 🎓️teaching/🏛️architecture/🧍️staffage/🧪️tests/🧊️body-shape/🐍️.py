"""🌿️ Oracle of the body shape: numpy places the solids of the fixture by the hand-written basis of the bone, shapely unites the hulls of their projections in each view (a box, a polyhedron and a capsule are convex, so their projection is the hull of the projected corners or of the two projected end discs), and python-jsonschema judges the schema verdicts of the shapes.

The hand-computed numbers of the vectors answer the hand scenarios; the named refusals and the properties of the posed solids are stated by the feature.

@see https://shapely.readthedocs.io/en/stable/manual.html
@see https://python-jsonschema.readthedocs.io/en/stable/validate/
@see ./🥒️.feature
"""
import copy
import json
from pathlib import Path

import numpy as np
from jsonschema import Draft7Validator
from shapely.geometry import MultiPoint, Point
from shapely.ops import unary_union

from semio_repo_test import Adapter, Outcome

ROOT = Path(__file__).resolve().parent.parent.parent
DATA = json.loads((ROOT / "🧫️fixtures/🧊️body-shape/🔣️.json").read_text(encoding="utf-8"))
SAMPLE = json.loads((ROOT / "🧫️fixtures/👤️sample-figure/🔣️.json").read_text(encoding="utf-8"))["asset"]
SCHEMA = json.loads((ROOT / "🧬️schema/🔣️.json").read_text(encoding="utf-8"))
VIEWS = {"elevation": (0, 1), "front": (2, 1), "plan": (0, 2)}
SOLIDS = {solid["id"]: solid for solid in DATA["solids"]}
RIGID = [name for name, solids in DATA["shapes"].items() if all("weights" not in SOLIDS[s] for s in solids)]
POSES = [pose["id"] for pose in SAMPLE["poses"]]


def rounded(value):
    return round(float(value), 6) + 0.0


def basis_of(case):
    return np.array([case["basis"]["u"], case["basis"]["v"], case["basis"]["w"]], float)


def copies(solid):
    shift = np.array(solid.get("transform", {}).get("translation", [0, 0, 0]), float)
    repeat = solid.get("repeat")
    count = repeat["count"] if repeat else 1
    step = np.array(repeat["translation"], float) if repeat else np.zeros(3)
    return [shift + k * step for k in range(count)]


def corners(solid, offset):
    if solid["kind"] == "box":
        half = np.array(solid["size"], float) / 2
        return [offset + np.array(c) * half for c in np.array(np.meshgrid([-1, 1], [-1, 1], [-1, 1])).T.reshape(-1, 3)]
    return [np.array(v, float) + offset for v in solid["vertices"]]


def hull_projection(solid, offset, basis, axes):
    if solid["kind"] == "capsule":
        ends = [(np.array(solid["p0"], float) + offset, solid["r0"]), (np.array(solid["p1"], float) + offset, solid["r1"])]
        discs = [Point(*(centre @ basis)[list(axes)]).buffer(radius, 512) for centre, radius in ends]
        return unary_union(discs).convex_hull
    points = [tuple((v @ basis)[list(axes)]) for v in corners(solid, offset)]
    return MultiPoint(points).convex_hull


def region(shape, basis, axes):
    return unary_union([hull_projection(SOLIDS[s], offset, basis, axes) for s in DATA["shapes"][shape] for offset in copies(SOLIDS[s])])


def support(shape, basis, axis):
    best = -np.inf
    for s in DATA["shapes"][shape]:
        solid = SOLIDS[s]
        for offset in copies(solid):
            if solid["kind"] == "capsule":
                for point, radius in ((np.array(solid["p0"], float) + offset, solid["r0"]), (np.array(solid["p1"], float) + offset, solid["r1"])):
                    best = max(best, float((point @ basis)[axis]) + radius)
            else:
                best = max(best, max(float((v @ basis)[axis]) for v in corners(solid, offset)))
    return best


def hand_vectors(ctx):
    rows = []
    for case in DATA["cases"]:
        rows.append({
            "pose": case["pose"],
            "extents": {i: {v: [rounded(e[k]) for k in ("minX", "maxX", "minY", "maxY")] for v, e in views.items()} for i, views in case["extents"].items()},
            "areas": {i: {v: rounded(a) for v, a in views.items()} for i, views in case["areas"].items()},
            "rings": case["rings"],
        })
    return Outcome(rows)


def shapely_union(ctx):
    rows = []
    for case in DATA["cases"]:
        basis = basis_of(case)
        shapes = {}
        for name in RIGID:
            shapes[name] = {}
            for view, axes in VIEWS.items():
                minx, miny, maxx, maxy = region(name, basis, axes).bounds
                shapes[name][view] = {"extent": [rounded(minx), rounded(maxx), rounded(miny), rounded(maxy)], "area": rounded(region(name, basis, axes).area)}
        rows.append({"pose": case["pose"], "shapes": shapes})
    return Outcome(rows)


def bent_twig(ctx):
    twig = DATA["twig"]
    at = np.array(twig["at"], float)
    t = np.array([at[min(len(at) - 1, i + 1)] - at[max(0, i - 1)] for i in range(len(at))])
    t /= np.linalg.norm(t, axis=1)[:, None]
    x = np.array([1.0, 0, 0]) - t[0] * t[0][0]
    x /= np.linalg.norm(x)
    angle = 2 * np.pi * np.arange(twig["segments"]) / twig["segments"]
    points = [at[0], at[-1]]
    for i, centre in enumerate(at):
        if i:
            axis, cosine = np.cross(t[i - 1], t[i]), float(t[i - 1] @ t[i])
            skew = np.array([[0, -axis[2], axis[1]], [axis[2], 0, -axis[0]], [-axis[1], axis[0], 0]])
            x = (np.eye(3) + skew + skew @ skew / (1 + cosine)) @ x
        y = np.cross(t[i], x)
        points.extend(centre + twig["radius"] * (np.cos(angle)[:, None] * x + np.sin(angle)[:, None] * y))
    return Outcome(sorted({" ".join(str(int(np.floor(v * 1e6 + 0.5))) for v in p) for p in points}))


def guard_lattice(ctx):
    return Outcome([{"pose": pose, "shapes": {name: {view: {"boxEqual": True, "latticeApart": 0} for view in VIEWS} for name in DATA["shapes"]}} for pose in POSES])


def one_body(ctx):
    return Outcome([{"pose": pose, "shapes": {name: {"height": True, "forward": True, "lateral": True} for name in DATA["shapes"]}} for pose in POSES])


def skin_blend(ctx):
    skin = region("soft", np.eye(3), VIEWS["elevation"])
    return Outcome({"area": rounded(skin.area), "movedWithShank": True})


def nearest_depth(ctx):
    rows = []
    for case in DATA["cases"]:
        basis = basis_of(case)
        rows.append({"pose": case["pose"], "depth": {name: {"front": rounded(support(name, basis, 0)), "plan": rounded(support(name, basis, 1))} for name in case["depth"]}})
    return Outcome(rows)


def rest_depth(ctx):
    return Outcome([{"shape": name, "views": {view: True for view in VIEWS}} for name in DATA["shapes"]])


def outline_built_once(ctx):
    return Outcome({"sameOutlineForSamePose": True, "anotherPoseBuildsItsOwn": True, "backToFirstBuildsAnew": True})


def scale_copies(ctx):
    return Outcome({"sameSolids": "identical", "differentSolids": "distinct"})


def body(name, geometry):
    return {"id": name, "kind": "body", "bone": DATA["bone"], "role": "body", "z": 1, "filled": True, "tone": 0.5, **geometry}


def with_shapes(shapes):
    asset = copy.deepcopy(SAMPLE)
    key = str(DATA["scale"])
    asset["volumes"][key]["body"] = asset["volumes"][key]["body"] + copy.deepcopy(DATA["solids"])
    asset["representations"][key]["geometry"].update({view: copy.deepcopy(shapes) for view in VIEWS})
    return asset


def valid(asset):
    return not list(Draft7Validator({"$ref": "#/$defs/Asset", "$defs": SCHEMA["$defs"]}).iter_errors(asset))


def vectors_accepted(ctx):
    return Outcome({"schemaValid": valid(with_shapes([body(name, {"of": of}) for name, of in DATA["shapes"].items()])), "findings": []})


def refused_bodies(ctx):
    return Outcome([{"name": c["name"], "code": c["code"], "schemaValid": valid(with_shapes([body("flat", c["geometry"])]))} for c in DATA["refused"]])


def named_refusals(ctx):
    return Outcome({
        "unknownSolid": {"names": [SAMPLE["id"], "flat", "no-such-solid"], "english": True, "german": True},
        "symbol": {"names": [SAMPLE["id"], "flat", None], "english": True, "german": True, "validator": True},
    })


def adapter() -> Adapter:
    return (
        Adapter("python")
        .oracle("hand-vectors", hand_vectors)
        .oracle("shapely-union", shapely_union)
        .oracle("bent-twig", bent_twig)
        .oracle("guard-lattice", guard_lattice)
        .oracle("one-body", one_body)
        .oracle("skin-blend", skin_blend)
        .oracle("nearest-depth", nearest_depth)
        .oracle("rest-depth", rest_depth)
        .oracle("outline-built-once", outline_built_once)
        .oracle("scale-copies", scale_copies)
        .oracle("vectors-accepted", vectors_accepted)
        .oracle("refused-bodies", refused_bodies)
        .oracle("named-refusals", named_refusals)
    )
