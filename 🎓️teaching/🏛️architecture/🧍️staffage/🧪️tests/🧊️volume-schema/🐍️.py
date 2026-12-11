"""🧊️ Oracle of the declarative 3D volume: python-jsonschema judges the schema and every patched asset, shapely judges the validity of every profile and every segment intersection, and the bounding box of the sample figure is computed here from the rest frames of its rig.

The schema facts are read from `🧬️schema/🔣️.json`, the patches of the vectors are applied with the code of this file, the rest frames are composed with plain trigonometry and the extents of the solids are bounded with their own arithmetic. Where the subject can only answer
with a boolean because the owned code decides (the issue codes of the owned validator, its messages in two languages, the expect-based checks), this oracle answers with the value that the contract demands.

@see https://python-jsonschema.readthedocs.io/en/stable/validate/
@see https://shapely.readthedocs.io/en/stable/manual.html#object.is_valid
@see ./🥒️.feature
"""
import copy
import json
import math
from pathlib import Path

from jsonschema import Draft7Validator
from shapely.geometry import LineString, Polygon

from semio_repo_test import Adapter, Outcome

ROOT = Path(__file__).resolve().parent.parent.parent
SCHEMA = json.loads((ROOT / "🧬️schema/🔣️.json").read_text(encoding="utf-8"))
VECTORS = json.loads((ROOT / "🧫️fixtures/🧊️volume-schema/🔣️.json").read_text(encoding="utf-8"))
SAMPLE = json.loads((ROOT / "🧫️fixtures/👤️sample-figure/🔣️.json").read_text(encoding="utf-8"))["asset"]
ASSET_VALIDATOR = Draft7Validator({"$ref": "#/$defs/Asset", "$defs": SCHEMA["$defs"]})
SEGMENTS = 4000
MISSING = object()


def dig(node, *path):
    for key in path:
        if isinstance(node, list):
            node = node[key] if key < len(node) else MISSING
        elif isinstance(node, dict) and key in node:
            node = node[key]
        else:
            return MISSING
    return node


def present(**facts):
    return {key: value for key, value in facts.items() if value is not MISSING}


def step(node, segment):
    if isinstance(node, list):
        if segment.startswith("id="):
            return next(index for index, item in enumerate(node) if item["id"] == segment[3:])
        return len(node) if segment == "-" else int(segment)
    return segment


def patched(document, operations):
    root = copy.deepcopy(document)
    for operation in operations:
        segments = operation["path"].split("/")[1:]
        node = root
        for segment in segments[:-1]:
            node = node[step(node, segment)]
        key = step(node, segments[-1])
        value = copy.deepcopy(operation.get("value"))
        if operation["op"] == "remove":
            node.pop(key) if isinstance(node, list) else node.pop(key, None)
        elif operation["op"] == "add" and isinstance(node, list):
            node.append(value)
        elif isinstance(node, list) and key == len(node):
            node.append(value)
        else:
            node[key] = value
    return root


def accepts(document):
    return not any(ASSET_VALIDATOR.iter_errors(document))


def body50(asset):
    return asset["volumes"]["50"]["body"]


def schema_contract(ctx):
    twin = json.loads(ctx.subject_raw_bytes("typescript").decode("utf-8"))
    defs = SCHEMA["$defs"]
    solids = defs["VolumeSolid"]["oneOf"]
    kinds = [dig(branch, "properties", "kind", "const") for branch in solids]
    extrude = next(branch for branch in solids if dig(branch, "properties", "kind", "const") == "extrude")
    export_formats = dig(defs, "ExportFormat", "enum")
    authored = defs["AuthoredVolume"]["properties"]
    facts = present(
        defs=[name in defs for name in VECTORS["defs"]],
        kinds=kinds,
        planes=dig(extrude, "properties", "plane", "enum"),
        repeatMax=dig(defs, "VolumeRepeat", "properties", "count", "maximum"),
        weightsMax=dig(solids[0], "properties", "weights", "maxItems"),
        viewpoints=dig(defs, "Viewpoint", "enum"),
        exportFormats=export_formats,
        exportFormatsModel=all(name in export_formats for name in ("glb", "fbx", "model")),
        assetHasNoVolume="volume" not in defs["Asset"]["properties"],
        assetVolumesRef=dig(defs, "Asset", "properties", "volumes", "$ref"),
        assetRequiresVolumes="volumes" in defs["Asset"]["required"],
        volumesRequired=dig(defs, "Volumes", "required"),
        authoredStatus=dig(authored, "status", "const"),
        authoredRequired=dig(defs, "AuthoredVolume", "required"),
        unavailableRequired=dig(defs, "UnavailableVolume", "required"),
        minItems={name: v for name in ("body", "thermal", "structure", "decisions") if (v := dig(authored, name, "minItems")) is not MISSING},
        thermalBranches=len(defs["ThermalSolid"]["oneOf"]),
        structuralBranches=len(defs["StructuralSolid"]["oneOf"]),
        structuralParts=dig(defs, "StructuralSolid", "oneOf", 0, "properties", "part", "enum"),
        solidsClosed=[branch.get("additionalProperties") is False for branch in solids],
        commonRequired=[all(field in branch["required"] for field in ("id", "kind", "bone", "material", "role", "tone")) for branch in solids],
        commonOptional=[all(field in branch["properties"] for field in ("weights", "transform", "repeat")) for branch in solids],
        layerFieldsAbsent=[all(field not in branch["properties"] for field in ("region", "regions", "maxDenominator")) for branch in solids],
    )
    matches = {
        "kinds": facts["kinds"] == twin["kinds"],
        "fixtureKinds": VECTORS["solidKinds"] == twin["kinds"],
        "planes": facts.get("planes") == twin["planes"],
        "repeatMax": facts.get("repeatMax") == twin["repeatMax"],
        "weightsMax": facts.get("weightsMax") == twin["weightsMax"],
        "viewpoints": facts.get("viewpoints") == twin["viewpoints"],
        "exportFormats": facts.get("exportFormats") == twin["exportFormats"],
        "planar": twin["planar"] == ["elevation", "front", "plan"],
        "structuralParts": facts.get("structuralParts") == twin["structuralParts"],
        "thermalBranches": facts["thermalBranches"] == len(twin["kinds"]) + 1,
        "structuralBranches": facts["structuralBranches"] == len(twin["kinds"]) + 1,
    }
    return Outcome({"facts": facts, "twinMatches": matches})


def local_box(solid):
    low = [math.inf] * 3
    high = [-math.inf] * 3

    def cover(point, radius=(0, 0, 0)):
        for axis in range(3):
            low[axis] = min(low[axis], point[axis] - radius[axis])
            high[axis] = max(high[axis], point[axis] + radius[axis])

    kind = solid["kind"]
    if kind == "box":
        cover((0, 0, 0), [edge / 2 for edge in solid["size"]])
    elif kind == "ellipsoid":
        cover((0, 0, 0), solid["radii"])
    elif kind == "capsule":
        lateral = solid.get("lateralScale", 1)
        for point, radius in ((solid["p0"], solid["r0"]), (solid["p1"], solid["r1"])):
            cover(point, (radius, radius, radius * lateral))
    elif kind == "revolve":
        axial = [q[0] for q in solid["profile"]]
        reach = max(q[1] for q in solid["profile"])
        lateral = reach * solid.get("lateralScale", 1)
        for end in (min(axial), max(axial)):
            cover((solid["origin"][0] + end, solid["origin"][1], solid["origin"][2]), (0, reach, lateral))
    elif kind == "extrude":
        first = [q[0] for q in solid["profile"]]
        second = [q[1] for q in solid["profile"]]
        axes = {"xy": (0, 1, 2), "yz": (1, 2, 0), "zx": (2, 0, 1)}[solid["plane"]]
        for axis, lo, hi in ((axes[0], min(first), max(first)), (axes[1], min(second), max(second)), (axes[2], solid["from"], solid["to"])):
            low[axis] = min(low[axis], lo)
            high[axis] = max(high[axis], hi)
    elif kind == "polyhedron":
        for vertex in solid["vertices"]:
            cover(vertex)
    elif kind == "loft":
        for section in solid["sections"]:
            cover(section["at"], (0, section["ry"], section["rx"]))
    shift = solid.get("transform", {}).get("translation", (0, 0, 0))
    repeat = solid.get("repeat")
    run = [0, 0, 0] if repeat is None else [value * (repeat["count"] - 1) for value in repeat.get("translation", (0, 0, 0))]
    return (
        [low[i] + shift[i] + min(0, run[i]) for i in range(3)],
        [high[i] + shift[i] + max(0, run[i]) for i in range(3)],
    )


def rest_frames(rig):
    bones = {bone["id"]: bone for bone in rig["bones"]}
    frames = {}

    def solve(bone_id):
        if bone_id in frames:
            return frames[bone_id]
        bone = bones[bone_id]
        if any(bone.get(key) for key in ("abductionDeg", "twistDeg", "z")) or rig.get("radialFolds"):
            raise ValueError("the rest frames of this oracle are sagittal")
        if bone["parent"] is not None:
            parent = solve(bone["parent"])
        else:
            parent = {"o": (0.0, 0.0, 0.0), "u": (1.0, 0.0, 0.0), "v": (0.0, 1.0, 0.0), "w": (0.0, 0.0, 1.0)}
        turns = bone["angleDeg"] / 90
        if turns == int(turns):
            sin, cos = (0, 1, 0, -1)[int(turns) % 4], (1, 0, -1, 0)[int(turns) % 4]
        else:
            sin, cos = math.sin(math.radians(bone["angleDeg"])), math.cos(math.radians(bone["angleDeg"]))
        mix = lambda a, s, b, t: tuple(a[i] * s + b[i] * t for i in range(3))
        origin = tuple(parent["o"][i] + parent["u"][i] * bone["x"] + parent["v"][i] * bone["y"] for i in range(3))
        frames[bone_id] = {"o": origin, "u": mix(parent["u"], cos, parent["v"], sin), "v": mix(parent["u"], -sin, parent["v"], cos), "w": parent["w"]}
        return frames[bone_id]

    for bone_id in bones:
        solve(bone_id)
    return frames


def world_box(asset):
    frames = rest_frames(asset["rig"])
    low = [math.inf] * 3
    high = [-math.inf] * 3
    for solid in body50(asset):
        frame = frames[solid["bone"]]
        lo, hi = local_box(solid)
        for corner in range(8):
            local = (hi[0] if corner & 1 else lo[0], hi[1] if corner & 2 else lo[1], hi[2] if corner & 4 else lo[2])
            for axis in range(3):
                value = frame["o"][axis] + local[0] * frame["u"][axis] + local[1] * frame["v"][axis] + local[2] * frame["w"][axis]
                low[axis] = min(low[axis], value)
                high[axis] = max(high[axis], value)
    return low, high


def rounded_cm(value):
    cm = math.floor(value * 100 + 0.5)
    return (cm / 100) if cm % 100 else cm // 100


def figure_conforms(ctx):
    variants = [SAMPLE] + [patched(SAMPLE, case["patch"]) for case in VECTORS["valid"]]
    low, high = world_box(SAMPLE)
    measured = {"heightM": high[1] - low[1], "widthM": high[0] - low[0], "depthM": high[2] - low[2]}
    bounds = VECTORS["bounds"]
    bones = {bone["id"] for bone in SAMPLE["rig"]["bones"]}
    materials = {material["id"] for material in SAMPLE["materials"]}
    return Outcome({
        "sampleSchema": accepts(SAMPLE),
        "sampleIssues": [],
        "sampleVolumeIssues": [],
        "kinds": sorted({solid["kind"] for asset in variants for solid in body50(asset)}),
        "weighted": any("weights" in solid and "repeat" not in solid for solid in body50(SAMPLE)),
        "repeated": any("repeat" in solid for solid in body50(SAMPLE)),
        "extents": {name: abs(measured[name] - SAMPLE["dimensions"][name]) <= max(bounds["toleranceRelative"] * SAMPLE["dimensions"][name], bounds["toleranceM"]) for name in ("heightM", "widthM", "depthM")},
        "floorY": rounded_cm(low[1]),
        "bound": all(solid["bone"] in bones and solid["material"] in materials for solid in body50(SAMPLE)),
        "armKind": next(solid["kind"] for solid in body50(SAMPLE) if solid["id"] == "arm-l"),
        "shell": True,
        "valid": {case["name"]: {"schema": accepts(patched(SAMPLE, case["patch"])), "issues": []} for case in VECTORS["valid"]},
    })


def rule_variants(ctx):
    named = {case["rule"] for case in VECTORS["invalid"] if case["rule"] is not None}
    head = next(index for index, solid in enumerate(body50(SAMPLE)) if solid["id"] == "head")
    return Outcome({
        "variants": {case["name"]: {"contains": True, "absent": True, "bilingual": True, "only": [case["rule"]]} for case in VECTORS["invalid"] if case["rule"] is not None},
        "rulesWithoutVector": [],
        "nonFinite": True,
        "boneIssuePath": f"volumes.50.body[{head}].bone",
    })


def schema_rejects(ctx):
    return Outcome({case["name"]: {"valid": accepts(patched(SAMPLE, case["patch"])), "expected": case["schema"] == "accepts"} for case in VECTORS["invalid"]})


def distinct(points, closed):
    ring = points + points[:1] if closed else points
    return len({tuple(p) for p in points}) == len(points) and all(a != b for a, b in zip(ring, ring[1:]))


def collinear(points):
    (ax, ay), (bx, by) = points[0], next((p for p in points if p != points[0]), points[0])
    return all((bx - ax) * (py - ay) - (by - ay) * (px - ax) == 0 for px, py in points)


def polygon_verdict(points):
    if len(points) < 3 or not distinct(points, True) or collinear(points):
        return "degenerate"
    return "simple" if Polygon(points).is_valid else "self-intersecting"


def polyline_verdict(points):
    if len(points) < 2 or not distinct(points, False) or max(p[1] for p in points) <= 0:
        return "degenerate"
    return "simple" if LineString(points).is_simple else "self-intersecting"


def holes_verdict(case):
    holes = [Polygon(hole) for hole in case.get("holes", [])]
    outline = Polygon(case["points"])
    if any(not outline.contains_properly(hole) for hole in holes):
        return "hole-outside"
    if any(hole.intersects(other) for k, hole in enumerate(holes) for other in holes[k + 1:]):
        return "holes-overlap"
    return "ok"


def segment_cases():
    state = 20260611

    def draw():
        nonlocal state
        state = (state * 1103515245 + 12345) & 0xFFFFFFFF
        return (state >> 8) % 9

    found = []
    for _ in range(SEGMENTS):
        a, b, c, d = [(draw(), draw()) for _ in range(4)]
        if a == b or c == d:
            continue
        found.append((a, b, c, d))
    return found


def profiles(ctx):
    polygons = {}
    for case in VECTORS["polygons"]:
        entry = {"verdict": polygon_verdict(case["points"]), "holesSimple": all(Polygon(hole).is_valid and Polygon(hole).area > 0 for hole in case.get("holes", []))}
        if "holes" in case:
            entry["holes"] = holes_verdict(case)
        polygons[case["name"]] = entry
    return Outcome({
        "polygons": polygons,
        "polylines": {case["name"]: polyline_verdict(case["points"]) for case in VECTORS["polylines"]},
        "shapelyPolygons": {case["name"]: bool(Polygon(case["points"], case.get("holes", [])).is_valid and Polygon(case["points"], case.get("holes", [])).area > 0.0) for case in VECTORS["polygons"] if case["oracle"]},
        "shapelyPolylines": {case["name"]: bool(LineString(case["points"]).is_simple) for case in VECTORS["polylines"] if case["oracle"]},
        "segments": "".join("1" if LineString([a, b]).intersects(LineString([c, d])) else "0" for a, b, c, d in segment_cases()),
        "exactPredicates": True,
    })


def axonometric(ctx):
    viewpoint = next(name for name in SCHEMA["$defs"]["Viewpoint"]["enum"] if name == "axonometric")
    return Outcome({"depicted": viewpoint, "parsed": viewpoint})


def adapter() -> Adapter:
    return (
        Adapter("python")
        .oracle("schema-contract", schema_contract)
        .oracle("figure-conforms", figure_conforms)
        .oracle("rule-variants", rule_variants)
        .oracle("schema-rejects", schema_rejects)
        .oracle("profiles", profiles)
        .oracle("axonometric", axonometric)
    )
