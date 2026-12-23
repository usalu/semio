#!/usr/bin/env python3
"""🧵️ Oracle of the seam-aware brush: the expected coverage comes from the TRUE 3D distance on a flat surface, not from any UV
transfer. Three unit squares are unwrapped into a 64² texture: A and B share a 3D edge but lie apart (B turned a quarter) in
UV; C is far away in 3D but 6 texels beside A in UV. A texel belongs to the square containing it or, within two texels, beside
it (Pillow MaxFilter); its 3D position is that square's inverse UV map; a dab covers it by its 3D distance to the dab centre."""
import json
import math
import pathlib

import numpy
from PIL import Image, ImageFilter

SIDE, SCALE, BLEED = 64, 24, 2
SUBSET = pathlib.Path(__file__).resolve().parents[7] / "✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any"

# square: (vertex ids, 3D origin x, map 3D (x,y) -> texel)
SQUARES = [
    ([0, 1, 2, 3], 0.0, lambda x, y: (4 + SCALE * x, 28 - SCALE * y)),
    ([1, 4, 5, 2], 1.0, lambda x, y: (36 + SCALE * y, 36 + SCALE * (x - 1))),
    ([6, 7, 8, 9], 10.0, lambda x, y: (34 + SCALE * (x - 10), 28 - SCALE * y)),
]
CORNERS = [(0, 0), (1, 0), (1, 1), (0, 1)]


def uv(px, py):
    return [px / (SIDE - 1), 1 - py / (SIDE - 1)]


def faces():
    return [[[vertex, *uv(*place(origin + dx, dy))] for vertex, (dx, dy) in zip(ids, CORNERS)] for ids, origin, place in SQUARES]


def owners():
    inside = []
    for _, origin, place in SQUARES:
        points = [place(origin + dx, dy) for dx, dy in CORNERS]
        xs, ys = [p[0] for p in points], [p[1] for p in points]
        grid_y, grid_x = numpy.mgrid[0:SIDE, 0:SIDE]
        inside.append((grid_x >= min(xs)) & (grid_x <= max(xs)) & (grid_y >= min(ys)) & (grid_y <= max(ys)))
    owner = numpy.full((SIDE, SIDE), -1)
    for index, mask in enumerate(inside):
        owner[mask & (owner < 0)] = index
    for _ in range(BLEED):
        grown = owner.copy()
        for index in reversed(range(len(SQUARES))):
            mask = Image.fromarray(((owner == index) * 255).astype(numpy.uint8)).filter(ImageFilter.MaxFilter(3))
            grown[(owner < 0) & (numpy.array(mask) > 0)] = index
        owner = grown
    return owner


def texel_to_surface(owner):
    surface = numpy.full((SIDE, SIDE, 2), numpy.nan)
    for index, (_, origin, place) in enumerate(SQUARES):
        zero = numpy.array(place(origin, 0.0))
        basis = numpy.column_stack([numpy.array(place(origin + 1, 0.0)) - zero, numpy.array(place(origin, 1.0)) - zero])
        inverse = numpy.linalg.inv(basis)
        ys, xs = numpy.nonzero(owner == index)
        local = (numpy.stack([xs, ys], axis=1) - zero) @ inverse.T
        surface[ys, xs] = local + [origin, 0.0]
    return surface


def dab(surface, centre, radius, hardness):
    distance = numpy.linalg.norm(surface - numpy.array(centre), axis=2) * SCALE
    t = distance / radius
    ramp = (1 - t) / (1 - hardness) if hardness < 1 else numpy.zeros_like(t)
    return numpy.where(numpy.isnan(t) | (t >= 1), 0.0, numpy.where(t <= hardness, 1.0, ramp))


def line(start, end, radius, spacing):
    """Dab centres in texels along the straight 3D line, snapped to the first square's texel grid."""
    step = max(spacing * 2 * radius, 1.0)
    a, b = numpy.array(start) * SCALE, numpy.array(end) * SCALE
    count = math.ceil(numpy.linalg.norm(b - a) / step - 1e-9)
    return [start] + [tuple(numpy.round(a + (b - a) * i / count) / SCALE) for i in range(1, count)] + [end]


def case(name, surface, points, radius, hardness, spacing=0.1):
    """`points` are (square, 3D x, 3D y)."""
    centres = []
    for at, (_, x, y) in enumerate(points):
        centres += line(points[at - 1][1:], (x, y), radius, spacing)[1:] if at else [(x, y)]
    coverage = numpy.zeros((SIDE, SIDE))
    for centre in centres:
        coverage = numpy.maximum(coverage, dab(surface, centre, radius, hardness))
    ys, xs = numpy.nonzero(coverage)
    return {
        "name": name,
        "radius": radius,
        "hardness": hardness,
        "spacing": spacing,
        "points": [uv(*SQUARES[square][2](x, y)) for square, x, y in points],
        "coverage": [[int(x), int(y), round(float(coverage[y, x]), 9)] for x, y in zip(xs, ys)],
    }


def main():
    owner = owners()
    surface = texel_to_surface(owner)
    cases = [
        case("a soft dab inside one island stays there", surface, [(0, 0.5, 0.5)], 6.0, 0.5),
        case("a dab beside the seam continues on the other island", surface, [(0, 21 / 24, 0.5)], 8.0, 0.5),
        case("a dab on the turned island continues back", surface, [(1, 27 / 24, 6 / 24)], 8.0, 1.0),
        case("a dab never leaks onto an island that is only near in the texture", surface, [(0, 23 / 24, 21 / 24)], 10.0, 0.5),
        case("a stroke across the seam is one line on the surface", surface, [(0, 18 / 24, 0.5), (1, 30 / 24, 0.5)], 5.0, 0.5),
        case("a stroke back across the seam at a slant", surface, [(1, 30 / 24, 18 / 24), (0, 18 / 24, 6 / 24)], 4.0, 0.25),
    ]
    out = SUBSET / "🧬️schema/🎨️texture/🧪️tests/🧵️seams/🔣️.json"
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps({"side": SIDE, "faces": faces(), "cases": cases}, indent=1) + "\n", encoding="utf-8")
    print({c["name"]: len(c["coverage"]) for c in cases})


main()
