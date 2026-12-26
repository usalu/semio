"""python3 -I check-modelspace.py <document-copy fixture> <test log with EXPORT lines>: reads each export with `json` alone and
checks that every part of the fixture is in it, field by field, identities aside."""
import json
import sys


def bare(value, drop=("id",)):
    if isinstance(value, dict):
        return {key: bare(item, ()) for key, item in value.items() if key not in drop and item is not None}
    if isinstance(value, list):
        return [bare(item, ()) for item in value]
    return float(value) if isinstance(value, int) and not isinstance(value, bool) else value


def names(document):
    layers = {row["id"]: row["name"] for row in document["layers"]}
    nodes = {row["id"]: row["label"] for row in document["nodes"]}
    objects, rows = {}, []
    breps = {row["childId"]: row["snapshot"] for row in document["breps"]}
    for model in document["models"]:
        for element in model["semioModel"]["elements"]:
            fields = {p["key"]: p["value"]["value"] for s in element["psets"] if s["name"] == "cad" for p in s["properties"]}
            if "label" not in fields and "nameKind" not in fields:
                fields["label"] = element["id"].rsplit("-", 1)[-1]
            if "layer" in fields:
                fields["layer"] = layers[fields["layer"]]
            if "node" in fields:
                fields["node"] = nodes[fields["node"]]
            brep = element["geometry"].get("brepId")
            row = (model["id"], element["class"]["name"], bare(element["placement"]), bare(fields), bare(breps[brep]) if brep else None)
            objects[element["id"]] = json.dumps(row[:3] + (row[3].get("label"),), sort_keys=True)
            rows.append(json.dumps(row, sort_keys=True))
    return layers, objects, rows


def parts(document):
    layers, objects, rows = names(document)
    on = lambda row: {**bare(row), "layer": layers.get(row.get("layer", ""), "")}
    dump = lambda items: [json.dumps(item, sort_keys=True) for item in items]
    annotations = []
    for row in document["annotations"]:
        row = on(row)
        row["anchors"] = [{**anchor, "objectId": objects.get(anchor.get("objectId", ""), "")} for anchor in row["anchors"]]
        annotations.append(row)
    return {
        "objects": rows,
        "layers": dump(bare(row) for row in document["layers"]),
        "nodes": dump(bare(row) for row in document["nodes"]),
        "constructionPlanes": dump(on(row) for row in document["constructionPlanes"]),
        "annotations": dump(annotations),
        "references": dump({"model": model, **bare(row)} for model, rows_ in document["references"].items() for row in rows_),
        "drawings": dump(bare(row["snapshot"], ()) for row in document["drawings"]),
    }


fixture = parts(json.load(open(sys.argv[1], encoding="utf-8")))
exports = [line[7:] for line in open(sys.argv[2], encoding="utf-8", errors="replace") if line.startswith("EXPORT ")]
failed = not exports
for export in exports:
    written = parts(json.loads(export))
    for key, expected in fixture.items():
        missing = [row for row in expected if row not in written[key]]
        failed |= bool(missing)
        print(f"{key}: {len(expected) - len(missing)}/{len(expected)} of the fixture found among {len(written[key])}" + "".join(f"\n  missing {row[:400]}" for row in missing))
sys.exit(1 if failed else 0)
