"""Independent oracle of `evolveToSchemaV1`: prints the evolved value and the three reports of every case of the vectors."""
import copy, json, sys


def resolve(doc, node):
    for _ in range(32):
        ref = node.get("$ref") if isinstance(node, dict) else None
        if not isinstance(ref, str) or not ref.startswith("#/"):
            break
        target = doc
        for part in ref[2:].split("/"):
            target = target.get(part.replace("~1", "/").replace("~0", "~")) if isinstance(target, dict) else None
        if not isinstance(target, dict):
            break
        node = target
    return node


def evolve(doc, value):
    filled, dropped, waived = [], [], []

    def walk(schema, data, path, root):
        node = resolve(doc, schema)
        if isinstance(data, list) and isinstance(node.get("items"), dict):
            return [walk(node["items"], item, "%s/%d" % (path, i), False) for i, item in enumerate(data)]
        if not isinstance(data, dict) or not isinstance(node.get("properties"), dict):
            return data
        props, out = node["properties"], {}
        for key, item in data.items():
            if key not in props:
                if node.get("additionalProperties") is False:
                    dropped.append("%s/%s" % (path, key))
                else:
                    out[key] = item
                continue
            out[key] = walk(props[key], item, "%s/%s" % (path, key), False)
        for key, child in props.items():
            if key in out:
                continue
            r = resolve(doc, child)
            if "default" in r:
                out[key] = copy.deepcopy(r["default"])
                filled.append("%s/%s" % (path, key))
            elif root and key in node.get("required", []):
                waived.append("%s/%s" % (path, key))
        return out

    result = walk(doc, value, "", True)
    required = [name for name in doc.get("required", []) if "/" + name not in waived]
    return {"value": result, "filled": filled, "dropped": dropped, "waived": waived, "required": required}


if __name__ == "__main__":
    data = json.load(open(sys.argv[1], encoding="utf8"))
    print(json.dumps([evolve(case["schema"], case["value"]) for case in data["cases"]], sort_keys=True, ensure_ascii=False))
