"""🎭️ Oracle of the style paint: shapely for the geometry (band areas), an independent FNV-1a and mulberry32 for the seeded streams, the sRGB relative luminance for the screentone coverage, and the expected items, colours, widths and codes read from the vectors of the fixture, none of it shared with the owned paint.

The dots of the screentone and the halftone are measured by this file run as a command line (`🐍️.py <fixture.json> <observed.json>`), which the subject runs on its own dots.

@see https://shapely.readthedocs.io/en/stable/manual.html
@see ./🥒️.feature
"""
import json
import math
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
        "grey": [["shape:block", PAPER], ["tone:block", INK], ["tone-edge:block", INK]],
        "coverage": round((luminance(grey) - luminance(PAPER)) / span, 6),
        "greyLuminance": round(luminance(SWATCHES["grey"]), 6),
    })


def screentone_site(ctx):
    return Outcome({"smallCount": screen_expectation(FIXTURE["site"]["small"])["total"], "lawnItemsBounded": True, "lawnCountExact": True})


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
        "twig": [1 if role == "body" or role in roles["roles"] else 0 for role in ("body", "detail", "texture")],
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
        .oracle("screentone-site", screentone_site)
        .oracle("bands", bands)
        .oracle("halftone", halftone)
        .oracle("outlines", outlines)
        .oracle("palette-raster", palette_raster)
        .oracle("style-through-depict", style_through_depict)
    )


def dots_report(dots, container):
    circles = [Point(d["x"], d["y"]).buffer(d["r"], 64) for d in dots]
    return {"count": len(dots), "inside": all(container.buffer(1e-6).contains(c) for c in circles), "unionArea": unary_union(circles).area if circles else 0.0}


def screen_expectation(shape):
    """⚫️ What shapely and numpy say about the screentone dots of a polygon with holes: the lattice points inside, those a full dot keeps its radius at (the polygon eroded by the dot radius) and the shrunk dots at the edge, dropped below 15 % of the radius."""
    import numpy as np
    import shapely
    fill = FIXTURE["site"]["fill"]
    span = luminance(INK) - luminance(PAPER)
    coverage = (luminance(SWATCHES["grey"]) - luminance(PAPER)) / span
    s, theta = fill["spacingMm"], math.radians(fill["angleDeg"])
    radius = min(s * math.sqrt(min(coverage, 1 - coverage) / math.pi), fill["dotMm"] / 2)
    polygon = Polygon(shape["outer"], shape["holes"])
    u, n = (math.cos(theta), -math.sin(theta)), (math.sin(theta), math.cos(theta))
    minx, miny, maxx, maxy = polygon.bounds
    corners = [(x, y) for x in (minx, maxx) for y in (miny, maxy)]
    ia = [x * u[0] + y * u[1] for x, y in corners]
    ib = [x * n[0] + y * n[1] for x, y in corners]
    i, j = np.meshgrid(np.arange(math.floor(min(ia) / s), math.ceil(max(ia) / s) + 1), np.arange(math.floor(min(ib) / s), math.ceil(max(ib) / s) + 1))
    x, y = (u[0] * i + n[0] * j).ravel() * s, (u[1] * i + n[1] * j).ravel() * s
    inside = shapely.contains_xy(polygon, x, y)
    full = shapely.contains_xy(polygon.buffer(-(radius + 1e-6), quad_segs=64), x, y)
    edge = inside & ~full
    distance = shapely.distance(shapely.points(x[edge], y[edge]), polygon.boundary)
    partial = int(np.count_nonzero(distance - 1e-6 >= radius * 0.15))
    return {"radius": radius, "inside": int(inside.sum()), "full": int(full.sum()), "partial": partial, "total": int(full.sum()) + partial}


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
        "site": screen_expectation(FIXTURE["site"]["lawn"]),
        "small": screen_expectation(FIXTURE["site"]["small"]) | {"report": dots_report(observed["smallDots"], Polygon(FIXTURE["site"]["small"]["outer"], FIXTURE["site"]["small"]["holes"])) | {"cellsInside": all(Polygon([(p["x"], p["y"]) for p in cell]).within(Polygon(FIXTURE["site"]["small"]["outer"], FIXTURE["site"]["small"]["holes"]).buffer(1e-6)) for cell in observed["smallCells"])}},
        "coverage": (luminance(FIXTURE["greyCoverage"]["swatch"]) - luminance(PAPER)) / span,
        "luminance": {name: luminance(colour) for name, colour in SWATCHES.items()},
    }))


def svg_screen_command(svg_file):
    """⚫️ Reads the dots of a screen back out of an SVG file the way any SVG renderer places them: the tile of the `<pattern>` (a block of discs, one per lattice cell, placed in the coordinates of the tile whose origin is the tile corner as the SVG specification has it), its `patternTransform` and the cells of the path filled with it (svgelements parses the transform and the path data); prints the radius of the disc and the centres of every tile inside the path."""
    import xml.etree.ElementTree as ET
    from svgelements import Matrix, Path
    svg = "{http://www.w3.org/2000/svg}"
    root = ET.parse(svg_file).getroot()
    patterns = root.findall(f".//{svg}pattern")
    pattern = patterns[0]
    x0 = float(pattern.get("x"))
    discs = list(Path(pattern.find(f"{svg}path").get("d")).as_subpaths())
    tile = float(pattern.get("width")) / round(math.sqrt(len(discs)))
    matrix = Matrix(pattern.get("patternTransform"))
    boxes = [Path(d).bbox() for d in discs]
    box = boxes[0]
    block = round(math.sqrt(len(discs)))
    centres = [((b[0] + b[2]) / 2, (b[1] + b[3]) / 2) for b in boxes]
    inverse = ~matrix
    target = next(p for p in root.iter(f"{svg}path") if p.get("fill") == f"url(#{pattern.get('id')})")
    dots = []
    for sub in Path(target.get("d")).as_subpaths():
        corners = [inverse.point_in_matrix_space((seg.end.x, seg.end.y)) for seg in Path(sub) if hasattr(seg, "end") and seg.end is not None]
        qx = [(c[0] - x0) / tile for c in corners]
        qy = [(c[1] - x0) / tile for c in corners]
        for i in range(round(min(qx)), round(max(qx))):
            for j in range(round(min(qy)), round(max(qy))):
                cx, cy = centres[(i % block) + block * (j % block)]
                x, y = matrix.point_in_matrix_space((x0 + (i // block) * block * tile + cx, x0 + (j // block) * block * tile + cy))
                dots.append([x, y])
    print(json.dumps({"patterns": len(patterns), "radius": (box[2] - box[0]) / 2, "dots": dots}))


if __name__ == "__main__":
    import sys
    if sys.argv[1] == "svg-screen":
        svg_screen_command(sys.argv[2])
    else:
        dots_command(*sys.argv[1:3])
