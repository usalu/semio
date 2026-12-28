"""🧊️ Rewrites the unrecorded golden document of the first release from today's fixtures. Run after the last change of the
stored form and before the first compiled run records the bytes: python3 -I -B golden-document.py"""
import glob, json, os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, *[".."] * 7))
DRAW = os.path.join(ROOT, "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing")
TESTS = os.path.join(DRAW, "🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures")
RECORD = os.path.join(DRAW, "🧪️tests/🧫️fixtures/🧊️first-release/🔣️.json")


def read(path):
    with open(path, encoding="utf-8") as handle:
        return json.load(handle)


found = {}


def walk(value):
    if isinstance(value, dict):
        if value.get("kind") in ("shape", "boolean", "trace") and "transform" in value and "attributes" in value:
            found.setdefault(value["kind"], value)
        for child in value.values():
            walk(child)
    elif isinstance(value, list):
        for child in value:
            walk(child)


record = read(RECORD)
if record["golden"]["pack"] is not None:
    sys.exit("the released archive is recorded; its document never changes")
document = read(os.path.join(TESTS, "🧾️all-fields/🔣️.json"))["document"]
for path in sorted(glob.glob(os.path.join(TESTS, "🎬️scene/**/🔣️.json"), recursive=True)):
    walk(read(path))
for kind in ("shape", "boolean", "trace"):
    layer = dict(found[kind])
    layer["id"] = layer["name"] = "released-" + kind
    if kind == "boolean":
        layer["children"] = ["released-shape", "released-shape"]
    document["layers"].append(layer)
record["golden"]["document"] = document
with open(RECORD, "w", encoding="utf-8") as handle:
    handle.write(json.dumps(record, indent=2, ensure_ascii=False) + "\n")
