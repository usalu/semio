"""🐍️ Independent model of a persisted record declaration. argv[1] is a JSON document {schema, definition, disk: [{key, files, valid}]}: `files` maps a part name to what its file holds (a JSON value, or a string of raw text), `valid` maps a part name to whether a JSON Schema validator accepted it. Prints the closure of the parts' definitions, the versioned closure, its fingerprint, the write and removal order, the paths of a key and the verdict a reader must give for every file set."""
import hashlib
import json
import re
import sys


def references(node, found):
    if isinstance(node, list):
        for item in node:
            references(item, found)
    elif isinstance(node, dict):
        for key, value in node.items():
            if key == "$ref" and isinstance(value, str):
                match = re.match(r"^#/definitions/([^/]+)", value)
                if match:
                    found.add(match.group(1))
            else:
                references(value, found)


def closure(definitions, roots):
    seen, queue = set(), list(roots)
    while queue:
        name = queue.pop(0)
        if name in seen:
            continue
        seen.add(name)
        found = set()
        references(definitions.get(name), found)
        queue.extend(sorted(found))
    return sorted(seen)


def canonical(value):
    if isinstance(value, list):
        return [canonical(item) for item in value]
    if isinstance(value, dict):
        return {key: canonical(value[key]) for key in sorted(value) if key != "description"}
    return value


def fingerprint(definitions, names):
    text = json.dumps(canonical({name: definitions[name] for name in names}), separators=(",", ":"), ensure_ascii=False)
    return hashlib.sha256(text.encode("utf-8")).hexdigest()


def verdict(declaration, case):
    files, valid = case["files"], case["valid"]
    fmt_part, index = declaration["format"]["part"], declaration["index"]
    identity = files.get(fmt_part)
    fmt = identity[declaration["format"]["field"]] if valid.get(fmt_part) else None
    value = files.get(index)
    if isinstance(value, str):
        value = None
    if fmt != declaration["format"]["version"]:
        return {"kind": "foreign", "format": fmt, "value": value}
    parts = {}
    for part in declaration["parts"]:
        name = part["name"]
        if name == fmt_part:
            continue
        ok = name in files and valid.get(name, False)
        if part["presence"] == "required" and not ok:
            return {"kind": "foreign", "format": fmt, "value": value}
        if ok:
            parts[name] = files[name]
    return {"kind": "current", "format": fmt, "parts": parts}


def main():
    case = json.loads(sys.argv[1])
    definitions = case["schema"]["definitions"]
    declaration = definitions[case["definition"]]["const"]
    parts = declaration["parts"]
    every = closure(definitions, [part["definition"] for part in parts])
    versioned = closure(definitions, [part["definition"] for part in parts if part["versioned"]])
    key = case["key"]
    print(json.dumps({
        "closure": every,
        "versionedClosure": versioned,
        "fingerprint": fingerprint(definitions, versioned),
        "writeOrder": [part["name"] for part in parts],
        "removeOrder": [part["name"] for part in reversed(parts)],
        "paths": {part["name"]: "/".join([declaration["folder"], key + part["suffix"]]) for part in parts},
        "keys": [{"file": name, "key": name[: -len(suffix)] if name.endswith(suffix) and re.fullmatch(declaration["key"].lstrip("^").rstrip("$"), name[: -len(suffix)]) else None} for name in case["files"] for suffix in [next(part["suffix"] for part in parts if part["name"] == declaration["index"])]],
        "disk": [verdict(declaration, item) for item in case["disk"]],
    }, ensure_ascii=False))


main()
