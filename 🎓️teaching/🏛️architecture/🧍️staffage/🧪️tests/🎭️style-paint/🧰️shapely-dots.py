"""🎭️ Oracle of the style paint: shapely for the geometry (band areas, dot containment, dot coverage), an independent FNV-1a and mulberry32 for the seeded streams, and the sRGB relative luminance for the screentone coverage. Usage: 🐍️.py <fixture.json> <observed.json>; prints one JSON document."""
import json
import math
import sys

from shapely.geometry import Point, Polygon, box
from shapely.ops import unary_union

fixture = json.load(open(sys.argv[1], encoding="utf8"))
observed = json.load(open(sys.argv[2], encoding="utf8"))
lo, hi = fixture["square"]["minMm"], fixture["square"]["maxMm"]
square = box(lo, lo, hi, hi)
shadow = fixture["shadow"]


def fnv1a(text):
    h = 2166136261
    for unit in text.encode("ascii"):
        h = ((h ^ unit) * 16777619) & 0xFFFFFFFF
    return h


def mulberry32(seed, count):
    a, out = seed & 0xFFFFFFFF, []
    for _ in range(count):
        a = (a + 0x6D2B79F5) & 0xFFFFFFFF
        t = (((a ^ (a >> 15)) * (1 | a)) & 0xFFFFFFFF)
        t = ((t + (((t ^ (t >> 7)) * (61 | t)) & 0xFFFFFFFF)) & 0xFFFFFFFF) ^ t
        out.append(((t ^ (t >> 14)) & 0xFFFFFFFF) / 4294967296)
    return out


def luminance(hex_colour):
    channels = [int(hex_colour[i : i + 2], 16) / 255 for i in (1, 3, 5)]
    linear = [c / 12.92 if c <= 0.03928 else ((c + 0.055) / 1.055) ** 2.4 for c in channels]
    return 0.2126 * linear[0] + 0.7152 * linear[1] + 0.0722 * linear[2]


def band_areas(steps):
    corners = [(lo, lo), (hi, lo), (hi, hi), (lo, hi)]
    along = [x * shadow["x"] + y * shadow["y"] for x, y in corners]
    low, width = min(along), (max(along) - min(along)) / steps
    areas = []
    for k in range(1, steps):
        c = low + k * width
        far = 1000.0
        px, py = shadow["x"] * c, shadow["y"] * c
        tx, ty = -shadow["y"], shadow["x"]
        half = Polygon([(px + tx * far, py + ty * far), (px - tx * far, py - ty * far), (px - tx * far + shadow["x"] * far, py - ty * far + shadow["y"] * far), (px + tx * far + shadow["x"] * far, py + ty * far + shadow["y"] * far)])
        areas.append(square.intersection(half).area)
    return areas


def dots_report(dots, container):
    circles = [Point(d["x"], d["y"]).buffer(d["r"], 64) for d in dots]
    return {"count": len(dots), "inside": all(container.buffer(1e-6).contains(c) for c in circles), "unionArea": unary_union(circles).area if circles else 0.0}


shifted = square
if "halftoneShift" in observed:
    from shapely import affinity
    shifted = affinity.translate(square, observed["halftoneShift"]["x"], observed["halftoneShift"]["y"])
paper, ink = fixture["palette"]["paper"]["light"], fixture["palette"]["ink"]["light"]
span = luminance(ink) - luminance(paper)
print(json.dumps({
    "prng": [{"seed": s, "hash": fnv1a(s), "values": mulberry32(fnv1a(s), 3)} for s in fixture["seeds"]],
    "squareArea": square.area,
    "bandAreas": band_areas(observed["steps"]),
    "tone": dots_report(observed["toneDots"], square),
    "halftone": dots_report(observed["halftoneDots"], shifted) | {"shadowSide": all(((d["x"] - shifted.centroid.x) * shadow["x"] + (d["y"] - shifted.centroid.y) * shadow["y"]) > -1e-6 for d in observed["halftoneDots"])},
    "coverage": (luminance(fixture["greyCoverage"]["swatch"]) - luminance(paper)) / span,
    "luminance": {name: luminance(colour) for name, colour in fixture["palette"]["swatches"].items()},
}))
