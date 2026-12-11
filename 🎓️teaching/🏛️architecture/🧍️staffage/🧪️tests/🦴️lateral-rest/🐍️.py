"""🦴️ Oracle of the lateral rest placement: scipy `Rotation` solves the bone chain in three dimensions from the rest placement (`angleDeg`, `abductionDeg`, `twistDeg`) and the offsets of every bone, numpy carries points, shapely measures the projected solids.

A bone frame has the columns (u, v, w) in the world axes (ahead, up, left). `angleDeg` turns about w (u towards v), `abductionDeg` about v (u towards w), `twistDeg` about u (v towards -w): in the right-handed local axes (x, y, z) = (u, v, w) these are the intrinsic rotations
Z(angle) · Y(-abduction) · X(-twist). The local rotation of a bone is rest · offset, its origin `parent.o + parent.R · (x + dx, y + dy, z)`.

The contract oracle of this case is `adapter()` at the end: it builds the rigs of the fixture itself, so the subject and the oracle share no code; the script entry `main` keeps the document interface.

Input: the path of a JSON document `{rig: [bones], root, cases: {name: offsets}, solids: {view: [shapes]}, anchors: [anchors]}`.
Output: JSON `{case: {"frames": {bone: {origin, tip, u, v, w}}, "placements": {bone: {translation, rotation}}, "extents": {"view/shape": {minX, maxX, minY, maxY}}, "anchors": {id: [x, y, z]}, "joints": {bone: {moment, torsionNm, momentNm, momentLateralNm, axialN, shearN, shearZN}}}}` (`joints`: for every bone named in the optional input list `joints`, numpy sums the weights `mass.kg · gravityMS2` of the bones of its subtree at their centres `(mass.comX, mass.comY)` and takes the moment `r × F` about the joint and its parts about u, w and v; `axialN` is the part of the summed weight along u (tension +), `shearN` and `shearZN` minus its parts along v and w); a placement is the local transform in the neutral model frame (a point (x, y, z) is (z, y, x) there and the node basis is (u, v, -w)), its rotation the quaternion [x, y, z, w] with w >= 0.
"""
import json
import sys

from pathlib import Path

import numpy as np
from jsonschema import Draft7Validator
from scipy.spatial.transform import Rotation
from shapely.geometry import MultiPoint

from semio_repo_test import Adapter, Outcome


def turn(angle, abduction, twist):
    return Rotation.from_euler("ZYX", [angle, -abduction, -twist], degrees=True).as_matrix()


def solve(bones, offsets, root):
    frames = {}
    for bone in bones:
        offset = offsets.get(bone["id"], {})
        if bone["parent"] is None:
            origin, basis = np.array([root["x"], root["y"], 0.0]), turn(root["angleDeg"], 0.0, 0.0)
        else:
            origin, basis = frames[bone["parent"]]
        here = origin + basis @ np.array([bone["x"] + offset.get("dx", 0.0), bone["y"] + offset.get("dy", 0.0), bone.get("z", 0.0)])
        rest = turn(bone["angleDeg"], bone.get("abductionDeg", 0.0), bone.get("twistDeg", 0.0))
        moved = turn(offset.get("angleDeg", 0.0), offset.get("abductionDeg", 0.0), offset.get("twistDeg", 0.0))
        frames[bone["id"]] = (here, basis @ rest @ moved)
    return frames


def neutral(basis):
    swap = np.array([[0.0, 0.0, 1.0], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]])
    return swap @ basis @ np.diag([1.0, 1.0, -1.0])


def lead(quaternion):
    return quaternion[3] if abs(quaternion[3]) > 1e-9 else next((v for v in quaternion if abs(v) > 1e-9), 1.0)


def placements(bones, frames):
    out = {}
    swap = np.array([[0.0, 0.0, 1.0], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]])
    for bone in bones:
        origin, basis = frames[bone["id"]]
        here = neutral(basis)
        if bone["parent"] is None:
            translation, local = swap @ origin, here
        else:
            parent_origin, parent_basis = frames[bone["parent"]]
            parent = neutral(parent_basis)
            translation, local = parent.T @ (swap @ (origin - parent_origin)), parent.T @ here
        quaternion = Rotation.from_matrix(local).as_quat()
        out[bone["id"]] = {"translation": translation.tolist(), "rotation": (quaternion if lead(quaternion) >= 0 else -quaternion).tolist()}
    return out


def project(view, q):
    return (q[0], q[2]) if view == "plan" else (q[0], q[1]) if view == "elevation" else (q[2], q[1])


def extent(view, shape, frames):
    solid = shape["solid"]
    origin, basis = frames[shape["bone"]]
    corners = [(shape["x"], shape["y"]), (shape["x"] + shape["w"], shape["y"]), (shape["x"] + shape["w"], shape["y"] + shape["h"]), (shape["x"], shape["y"] + shape["h"])]
    points = []
    for c in (solid["z0"], solid["z1"]):
        for a, b in corners:
            local = {"u": [c, a, b], "v": [a, c, b]}[solid["sweep"]]
            points.append(project(view, origin + basis @ np.array(local)))
    min_x, min_y, max_x, max_y = MultiPoint(points).convex_hull.bounds
    return {"minX": min_x, "maxX": max_x, "minY": min_y, "maxY": max_y}


def joint_loads(bones, frames, joints, gravity):
    out = {}
    parents = {bone["id"]: bone["parent"] for bone in bones}
    for joint in joints:
        origin, basis = frames[joint]
        force, moment = np.zeros(3), np.zeros(3)
        for bone in bones:
            chain, at = [], bone["id"]
            while at is not None:
                chain.append(at)
                at = parents[at]
            if joint not in chain or "mass" not in bone:
                continue
            here, axes = frames[bone["id"]]
            weight = np.array([0.0, -bone["mass"]["kg"] * gravity, 0.0])
            force += weight
            moment += np.cross(here + axes @ np.array([bone["mass"]["comX"], bone["mass"]["comY"], 0.0]) - origin, weight)
        out[joint] = {"moment": moment.tolist(), "torsionNm": float(moment @ basis[:, 0]), "momentNm": float(moment @ basis[:, 2]), "momentLateralNm": float(moment @ basis[:, 1]), "axialN": float(force @ basis[:, 0]), "shearN": float(-force @ basis[:, 1]), "shearZN": float(-force @ basis[:, 2])}
    return out


def main():
    document = json.load(open(sys.argv[1], encoding="utf-8"))
    bones = document["rig"]
    result = {}
    for name, offsets in document["cases"].items():
        frames = solve(bones, offsets, document["root"])
        lengths = {bone["id"]: bone["lengthM"] for bone in bones}
        result[name] = {
            "frames": {id_: {"origin": o.tolist(), "tip": (o + b[:, 0] * lengths[id_]).tolist(), "u": b[:, 0].tolist(), "v": b[:, 1].tolist(), "w": b[:, 2].tolist()} for id_, (o, b) in frames.items()},
            "placements": placements(bones, frames),
            "extents": {f"{view}/{shape['id']}": extent(view, shape, frames) for view, shapes in document["solids"].items() for shape in shapes},
            "anchors": {a["id"]: (frames[a["bone"]][0] + frames[a["bone"]][1] @ np.array([a["x"], a["y"], a.get("z", 0.0)])).tolist() for a in document["anchors"]},
            "joints": joint_loads(bones, frames, document.get("joints", []), document.get("gravityMS2", 9.80665)),
        }
    json.dump(result, sys.stdout)



ROOT = Path(__file__).resolve().parent.parent.parent
VECTORS = json.loads((ROOT / "🧫️fixtures/🦴️lateral-rest/🔣️.json").read_text(encoding="utf-8"))
SAMPLE = json.loads((ROOT / "🧫️fixtures/👤️sample-figure/🔣️.json").read_text(encoding="utf-8"))["asset"]
SCHEMA = json.loads((ROOT / "🧬️schema/🔣️.json").read_text(encoding="utf-8"))
GIRDLE = VECTORS["girdle"]
ORIGIN = {"x": 0.0, "y": 0.0, "angleDeg": 0.0}
GRAVITY = 9.80665


def ordered(bones):
    placed, rest = [], list(bones)
    while rest:
        ready = [b for b in rest if b["parent"] is None or any(p["id"] == b["parent"] for p in placed)]
        placed += ready
        rest = [b for b in rest if b not in ready]
    return placed


LISTED = [{**b, **GIRDLE["reparent"].get(b["id"], {})} for b in SAMPLE["rig"]["bones"]] + GIRDLE["bones"]
GIRDLED = ordered(LISTED)
SAGITTAL = ordered([{**b, **GIRDLE["sagittal"].get(b["id"], {})} for b in SAMPLE["rig"]["bones"]])
SOLIDS = {view: [shape for shape in shapes if "solid" in shape] for view, shapes in VECTORS["shapes"].items()}
SOLID_KEYS = {f"{view}/{shape['id']}" for view, shapes in SOLIDS.items() for shape in shapes}
CASES = {c["pose"]: c["offsets"] for c in VECTORS["cases"]}


def r9(values):
    return [round(float(v), 9) + 0.0 for v in values]


def row(bones, frames, bone_id):
    origin, basis = frames[bone_id]
    length = next(b["lengthM"] for b in bones if b["id"] == bone_id)
    return {"origin": r9(origin), "tip": r9(origin + basis[:, 0] * length), "u": r9(basis[:, 0]), "v": r9(basis[:, 1]), "w": r9(basis[:, 2])}


def distance(bones, frames, bone_id, expected):
    got = row(bones, frames, bone_id)
    return max(abs(a - b) for part in ("origin", "tip", "u", "v", "w") for a, b in zip(got[part], expected[part]))


def solids_of(frames):
    return {key: {edge: round(value, 6) + 0.0 for edge, value in extent(key.split("/")[0], shape, frames).items()} for view, shapes in SOLIDS.items() for shape in shapes for key in [f"{view}/{shape['id']}"]}


def hand_vectors(ctx):
    rest = solve(GIRDLED, {}, ORIGIN)
    exact = lambda got, to: bool(np.allclose(got, to, atol=1e-12))
    right_angles = (
        exact(rest["clavicle-l"][1][:, 0], [0, 0, 1]) and exact(rest["clavicle-l"][1][:, 2], [-1, 0, 0]) and exact(rest["arm-l"][1][:, 0], [0, -1, 0])
        and exact(rest["arm-l"][1][:, 1], [1, 0, 0]) and exact(rest["arm-l"][1][:, 2], [0, 0, 1]) and exact(rest["arm-r"][1][:, 2], [0, 0, 1])
    )
    cases = []
    for c in VECTORS["cases"]:
        frames = solve(GIRDLED, c["offsets"], VECTORS["root"])
        extents = solids_of(frames)
        cases.append({
            "name": c["name"],
            "framesMatch": all(distance(GIRDLED, frames, bone, expected) <= 1e-6 for bone, expected in c["frames"].items()),
            "extentsMatch": all(abs(extents[key][edge] - value) <= VECTORS["extentToleranceM"] for key, part in c["extents"].items() if key in SOLID_KEYS for edge, value in part.items()),
            "anchorsMatch": all(all(abs(got - value) < 5e-7 for got, value in zip(anchor_at(frames, next(a for a in VECTORS["anchors"] if a["id"] == anchor)), at)) for anchor, at in c["anchors"].items()),
        })
    return Outcome({"rightAngles": bool(right_angles), "cases": cases})


def anchor_at(frames, a):
    return frames[a["bone"]][0] + frames[a["bone"]][1] @ np.array([a["x"], a["y"], a.get("z", 0.0)])


def hanging_arm(ctx):
    arms = [{}, {"arm-l": {"angleDeg": 90}}, {"arm-l": {"abductionDeg": 60}}, {"arm-l": {"angleDeg": 40, "abductionDeg": 25, "twistDeg": -30}, "arm-r": {"angleDeg": -20, "abductionDeg": -35, "twistDeg": 15}}]
    wrist = VECTORS["anchors"][0]
    result = []
    for offsets in arms:
        hung, flat = solve(GIRDLED, offsets, VECTORS["root"]), solve(SAGITTAL, offsets, VECTORS["root"])
        result.append({
            "name": json.dumps(offsets, separators=(",", ":")),
            "framesEqual": all(distance(GIRDLED, hung, bone, row(SAGITTAL, flat, bone)) <= 1e-9 for bone in ("arm-l", "arm-r")),
            "wristEqual": bool(np.allclose(anchor_at(hung, wrist), anchor_at(flat, wrist), atol=1e-9, rtol=0)),
        })
    return Outcome(result)


def chain_recomputed(ctx):
    cases = {}
    for pose, offsets in CASES.items():
        frames = solve(GIRDLED, offsets, VECTORS["root"])
        placed = placements(GIRDLED, frames)
        cases[pose] = {
            "frames": {b["id"]: row(GIRDLED, frames, b["id"]) for b in GIRDLED},
            "chainW": {b["id"]: r9(frames[b["id"]][1][:, 2]) for b in GIRDLED},
            "placements": {b["id"]: {"translation": r9(placed[b["id"]]["translation"]), "rotation": r9(placed[b["id"]]["rotation"])} for b in GIRDLED},
            "extents": solids_of(frames),
            "anchors": {a["id"]: r9(anchor_at(frames, a)) for a in VECTORS["anchors"]},
        }
    at_rest = placements(GIRDLED, solve(GIRDLED, {}, ORIGIN))
    return Outcome({"cases": cases, "rest": {b["id"]: {"translation": r9(at_rest[b["id"]]["translation"]), "rotation": r9(at_rest[b["id"]]["rotation"])} for b in GIRDLED}})


def contract_validator(ctx):
    validator = Draft7Validator({"$ref": "#/$defs/Bone", "$defs": SCHEMA["$defs"]})
    first = GIRDLE["bones"][0]
    return Outcome({
        "girdleBones": [{"id": b["id"], "valid": validator.is_valid(b)} for b in LISTED],
        "twist181": validator.is_valid({**first, "twistDeg": 181}),
        "abductionMinus181": validator.is_valid({**first, "abductionDeg": -181}),
    })


def consumers(ctx):
    tips = []
    for instant in VECTORS["consumers"]["instants"]:
        frames = solve(GIRDLED, {"clavicle-l": {"angleDeg": instant["liftDeg"]}}, VECTORS["root"])
        origin, basis = frames["clavicle-l"]
        tips.append({"timeS": instant["timeS"], "tip": r9(origin + basis[:, 0] * 0.17)})
    return Outcome({"tips": tips})


def structure(ctx):
    wanted = VECTORS["consumers"]["structure"]
    result = {}
    for pose, offsets in CASES.items():
        frames = solve(GIRDLED, offsets, VECTORS["root"])
        loads = joint_loads(GIRDLED, frames, [wanted["bone"], "arm-l"], wanted["gravityMS2"])
        result[pose] = {bone: {"moment": [round(v, 6) + 0.0 for v in load["moment"]], **{key: round(load[key], 6) + 0.0 for key in ("torsionNm", "momentNm", "momentLateralNm", "axialN", "shearN", "shearZN")}} for bone, load in loads.items()}
    return Outcome(result)


def sagittal_untouched(ctx):
    bones = ordered(SAMPLE["rig"]["bones"])
    frames = solve(bones, {"arm-l": {"angleDeg": 35}, "torso": {"angleDeg": -10}}, VECTORS["root"])
    needs = any(b.get("abductionDeg", 0.0) != 0.0 or b.get("twistDeg", 0.0) != 0.0 or b.get("z", 0.0) != 0.0 for b in bones)
    affine = lambda i: r9([frames[i][1][0, 0], frames[i][1][1, 0], frames[i][1][0, 1], frames[i][1][1, 1], frames[i][0][0], frames[i][0][1]])
    return Outcome({"needsChain": needs, "affines": {b["id"]: affine(b["id"]) for b in bones}})


def adapter() -> Adapter:
    return (
        Adapter("python")
        .oracle("hand-vectors", hand_vectors)
        .oracle("hanging-arm", hanging_arm)
        .oracle("chain-recomputed", chain_recomputed)
        .oracle("contract-validator", contract_validator)
        .oracle("consumers", consumers)
        .oracle("structure", structure)
        .oracle("sagittal-untouched", sagittal_untouched)
    )


if __name__ == "__main__":
    main()
