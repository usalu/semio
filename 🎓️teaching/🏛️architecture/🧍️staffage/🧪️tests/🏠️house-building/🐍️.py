"""🐍️ Oracle of the house building block: python-jsonschema judges the house vectors, the roof fall, the schema structure and the category contract without sharing code with ajv or with the TypeScript implementation.

The patches of the vectors are applied here with their own code, the roof normal is rotated here with its own quaternion arithmetic and the category order is read from the schema and the manifest.

@see https://python-jsonschema.readthedocs.io/en/stable/validate/
@see ./🥒️.feature
"""
import copy
import json
import math
from pathlib import Path

from jsonschema import Draft7Validator

from semio_repo_test import Adapter, Outcome

ROOT = Path(__file__).resolve().parent.parent.parent
SCHEMA = json.loads((ROOT / "🧬️schema/🔣️.json").read_text(encoding="utf-8"))
FIXTURE_DIR = ROOT / "🧫️fixtures/🏠️house-building"
FIXTURE = json.loads((FIXTURE_DIR / "🔣️.json").read_text(encoding="utf-8"))
NEW_OBJECTS = ["Building", "BuildingSite", "Storey", "Cantilever", "BuildingPipe", "Court", "ArchitecturalDrawing"]


def step(node, segment):
    if isinstance(node, list):
        if segment == "-":
            return len(node)
        if segment.startswith("id="):
            for index, item in enumerate(node):
                if item["id"] == segment[3:]:
                    return index
            raise KeyError("no element " + segment)
        return int(segment)
    return segment


def patched(document, operations):
    root = copy.deepcopy(document)
    for operation in operations:
        segments = operation["path"].split("/")[1:]
        node = root["asset"]
        for segment in segments[:-1]:
            node = node[step(node, segment)]
        key = step(node, segments[-1])
        value = copy.deepcopy(operation.get("value"))
        if operation["op"] == "remove":
            node.pop(key) if isinstance(node, list) else node.pop(key, None)
        elif operation["op"] == "add" and isinstance(node, list):
            node.insert(key, value)
        else:
            node[key] = value
    return root


def vector_verdicts(ctx):
    base = json.loads((FIXTURE_DIR / FIXTURE["base"]).read_text(encoding="utf-8"))
    house = patched(base, FIXTURE["template"])
    validator = Draft7Validator({"$ref": "#/$defs/AssetDocument", "$defs": SCHEMA["$defs"]})
    rows = []
    for vector in FIXTURE["vectors"]:
        valid = not list(validator.iter_errors(patched(house, vector["patch"])))
        rows.append({"name": vector["name"], "schemaValid": valid, "codes": sorted(set(vector["expectCodes"]))})
    return Outcome(rows)


def code_vocabulary(ctx):
    return Outcome(sorted({code for vector in FIXTURE["vectors"] for code in vector["expectCodes"]}))


def schema_structure(ctx):
    defs = SCHEMA["$defs"]
    return Outcome({
        "closed": {name: defs[name].get("additionalProperties") is False for name in NEW_OBJECTS},
        "buildingRequired": "building" in defs["Asset"]["required"],
        "drawingsRequired": "drawings" in defs["AuthoredRepresentation"]["required"],
    })


def rotated_up(quaternion):
    x, y, z, w = quaternion
    vector = (0.0, 1.0, 0.0)
    cross = (y * vector[2] - z * vector[1], z * vector[0] - x * vector[2], x * vector[1] - y * vector[0])
    double = (y * cross[2] - z * cross[1], z * cross[0] - x * cross[2], x * cross[1] - y * cross[0])
    return tuple(vector[i] + 2 * (w * cross[i] + double[i]) for i in range(3))


def roof_fall(ctx):
    angle = math.atan(0.1)
    flat = rotated_up((0.0, 0.0, 0.0, 1.0))
    sloped = rotated_up((math.sin(angle / 2), 0.0, 0.0, math.cos(angle / 2)))
    fall = lambda up: round(math.hypot(up[0], up[2]) / abs(up[1]), 9)
    return Outcome({"flat": fall(flat), "sloped": fall(sloped)})


def category_contract(ctx):
    manifest = json.loads((ROOT / "🗂️catalog/🔣️.json").read_text(encoding="utf-8"))
    order = SCHEMA["$defs"]["CategoryId"]["enum"]
    row = manifest["categories"][-1]
    return Outcome({
        "last": order[-1],
        "manifestOrder": [category["id"] for category in manifest["categories"]] == order,
        "row": {"id": row["id"], "emoji": row["emoji"], "folder": row["folder"], "title": row["title"]},
        "folderExists": (ROOT / "🗂️catalog" / row["folder"]).is_dir(),
    })


def adapter() -> Adapter:
    return (
        Adapter("python")
        .oracle("vector-verdicts", vector_verdicts)
        .oracle("code-vocabulary", code_vocabulary)
        .oracle("schema-structure", schema_structure)
        .oracle("roof-fall", roof_fall)
        .oracle("category-contract", category_contract)
    )
