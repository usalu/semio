#!/usr/bin/env python3
"""🔲️ Writes the committed quintets of `resize-paint-texture`: Pillow's nearest resampling is the independent oracle."""
import base64
import copy
import json
import pathlib

from PIL import Image

SUBSET = pathlib.Path(__file__).resolve().parents[7] / "✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any"
FIXTURES = SUBSET / "🧪️tests/🧫️fixtures/🧬️mutations"


def read(path):
    return json.loads(path.read_text(encoding="utf-8"))


def write(path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(value, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def encoded(image):
    return base64.b64encode(image.tobytes()).decode()


def picture(side):
    image = Image.new("RGBA", (side, side), (0, 0, 0, 0))
    for y in range(side):
        for x in range(side):
            if (x + y) % 3 != 0:
                image.putpixel((x, y), (x * 255 // side, y * 255 // side, 128, 255))
    return image


def layer(name, pixels):
    return {"blendMode": "normal", "name": name, "opacity": 1.0, "pixels": pixels, "visible": True}


TEMPLATE = FIXTURES / "↕️reorder-paint-layer/↕️lowers"
SNAPSHOT = read(TEMPLATE / "📸️snapshot/⬅️before/🔣️.json")
DIFF = read(TEMPLATE / "🔺️diff/🔣️.json")
OBJECT = SNAPSHOT["objects"][0]["id"]


def sized(document, side):
    record = document["objects"][0]
    record.pop("textureSize", None)
    if side != 256:
        record["textureSize"] = side
    return document


def quintet(folder, side, size):
    source = picture(side)
    target = source.resize((size, size), Image.Resampling.NEAREST)
    before = copy.deepcopy(SNAPSHOT)
    before["objects"][0]["paintLayers"] = [layer("Base", encoded(source)), layer("Empty", "")]
    sized(before, side)
    after = copy.deepcopy(before)
    after["objects"][0]["paintLayers"][0]["pixels"] = encoded(target)
    sized(after, size)
    diff = copy.deepcopy(DIFF)
    entry = diff["objects"]["modified"][0]["patch"]
    entry["paintLayers"]["edits"] = [{"op": "replace", "index": 0, "layer": after["objects"][0]["paintLayers"][0]}]
    entry["patch"]["textureSize"] = size
    root = FIXTURES / "🔲️resize-paint-texture" / folder
    write(root / "📸️snapshot/⬅️before/🔣️.json", before)
    write(root / "📸️snapshot/➡️after/🔣️.json", after)
    write(root / "🦠️mutation/🔣️.json", {"ResizePaintTexture": {"objectId": OBJECT, "size": size, "smooth": False}})
    write(root / "🔺️diff/🔣️.json", diff)
    write(root / "🎯️outcome/🔣️.json", {"status": "applied"})


quintet("🔲️grows", 16, 32)
quintet("🗜️shrinks", 32, 16)
