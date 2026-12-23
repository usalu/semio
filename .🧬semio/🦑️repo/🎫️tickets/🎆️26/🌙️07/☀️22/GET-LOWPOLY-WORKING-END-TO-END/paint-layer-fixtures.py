#!/usr/bin/env python3
"""🧫️ Writes the committed quintets of `reorder-paint-layer` and `duplicate-paint-layer`: the after-snapshot is plain Python list surgery."""
import copy
import json
import pathlib

SUBSET = pathlib.Path(__file__).resolve().parents[7] / "✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any"
FIXTURES = SUBSET / "🧪️tests/🧫️fixtures/🧬️mutations"


def read(path):
    return json.loads(path.read_text(encoding="utf-8"))


def write(path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(value, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def layer(name, opacity, blend, visible=True):
    return {"blendMode": blend, "name": name, "opacity": opacity, "pixels": "", "visible": visible}


TEMPLATE = FIXTURES / "➕️insert-paint-layer/🪜️stacks"
SNAPSHOT = read(TEMPLATE / "📸️snapshot/⬅️before/🔣️.json")
DIFF = read(TEMPLATE / "🔺️diff/🔣️.json")


def quintet(folder, stack, mutation, after_stack, edits):
    before = copy.deepcopy(SNAPSHOT)
    before["objects"][0]["paintLayers"] = stack
    after = copy.deepcopy(before)
    after["objects"][0]["paintLayers"] = after_stack
    diff = copy.deepcopy(DIFF)
    diff["objects"]["modified"][0]["patch"]["paintLayers"]["edits"] = edits
    root = FIXTURES / folder
    write(root / "📸️snapshot/⬅️before/🔣️.json", before)
    write(root / "📸️snapshot/➡️after/🔣️.json", after)
    write(root / "🦠️mutation/🔣️.json", mutation)
    write(root / "🔺️diff/🔣️.json", diff)
    write(root / "🎯️outcome/🔣️.json", {"status": "applied"})


OBJECT = SNAPSHOT["objects"][0]["id"]
BASE, DETAIL, SHINE = layer("Base", 1.0, "normal"), layer("Detail", 0.5, "multiply"), layer("Shine", 0.25, "screen", False)

quintet("↕️reorder-paint-layer/↕️lowers", [BASE, DETAIL, SHINE], {"ReorderPaintLayer": {"objectId": OBJECT, "index": 2, "newIndex": 0}}, [SHINE, BASE, DETAIL], [{"op": "move", "index": 2, "to": 0}])
COPY = dict(BASE, id="layer-copy", name="Base 2")
quintet("👯️duplicate-paint-layer/👯️copies", [BASE, DETAIL], {"DuplicatePaintLayer": {"objectId": OBJECT, "index": 0, "newName": "Base 2", "newId": "layer-copy"}}, [BASE, COPY, DETAIL], [{"op": "insert", "index": 1, "layer": COPY}])
