"""✅️ Structural draft-07 check of the JSON mirrors against `schema-fixtures-1223` (no jsonschema package on this machine).

The fixtures write a notation that differs from the wire of the existing codecs in three ways, which this script translates:
vertices `{x, y, bulge}` → `{point, bulge}`; mutations `{mutation, payload}` → `{mutation: camelCase, ...payload}`; diff entries `{"Created": x}` → `{"entry": "Created", "value": x}`;
assigned fields `x`/`null` → `{"value": x}`."""

import json, pathlib, re

HERE = pathlib.Path(__file__).resolve().parent
ROOT = pathlib.Path.home() / ".frz/features1223/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema"
registry = {}
for path in ROOT.rglob("🔣️.json"):
    data = json.loads(path.read_text())
    if "$id" in data:
        registry[data["$id"]] = data
base = "https://json.schemas.assets.semio-tech.com/s/bim/model/"
snapshot, diff, mutations = (registry[base + n + ".json"] for n in ("snapshot", "diff", "mutations"))


def resolve(ref, doc):
    uri, _, pointer = ref.partition("#")
    doc = registry[uri] if uri else doc
    node = doc
    for part in pointer.strip("/").split("/"):
        if part:
            node = node[part]
    return node, doc


TYPES = {"object": dict, "array": list, "string": str, "boolean": bool, "null": type(None)}


def check(value, schema, doc, at="$"):
    if "$ref" in schema:
        node, owner = resolve(schema["$ref"], doc)
        return check(value, node, owner, at)
    for key in ("oneOf", "anyOf"):
        if key in schema:
            results = [check(value, s, doc, at) for s in schema[key]]
            good = sum(not r for r in results)
            if good == 0 or (key == "oneOf" and good > 1):
                return [f"{at}: {key} matched {good}: {min(results, key=len)[:2] if good == 0 else ''}"]
            return []
    if "const" in schema:
        return [] if value == schema["const"] else [f"{at}: not const {schema['const']}"]
    if "enum" in schema:
        return [] if value in schema["enum"] else [f"{at}: {value!r} not in enum"]
    errors, kind = [], schema.get("type")
    if isinstance(kind, list):
        options = [check(value, {**schema, "type": k}, doc, at) for k in kind]
        return [] if any(not o for o in options) else min(options, key=len)
    if kind in ("number", "integer"):
        if isinstance(value, bool) or not isinstance(value, (int, float)) or (kind == "integer" and int(value) != value):
            return [f"{at}: not {kind}"]
        for key, bad in (("minimum", lambda b: value < b), ("maximum", lambda b: value > b), ("exclusiveMinimum", lambda b: value <= b), ("exclusiveMaximum", lambda b: value >= b)):
            if key in schema and bad(schema[key]):
                errors.append(f"{at}: {key} {schema[key]}")
    elif kind and not isinstance(value, TYPES[kind]):
        return [f"{at}: not {kind}"]
    if isinstance(value, str):
        if len(value) < schema.get("minLength", 0) or ("pattern" in schema and not re.search(schema["pattern"], value)):
            errors.append(f"{at}: string bound")
    if isinstance(value, list):
        if not schema.get("minItems", 0) <= len(value) <= schema.get("maxItems", 1 << 60):
            errors.append(f"{at}: item count")
        for i, item in enumerate(value):
            errors += check(item, schema.get("items", {}), doc, f"{at}[{i}]")
    if isinstance(value, dict):
        props, extra = schema.get("properties", {}), schema.get("additionalProperties", True)
        errors += [f"{at}.{k}: missing" for k in schema.get("required", []) if k not in value]
        if len(value) < schema.get("minProperties", 0):
            errors.append(f"{at}: too few properties")
        for k, v in value.items():
            if k in props:
                errors += check(v, props[k], doc, f"{at}.{k}")
            elif extra is False:
                errors.append(f"{at}.{k}: unknown")
            elif isinstance(extra, dict):
                errors += check(v, extra, doc, f"{at}.{k}")
    return errors


def assigned(schema, doc):
    if "$ref" in schema:
        return assigned(*resolve(schema["$ref"], doc))
    return schema.get("type") == "object" and schema.get("required") == ["value"]


def wrap(values, schema, doc):
    return {k: {"value": v} if k in schema.get("properties", {}) and assigned(schema["properties"][k], doc) else v for k, v in values.items()}


KINDS = {"".join(p.capitalize() for p in s["$id"].split("/")[-2].split("-")): s for s in registry.values() if "/mutation/" in s["$id"]}


def mutation(entry):
    name, schema = entry["mutation"], KINDS[entry["mutation"]]
    return {"mutation": name[0].lower() + name[1:], **wrap(entry["payload"], schema, schema)}


def wire_diff(value):
    out = {}
    for key, body in value.items():
        if key == "project":
            out[key] = wrap(body, diff["$defs"]["ProjectPatch"], diff)
            continue
        entry_ref = diff["properties"][key]["additionalProperties"]
        entry_schema, _ = resolve(entry_ref["$ref"], diff)
        patched = next(c for c in entry_schema["oneOf"] if c["properties"]["entry"].get("const") == "Patched")
        patch, owner = resolve(patched["properties"]["value"]["$ref"], diff)
        out[key] = {}
        for ident, change in body.items():
            if change in ("Deleted", "Removed"):
                removed.add(change)
                out[key][ident] = {"entry": "Deleted"}
                continue
            (tag, inner), = change.items()
            out[key][ident] = {"entry": tag, "value": wrap(inner, patch, owner) if tag == "Patched" else inner}
    return out


def vertices(node):
    if isinstance(node, dict):
        if set(node) == {"x", "y", "bulge"}:
            return {"point": {"x": node["x"], "y": node["y"]}, "bulge": node["bulge"]}
        return {k: vertices(v) for k, v in node.items()}
    return [vertices(v) for v in node] if isinstance(node, list) else node


def steps(node):
    if isinstance(node, dict):
        if "mutation" in node and "payload" in node:
            yield node
        for v in node.values():
            yield from steps(v)
    elif isinstance(node, list):
        for v in node:
            yield from steps(v)


removed = set()
for path in sorted((HERE / "schema-fixtures-1223").glob("*.json")):
    fixture = vertices(json.loads(path.read_text()))
    failures, rejected, counts = [], [], [0, 0, 0]
    documents = [("input", fixture["input"])]
    for name, case in fixture.get("cases", {}).items():
        documents += [(f"cases.{name}.{k}", v) for k, v in case.items() if k not in ("orders",) and isinstance(v, dict)]
    for label, document in documents:
        project = document.get("project", {"name": "", "description": "", "author": "", "organization": "", "phase_names": [], "number": "", "client": "", "address": "", "status": "", "issue_date": "", "units": {"length": "Metre", "area": "SquareMetre", "volume": "CubicMetre", "angle": "Degree", "slope": "Percent", "length_precision": 2, "area_precision": 2, "volume_precision": 2, "angle_precision": 2}})
        counts[0] += 1
        failures += [f"{label} {e}" for e in check({"schema": "bim", **document, "project": project}, snapshot, snapshot)]
    for i, step in enumerate(steps(fixture)):
        errors = check(mutation(step), mutations, mutations)
        counts[1] += 1
        if step.get("outcome") == "rejected":
            rejected += [f"step {i} {step['mutation']} {e}" for e in errors]
        else:
            failures += [f"step {i} {step['mutation']} {e}" for e in errors]
        if "diff" in step:
            counts[2] += 1
            failures += [f"step {i} diff {e}" for e in check(wire_diff(step["diff"]), diff, diff)]
    print(path.name, "documents=%d mutations=%d diffs=%d" % tuple(counts), "OK" if not failures else f"FAIL {len(failures)}")
    for f in failures[:8]:
        print("   ", f[:400])
    for r in rejected:
        print("    (refused step, also outside the schema)", r[:200])
print("diff removal words used by fixtures:", sorted(removed))
print(len(KINDS), "mutation schemas,", len(mutations["oneOf"]), "in the union")
