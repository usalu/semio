"""🎬️ Writes the `✅apply` vector of `change-product-configuration` on the demo document of the route: the kvs of the valve is doubled, its curve stays."""
import copy
import json
import os
import pathlib

FOLDER = pathlib.Path(os.environ["A"]) / "🧪️tests/🧫️fixtures/🧬️mutations/🎛️change-product-configuration"


def bag():
    """🧩️ An empty extension bag."""
    return {"fields": {}}


def record(*fields):
    """🧾️ A native record from its fields."""
    return {"family": fields[0], "fields": list(fields), "extensions": bag()}


def attributes():
    """🚰️ The attributes both demo products carry."""
    return {"kind": "valveHeating", "dn": 50, "kvsM3S": 0.00125, "pressureClass": "PN16", "connectionType": "flange", "authorityMin": 0.3, "authorityMax": 0.7}


VALVE = ("210", "dn", "50", "kvs", "4.5", "pressure_class", "PN16", "connection_type", "flange", "authority_min", "0.3", "authority_max", "0.7")
ARTICLE = ("700", "1", *[""] * 33, "3", *[""] * 5, "0")


def product(article, group, german, english, records, configuration, accessories, components):
    """📦️ A catalogue product of sheet 2."""
    return {
        "id": article,
        "identity": {"manufacturerCode": "DEMO", "productGroup": group, "articleNumber": article},
        "title": [{"locale": "de", "text": german}, {"locale": "en", "text": english}],
        "sheet": 2,
        "records": [record("100", "DEMO", group, article, "2"), *records],
        "configuration": configuration,
        "accessories": accessories,
        "components": components,
        "extensions": bag(),
    }


template = json.loads((FOLDER / "🔗️synced/🔣️.before.json").read_text(encoding="utf-8"))
before = copy.deepcopy(template)
before["catalog"]["file"]["recordCount"] = 9
before["catalog"]["products"] = [
    product(
        "VLV-50-001", "HV", "Stellventil DN50", "Control valve DN50",
        [record("110", "cfg.VLV-50-001", "geom-valve-50", "curve-kvs"), record("200", "geom-valve-50", "0.15", "0.20", "0.10"), record(*VALVE), record("400", "curve-kvs", "0", "0", "100", "4.5"), record(*ARTICLE)],
        {"id": "cfg.VLV-50-001", "attributes": attributes(), "geometryRef": "geom-valve-50", "functionRefs": ["curve-kvs"]},
        [{"accessoryId": "ACT-01", "required": True, "quantity": 1}], [{"componentId": "ACT-01", "quantity": 1}],
    ),
    product("ACT-01", "ACT", "Stellantrieb", "Actuator", [record(*VALVE), record(*ARTICLE)], {"id": "cfg.ACT-01", "attributes": attributes(), "geometryRef": None, "functionRefs": []}, [], []),
]
before["editionProfile"] = {}
before["limits"]["maxFileBytes"] = 16777216
before["geometry"] = {
    "geom-valve-50": {
        "id": "geom-valve-50",
        "bbox": {"minX": 0.0, "minY": 0.0, "minZ": 0.0, "maxX": 0.15, "maxY": 0.2, "maxZ": 0.1},
        "connections": [{"id": "in", "medium": "water", "position": [0.0, 0.1, 0.05], "direction": [-1.0, 0.0, 0.0], "diameterMm": 50.0}],
        "parameters": {"clearance": 0.01, "scale": 1.0},
    }
}
before["curves"]["curve-kvs"]["yUnit"]["siFactor"] = 1.0 / 3600.0
configuration = copy.deepcopy(before["catalog"]["products"][0]["configuration"])
configuration["attributes"]["kvsM3S"] = 0.0025
after = copy.deepcopy(before)
after["catalog"]["products"][0]["configuration"] = configuration
after["catalog"]["products"][0]["records"][3]["fields"][4] = "9"
diff = json.loads((FOLDER / "🔗️synced/🔣️.diff.json").read_text(encoding="utf-8"))
diff["products"]["modified"] = [{"id": "VLV-50-001", "patch": {"title": None, "configuration": configuration, "records": after["catalog"]["products"][0]["records"]}}]
mutation = {"ChangeProductConfiguration": {"id": "VLV-50-001", "newConfiguration": configuration}}
for name, value in {"before": before, "after": after, "diff": diff, "mutation": mutation, "outcome": {"status": "applied"}}.items():
    (FOLDER / "✅apply" / f"🔣️.{name}.json").write_text(json.dumps(value, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
