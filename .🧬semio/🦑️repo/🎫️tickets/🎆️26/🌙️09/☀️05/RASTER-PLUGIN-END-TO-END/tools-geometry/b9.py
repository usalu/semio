import sys; sys.path.insert(0,'.'); from edit import edit
p="/Users/ueli/Documents/semio/✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🖨️mutate-raster-1/🐍️.py"
edit(p,('MEMBERS = ("schema", "id", "title", "layers", "assets")','MEMBERS = ("schema", "id", "title", "canvas", "layers", "assets")'),
 ('    "change-layer-transform": "changeLayerTransform",\n}','    "change-layer-transform": "changeLayerTransform",\n    "change-canvas": "changeCanvas",\n    "change-guides": "changeGuides",\n    "change-layer-clipping": "changeLayerClipping",\n}'),
 ('    "change-layer-transform",\n','    "change-layer-transform",\n    "change-canvas",\n    "change-guides",\n    "change-layer-clipping",\n'),
 ('    if set(node) != expected:\n','    if set(node) - {"clipping"} != expected:\n'),
 ('    if set(document) != set(MEMBERS):\n','    if set(document) - {"guides"} != set(MEMBERS):\n'),
 ('    if kind == "create-layer":\n        node = copy.deepcopy(mutation["layer"])\n','''    if kind == "change-canvas":
        if result["canvas"] != mutation["expected"]:
            raise AssertionError("Canvas revision mismatch")
        result["canvas"] = copy.deepcopy(mutation["canvas"])
    elif kind == "change-guides":
        if result.get("guides", []) != mutation["expected"]:
            raise AssertionError("Guide revision mismatch")
        result.pop("guides", None)
        if mutation["guides"]:
            result["guides"] = copy.deepcopy(mutation["guides"])
    elif kind == "create-layer":
        node = copy.deepcopy(mutation["layer"])
'''),
 ('        elif kind == "change-layer-visible":\n            node["visible"] = mutation["newVisible"]\n','''        elif kind == "change-layer-clipping":
            node.pop("clipping", None)
            if mutation["clipping"]:
                node["clipping"] = True
        elif kind == "change-layer-visible":
            node["visible"] = mutation["newVisible"]
'''),
 ('    kind = kind_of(mutation)\n    if kind == "create-layer":\n        return {"mutation": TAGS["delete-layer"]','''    kind = kind_of(mutation)
    if kind == "change-canvas":
        return {"mutation": TAGS[kind], "expected": mutation["canvas"], "canvas": copy.deepcopy(document["canvas"])}
    if kind == "change-guides":
        return {"mutation": TAGS[kind], "expected": mutation["guides"], "guides": copy.deepcopy(document.get("guides", []))}
    if kind == "create-layer":
        return {"mutation": TAGS["delete-layer"]'''),
 ('    if kind == "change-layer-visible":\n        return {"mutation"','    if kind == "change-layer-clipping":\n        return {"mutation": TAGS[kind], "layerId": node["id"], "clipping": node.get("clipping", False)}\n    if kind == "change-layer-visible":\n        return {"mutation"'),
 ('    for name in MEMBERS:\n        if restored[name] == original[name]:','    for name in (*MEMBERS, "guides"):\n        if restored.get(name) == original.get(name):'),
 ('    for name in MEMBERS:\n        if produced[name] != committed[name]:','    for name in (*MEMBERS, "guides"):\n        if produced.get(name) != committed.get(name):'))
s=open(p).read()
s=s.replace('json.dumps(restored[name], sort_keys=True), json.dumps(original[name], sort_keys=True)','json.dumps(restored.get(name), sort_keys=True), json.dumps(original.get(name), sort_keys=True)').replace('json.dumps(produced[name], sort_keys=True), json.dumps(committed[name], sort_keys=True)','json.dumps(produced.get(name), sort_keys=True), json.dumps(committed.get(name), sort_keys=True)')
open(p,"w").write(s)
