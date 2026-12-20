import importlib.util, json, re, sys

def check(schema, node, value, path="$"):
    if "$ref" in node:
        return check(schema, schema["definitions"][node["$ref"].split("/")[-1]], value, path)
    if "anyOf" in node:
        return any(check(schema, option, value, path) for option in node["anyOf"])
    if "const" in node and value != node["const"]:
        return False
    if "enum" in node and value not in node["enum"]:
        return False
    kind = node.get("type")
    kinds = kind if isinstance(kind, list) else [kind] if kind else []
    def is_type(name):
        return {"object": isinstance(value, dict), "array": isinstance(value, list), "string": isinstance(value, str), "boolean": isinstance(value, bool), "null": value is None, "integer": isinstance(value, int) and not isinstance(value, bool), "number": isinstance(value, (int, float)) and not isinstance(value, bool)}[name]
    if kinds and not any(is_type(name) for name in kinds):
        return False
    if isinstance(value, str):
        if "pattern" in node and not re.search(node["pattern"], value):
            return False
        if len(value) < node.get("minLength", 0) or len(value) > node.get("maxLength", 1 << 30):
            return False
    if isinstance(value, (int, float)) and not isinstance(value, bool) and "minimum" in node and value < node["minimum"]:
        return False
    if isinstance(value, list):
        if len(value) < node.get("minItems", 0) or len(value) > node.get("maxItems", 1 << 30):
            return False
        if "items" in node and not all(check(schema, node["items"], item, path) for item in value):
            return False
    if isinstance(value, dict):
        if any(name not in value for name in node.get("required", [])):
            return False
        if len(value) > node.get("maxProperties", 1 << 30):
            return False
        props = node.get("properties", {})
        extra = node.get("additionalProperties", True)
        for name, item in value.items():
            if name in props:
                if not check(schema, props[name], item, path):
                    return False
            elif extra is False:
                return False
            elif isinstance(extra, dict) and not check(schema, extra, item, path):
                return False
    return True

def validate(schema, definition, value):
    try:
        import jsonschema
        jsonschema.validate(value, {"$schema": schema["$schema"], "definitions": schema["definitions"], "$ref": "#/definitions/" + definition})
        return True
    except ImportError:
        return check(schema, schema["definitions"][definition], value)
    except Exception:
        return False

WORD = re.compile(r"^@?[A-Za-z0-9][A-Za-z0-9._:@/+-]{0,199}$")

def valid_path(path):
    if not path or len(path) > 1024 or path.startswith("/") or "\\" in path or re.match(r"^[A-Za-z]:", path):
        return False
    if any(ord(ch) < 0x20 or ord(ch) == 0x7F for ch in path):
        return False
    return all(part not in ("", ".", "..") for part in path.split("/"))

def table(catalogue, unbound):
    rows = {}
    for op in catalogue["operations"]:
        if op["name"] in unbound:
            continue
        remote = op.get("remote")
        if remote and remote["mode"] == "allowed":
            rows[" ".join([op["name"]] + ([remote["verb"]] if "verb" in remote else []))] = ([op["name"]] + ([remote["verb"]] if "verb" in remote else []), remote)
        for sub in op.get("subcommands", []):
            remote = sub.get("remote")
            if remote and remote["mode"] == "allowed":
                rows[op["name"] + " " + sub["name"]] = ([op["name"], sub["name"]], remote)
    return rows

def resolve(rows, name_pattern, case):
    row = rows.get(case["id"])
    if row is None:
        return {"ok": False, "code": "refused-operation"}
    prefix, spec = row
    declared = {item["name"]: item for item in spec["arguments"]}
    arguments = case["arguments"]
    if any(name not in declared for name in arguments):
        return {"ok": False, "code": "refused-argument"}
    flags, positional, paths = [], [], False
    for item in spec["arguments"]:
        value = arguments.get(item["name"])
        kind = item["kind"]
        if kind == "flag":
            if value is None or value is False:
                continue
            if value is not True:
                return {"ok": False, "code": "refused-argument"}
            flags.append(item["flag"])
        elif kind in ("choice", "token"):
            if value is None:
                continue
            good = isinstance(value, str) and (value in item["values"] if kind == "choice" else re.search(item["pattern"], value))
            if not good:
                return {"ok": False, "code": "refused-argument"}
            flags.append(item["flag"] + "=" + value)
        else:
            entries = [] if value is None else value if isinstance(value, list) else [value]
            lower, upper = item.get("min", 0), item.get("max", 64)
            if len(entries) < lower or len(entries) > upper or not all(isinstance(entry, str) for entry in entries):
                return {"ok": False, "code": "refused-argument"}
            test = valid_path if kind == "paths" else (lambda entry: re.search(name_pattern, entry)) if kind == "names" else (lambda entry: WORD.search(entry))
            if not all(test(entry) for entry in entries):
                return {"ok": False, "code": "refused-argument"}
            paths = paths or (kind == "paths" and len(entries) > 0)
            positional += entries
    return {"ok": True, "argv": prefix + flags + (["--"] if paths else []) + positional}

request = json.load(sys.stdin)
schema = request["schema"]
rows = table(request["catalogue"], schema["policy"]["unboundNativeOperations"])
pattern = schema["policy"]["clean"]["namePattern"]
out = {
    "valid": [[definition, validate(schema, definition, value)] for definition, values in request["valid"].items() for value in values],
    "invalid": [validate(schema, row["definition"], row["value"]) for row in request["invalid"]],
    "resolve": [resolve(rows, pattern, case) for case in request["resolve"]],
    "validator": "jsonschema" if "jsonschema" in sys.modules or importlib.util.find_spec("jsonschema") else "builtin",
}
print(json.dumps(out))
