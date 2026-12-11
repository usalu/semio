"""🖊️ Oracle of the line hierarchy: python-jsonschema judges the layers the TypeScript subject drew against a JSON Schema built from the pen table, without sharing code with the depiction.

@see https://python-jsonschema.readthedocs.io/en/stable/validate/
@see ./🥒️.feature
@see ./🟦️.ts — the subject that draws the layers
"""
import json
from pathlib import Path

from jsonschema import Draft7Validator

from semio_repo_test import Adapter, Outcome

TABLE = json.loads((Path(__file__).resolve().parent.parent.parent / "🧫️fixtures/🖊️line-hierarchy/🔣️.json").read_text(encoding="utf-8"))["scales"]
OUTLINE = {"properties": {"kind": {"const": "path"}, "id": {"pattern": "^outline:"}}, "required": ["kind", "id", "stroke"]}


def layer_schema(width):
    if width is None:
        return {"properties": {"items": {"items": {"not": OUTLINE}}}}
    return {"properties": {"items": {"items": {"if": OUTLINE, "then": {"properties": {"stroke": {"properties": {"widthMm": {"const": width}}, "required": ["widthMm"]}}}}, "contains": OUTLINE}}, "required": ["items"]}


def judged(layers, role, width):
    layer = next((candidate for candidate in layers if candidate["id"] == role), {"id": role, "items": []})
    return not list(Draft7Validator(layer_schema(width)).iter_errors(layer))


def pen_table(ctx):
    scenes = json.loads(ctx.subject_raw_bytes("typescript"))
    projection = {}
    for denominator, weights in TABLE.items():
        row = {}
        for role in ("body", "detail", "texture", "glazing"):
            if role == "detail" and int(denominator) > 200:
                row[role] = None
            else:
                row[role] = weights[role] if judged(scenes[denominator], role, weights[role]) else "violation"
        projection[denominator] = row
    return Outcome(projection)


def ground_line(ctx):
    scenes = json.loads(ctx.subject_raw_bytes("typescript"))
    projection = {}
    for denominator, weights in TABLE.items():
        ground = next(layer for layer in scenes[denominator] if layer["id"] == "ground")
        schema = {"properties": {"items": {"items": [{"properties": {"kind": {"const": "path"}, "stroke": {"properties": {"widthMm": {"const": weights["ground"]}}, "required": ["widthMm"]}}, "required": ["kind", "stroke"]}]}}}
        projection[denominator] = weights["ground"] if not list(Draft7Validator(schema).iter_errors(ground)) else "violation"
    return Outcome(projection)


def adapter() -> Adapter:
    return Adapter("python").oracle("pen-table", pen_table).oracle("ground-line", ground_line)
