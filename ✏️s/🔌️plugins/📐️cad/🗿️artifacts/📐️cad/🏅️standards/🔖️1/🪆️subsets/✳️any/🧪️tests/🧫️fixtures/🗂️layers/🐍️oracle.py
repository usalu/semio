"""🔮️ Reproduces the layer fixture with an independent reading of the layer rules; the mutation documents are validated by `jsonschema` against their published payload schemas."""

import json
from pathlib import Path

import jsonschema

HERE = Path(__file__).resolve().parent
SCHEMAS = HERE.parents[2] / "🧬️schema" / "🧬️mutations"
FIXTURE = json.loads((HERE / "🔣️.json").read_text(encoding="utf-8"))


def schema_of(kind):
    for descriptor in SCHEMAS.glob("*/🔣️.json"):
        data = json.loads(descriptor.read_text(encoding="utf-8"))
        if data["aggregateVariant"].lower() == kind.lower():
            return json.loads((descriptor.parent / "🧬️schema" / "🔣️.json").read_text(encoding="utf-8"))
    raise LookupError(kind)


layers = []
for mutation in FIXTURE["mutations"]:
    kind = mutation["mutation"]
    jsonschema.validate(mutation, schema_of(kind))
    if kind == "createLayer":
        layers.insert(mutation.get("index", len(layers)), dict(mutation["layer"]))
        continue
    at = next(index for index, layer in enumerate(layers) if layer["id"] == mutation["layerId"])
    if kind == "deleteLayer":
        del layers[at]
    elif kind == "reorderLayer":
        layers.insert(mutation["newIndex"], layers.pop(at))
    else:
        field = {"renameLayer": "name", "changeLayerColor": "color", "changeLayerMaterial": "material", "changeLayerHidden": "hidden", "changeLayerLocked": "locked"}[kind]
        layers[at][field] = next(value for key, value in mutation.items() if key.startswith("new"))
assert layers == FIXTURE["expectedLayers"], layers

by_id = {layer["id"]: layer for layer in layers}
assert len(FIXTURE["objects"]) == len(FIXTURE["presented"])
for item, expected in zip(FIXTURE["objects"], FIXTURE["presented"]):
    styling = item.get("styling", {})
    layer = by_id.get(styling.get("layer"), {})
    visible = not layer.get("hidden", False)
    locked = layer.get("locked", False)
    actual = {"id": item["id"], "visible": visible, "locked": locked, "pickable": visible and not locked, "color": styling.get("color") or layer.get("color"), "material": styling.get("material") or layer.get("material")}
    assert actual == expected, actual
print("layers: ok")
