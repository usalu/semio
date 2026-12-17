from pathlib import Path
import json

from PIL import Image

fixture = json.loads(Path(__file__).with_name("resize-alpha.fixture.json").read_text())
source = fixture["source"]
target = fixture["target"]
width, height = source["width"], source["height"]
pixels = bytes(
    channel
    for _ in range(height)
    for x in range(width)
    for channel in (source["left"] if x < source["edgeX"] else source["right"])
)
image = Image.frombytes("RGBA", (width, height), pixels)
resized = image.resize((target["width"], target["height"]), Image.Resampling.BILINEAR)
for sample in target["samples"]:
    actual = resized.getpixel((sample["x"], 0))
    assert actual == tuple(sample["rgba"]), (sample, actual)
groups = [
    (31, (255, 0, 0, 255)),
    (1, (255, 0, 0, 191)),
    (1, (255, 0, 0, 64)),
    (31, (0, 0, 0, 0)),
]
row = b"".join(bytes(rgba) * count for count, rgba in groups)
expected = row * target["height"]
assert resized.tobytes() == expected
print("Pillow independently matched", len(expected), "RGBA bytes and the four transition pixels")
