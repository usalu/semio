"""A small JSON Schema checker for the keywords the snapshot schemas use (standard library only)."""

import json
import re

KNOWN = {"$schema", "$id", "title", "description", "type", "required", "properties", "additionalProperties", "items", "enum", "const", "oneOf", "anyOf", "allOf", "$ref", "$defs", "definitions", "minimum", "maximum", "exclusiveMinimum", "exclusiveMaximum", "minItems", "maxItems", "minLength", "maxLength", "pattern", "default", "format", "uniqueItems", "if", "then", "else", "not", "$comment", "examples"}
TYPES = dict(object=dict, array=list, string=str, boolean=bool, null=type(None))


def errors(value, schema, root, where="$"):
    if schema is True:
        return []
    out = []
    if "$ref" in schema:
        if not schema["$ref"].startswith("#/"):
            return []
        node = root
        for part in schema["$ref"][2:].split("/"):
            node = node[part]
        out += errors(value, node, root, where)
    kind = schema.get("type")
    if kind:
        kinds = kind if isinstance(kind, list) else [kind]
        fits = any(isinstance(value, (int, float)) and not isinstance(value, bool) if k == "number" else isinstance(value, int) and not isinstance(value, bool) if k == "integer" else isinstance(value, TYPES[k]) for k in kinds)
        if not fits:
            return out + [f"{where}: not {kind}"]
    if "const" in schema and value != schema["const"]:
        out.append(f"{where}: not {schema['const']}")
    if "enum" in schema and value not in schema["enum"]:
        out.append(f"{where}: {value!r} not in {schema['enum']}")
    for key in ("oneOf", "anyOf"):
        if key in schema:
            matches = sum(not errors(value, option, root, where) for option in schema[key])
            if matches == 0 or key == "oneOf" and matches > 1:
                out.append(f"{where}: {matches} {key} branches match")
    for part in schema.get("allOf", []):
        out += errors(value, part, root, where)
    if isinstance(value, (int, float)) and not isinstance(value, bool):
        if "minimum" in schema and value < schema["minimum"] or "maximum" in schema and value > schema["maximum"] or "exclusiveMinimum" in schema and value <= schema["exclusiveMinimum"]:
            out.append(f"{where}: {value} out of range")
    if isinstance(value, str):
        if len(value) < schema.get("minLength", 0) or len(value) > schema.get("maxLength", 1 << 60) or "pattern" in schema and not re.search(schema["pattern"], value):
            out.append(f"{where}: string refused")
    if isinstance(value, list):
        if len(value) < schema.get("minItems", 0) or len(value) > schema.get("maxItems", 1 << 60):
            out.append(f"{where}: {len(value)} items refused")
        if "items" in schema:
            for index, item in enumerate(value):
                out += errors(item, schema["items"], root, f"{where}[{index}]")
    if isinstance(value, dict):
        out += [f"{where}: missing {key}" for key in schema.get("required", []) if key not in value]
        for key, item in value.items():
            if key in schema.get("properties", {}):
                out += errors(item, schema["properties"][key], root, f"{where}.{key}")
            elif schema.get("additionalProperties") is False:
                out.append(f"{where}: unexpected {key}")
            elif isinstance(schema.get("additionalProperties"), dict):
                out += errors(item, schema["additionalProperties"], root, f"{where}.{key}")
    return out


def check(document, path):
    schema = json.load(open(path, encoding="utf-8"))
    return errors(document, schema, schema)[:6]
