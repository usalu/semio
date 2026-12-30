"""🧮️ Independent straight-RGBA reference with premultiplied bilinear contributions."""
import json
import math
from pathlib import Path

cases = json.loads(Path(__file__).with_name("raster-image-sample-cases.json").read_text())

def weights(fraction, size):
    coordinate = max(0, min(size - 1, fraction * size - 0.5))
    start = math.floor(coordinate)
    remaining = coordinate - start
    return [(start, 1 - remaining), (min(size - 1, start + 1), remaining)]

for case in cases:
    width, height = case["width"], case["height"]
    u, v = case["source"]
    values = case["pixels"]
    weighted = []
    for y, wy in weights(v, height):
        for x, wx in weights(u, width):
            offset = 4 * (y * width + x)
            red, green, blue, alpha = [value / 255 for value in values[offset:offset+4]]
            contribution = alpha * wx * wy
            weighted.append((red * contribution, green * contribution, blue * contribution, contribution))
    red, green, blue, alpha = [math.fsum(channel) for channel in zip(*weighted)]
    expected = case["expected"]
    if alpha:
        actual = (red / alpha, green / alpha, blue / alpha, alpha * case["opacity"])
        assert expected and all(math.isclose(a, b, abs_tol=1e-12) for a,b in zip(actual, expected)), case["id"]
    else:
        assert expected is None, case["id"]
print(f"{len(cases)} independent premultiplied interpolation cases passed")
