"""🎭️ Oracle of the style paint: shapely for the geometry (band areas), an independent FNV-1a and mulberry32 for the seeded streams, the sRGB relative luminance for the screentone coverage, and the expected items, colours, widths and codes read from the vectors of the fixture, none of it shared with the owned paint.

The dots of the screentone and the halftone are measured by this file run as a command line (`🐍️.py <fixture.json> <observed.json>`), which the subject runs on its own dots.

@see https://shapely.readthedocs.io/en/stable/manual.html
@see ./🥒️.feature
"""
import json
from pathlib import Path

from shapely.geometry import Point, Polygon, box
from shapely.ops import unary_union

try:
    from semio_repo_test import Adapter, Outcome
except ImportError:
    Adapter = Outcome = None

ROOT = Path(__file__).resolve().parent.parent.parent
FIXTURE = json.loads((ROOT / "🧫️fixtures/🎭️style-paint/🔣️.json").read_text(encoding="utf-8"))
STYLE = json.loads((ROOT / "🧫️fixtures/🎭️styles/style/🔣️.json").read_text(encoding="utf-8"))["style"]
LO, HI, WEIGHT = FIXTURE["square"]["minMm"], FIXTURE["square"]["maxMm"], FIXTURE["square"]["weightMm"]
SQUARE = box(LO, LO, HI, HI)
SHADOW = FIXTURE["shadow"]
SWATCHES = FIXTURE["palette"]["swatches"]
PAPER = FIXTURE["palette"]["paper"]["light"]
INK = FIXTURE["palette"]["ink"]["light"]
VARIANT = FIXTURE["variant"]


def fnv1a(text):
    h = 2166136261
    for unit in text.encode("ascii"):
        h = ((h ^ unit) * 16777619) & 0xFFFFFFFF
    return h


def mulberry32(seed, count):
    a, out = seed & 0xFFFFFFFF, []
    for _ in range(count):
        a = (a + 0x6D2B79F5) & 0xFFFFFFFF
        t = ((a ^ (a >> 15)) * (1 | a)) & 0xFFFFFFFF
        t = ((t + (((t ^ (t >> 7)) * (61 | t)) & 0xFFFFFFFF)) & 0xFFFFFFFF) ^ t
        out.append(((t ^ (t >> 14)) & 0xFFFFFFFF) / 4294967296)
    return out


def luminance(colour):
    channels = [int(colour[i : i + 2], 16) / 255 for i in (1, 3, 5)]
    linear = [c / 12.92 if c <= 0.03928 else ((c + 0.055) / 1.055) ** 2.4 for c in channels]
    return 0.2126 * linear[0] + 0.7152 * linear[1] + 0.0722 * linear[2]


def band_areas(steps):
    corners = [(LO, LO), (HI, LO), (HI, HI), (LO, HI)]
    along = [x * SHADOW["x"] + y * SHADOW["y"] for x, y in corners]
    low, width = min(along), (max(along) - min(along)) / steps
    areas = []
    for k in range(1, steps):
        c = low + k * width
        far = 1000.0
        px, py = SHADOW["x"] * c, SHADOW["y"] * c
        tx, ty = -SHADOW["y"], SHADOW["x"]
        half = Polygon([(px + tx * far, py + ty * far), (px - tx * far, py - ty * far), (px - tx * far + SHADOW["x"] * far, py - ty * far + SHADOW["y"] * far), (px + tx * far + SHADOW["x"] * far, py + ty * far + SHADOW["y"] * far)])
        areas.append(round(SQUARE.intersection(half).area, 6))
    return areas


def seeded_streams(ctx):
    return Outcome([{"seed": seed, "hash": fnv1a(seed), "values": mulberry32(fnv1a(seed), 3)} for seed in FIXTURE["seeds"]])


def flat_wash(ctx):
    red = SWATCHES["red"]
    wash = FIXTURE["paints"]["wash"]["fill"]
    shape = [["shape:block", red]]
    ids = ["knockout:block", "shape:block"] + ["wash:block:%d" % layer for layer in range(1, wash["layers"] - 1 + 1)] + ["edge:block"]
    return Outcome({
        "flat": shape,
        "untreated": [shape] * 4,
        "washIds": ids,
        "washFills": [{"color": red, "opacity": wash["opacity"]}] * 3,
        "washEdge": [VARIANT["darker0.4Red"]],
        "lineView": [["shape:block", PAPER]],
        "glazing": [0, {"color": red}],
        "refusal": "style-swatch-unknown",
    })


def screentone(ctx):
    grey = FIXTURE["greyCoverage"]["swatch"]
    span = luminance(INK) - luminance(PAPER)
    return Outcome({
        "black": [["shape:block", INK]],
        "white": [["shape:block", PAPER]],
        "grey": [["shape:block", PAPER], ["tone:block", INK]],
        "coverage": round((luminance(grey) - luminance(PAPER)) / span, 6),
        "greyLuminance": round(luminance(SWATCHES["grey"]), 6),
    })


def bands(ctx):
    steps = FIXTURE["paints"]["bands"]["fill"]["steps"]
    return Outcome({"items": [["shape:block", SWATCHES["red"]], ["band:block:1", VARIANT["mid"]], ["band:block:2", VARIANT["darker0.4Red"]]], "areas": band_areas(steps)})


def halftone(ctx):
    shift = FIXTURE["paints"]["halftone"]["fill"]["misregisterMm"]
    return Outcome({"plateOrigin": [round(LO + SHADOW["x"] * shift, 6), round(LO + SHADOW["y"] * shift, 6)], "plateColor": SWATCHES["red"], "dotColor": VARIANT["halftoneInk"]})


def outlines(ctx):
    roles = FIXTURE["outlineRoles"]
    glow = FIXTURE["glow"]
    return Outcome({
        "uniform": [["outline:block:0", WEIGHT, "round"]],
        "brush": round(WEIGHT * FIXTURE["outlines"]["brush"]["factor"], 6),
        "glow": [[round(WEIGHT * factor, 6) for factor in glow["widthFactors"]], glow["opacities"]],
        "pencil": [round(WEIGHT * 0.5, 6), 0.75],
        "roles": [roles["bodyInSolid"], roles["detailInSolid"], roles["bodyInLine"]],
        "lineRoles": [1, 0, 0, 1],
    })


def palette_raster(ctx):
    return Outcome({"paintedAreaRatio": round(SQUARE.area / SQUARE.area, 1), "unknownColours": []})


def style_through_depict(ctx):
    return Outcome({"style": "goofy", "background": STYLE["paper"]["light"], "refusals": ["style-analytic-view", "style-mismatch", "style-mismatch", "style-unavailable"]})


def adapter() -> Adapter:
    return (
        Adapter("python")
        .oracle("seeded-streams", seeded_streams)
        .oracle("flat-wash", flat_wash)
        .oracle("screentone", screentone)
        .oracle("bands", bands)
        .oracle("halftone", halftone)
        .oracle("outlines", outlines)
        .oracle("palette-raster", palette_raster)
        .oracle("style-through-depict", style_through_depict)
    )


def dots_report(dots, container):
    circles = [Point(d["x"], d["y"]).buffer(d["r"], 64) for d in dots]
    return {"count": len(dots), "inside": all(container.buffer(1e-6).contains(c) for c in circles), "unionArea": unary_union(circles).area if circles else 0.0}


def dots_command(fixture_file, observed_file):
    """📏 Measures the dots the subject drew: containment, union area, shadow side and coverage, printed as one JSON document."""
    observed = json.load(open(observed_file, encoding="utf8"))
    shifted = SQUARE
    if "halftoneShift" in observed:
        from shapely import affinity
        shifted = affinity.translate(SQUARE, observed["halftoneShift"]["x"], observed["halftoneShift"]["y"])
    span = luminance(INK) - luminance(PAPER)
    print(json.dumps({
        "prng": [{"seed": s, "hash": fnv1a(s), "values": mulberry32(fnv1a(s), 3)} for s in FIXTURE["seeds"]],
        "squareArea": SQUARE.area,
        "bandAreas": band_areas(observed["steps"]),
        "tone": dots_report(observed["toneDots"], SQUARE),
        "halftone": dots_report(observed["halftoneDots"], shifted) | {"shadowSide": all(((d["x"] - shifted.centroid.x) * SHADOW["x"] + (d["y"] - shifted.centroid.y) * SHADOW["y"]) > -1e-6 for d in observed["halftoneDots"])},
        "coverage": (luminance(FIXTURE["greyCoverage"]["swatch"]) - luminance(PAPER)) / span,
        "luminance": {name: luminance(colour) for name, colour in SWATCHES.items()},
    }))


if __name__ == "__main__":
    import sys
    dots_command(*sys.argv[1:3])
