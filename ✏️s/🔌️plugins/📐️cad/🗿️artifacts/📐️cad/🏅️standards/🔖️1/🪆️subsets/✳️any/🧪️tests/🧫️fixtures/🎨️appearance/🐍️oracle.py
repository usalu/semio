"""🔮️ Reproduces the appearance fixture: colours are read by Pillow's `ImageColor`, linearised after IEC 61966-2-1, and the STEP additions are resolved as an ISO 10303-21 reference graph."""

import json
import re
from pathlib import Path

from PIL import ImageColor

FIXTURE = json.loads((Path(__file__).resolve().parent / "🔣️.json").read_text(encoding="utf-8"))
MATERIAL_COLOURS = {"steel": "#8a929c", "timber": "#b98a54", "glass": "#9fc9d9"}

layers = {layer["id"]: layer for layer in FIXTURE["layers"]}
for case in FIXTURE["cases"]:
    styling = case["styling"]
    layer = layers.get(styling.get("layer"), {})
    colour = styling.get("color") or MATERIAL_COLOURS.get(styling.get("material")) or layer.get("color") or MATERIAL_COLOURS.get(layer.get("material"))
    assert (colour, styling.get("material") or layer.get("material")) == (case["color"], case["material"]), case["name"]

for row in FIXTURE["linear"]:
    channels = [value / 255 for value in ImageColor.getrgb(row["color"])]
    linear = [value / 12.92 if value <= 0.04045 else ((value + 0.055) / 1.055) ** 2.4 for value in channels]
    assert all(abs(a - b) < 1e-6 for a, b in zip(linear, row["linear"])), row

step = FIXTURE["step"]
entities = {int(number): body for number, body in re.findall(r"#(\d+)=([^;]*);", step["input"] + "".join(step["added"]))}
styled = [body for body in entities.values() if body.startswith("STYLED_ITEM")]
assert len(styled) == sum(colour is not None for colour in step["colors"])
for body in styled:
    assignment, item = (int(number) for number in re.findall(r"#(\d+)", body))
    assert entities[assignment].startswith("PRESENTATION_STYLE_ASSIGNMENT") and entities[item].startswith("MANIFOLD_SOLID_BREP")
print("appearance: ok")
