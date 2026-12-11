"""🕳️ Oracle of the even-odd fill rule: shapely states the painted area and the painted samples of every case from the planar arrangement of its rings and from the symmetric difference of its polygons, MuPDF rasterises the SVG the TypeScript subject wrote (long and compact), PDFium rasterises its PDF, and shapely finds the overlapping subpaths of the filled catalog paths.

@see https://shapely.readthedocs.io/en/stable/manual.html#shapely.ops.polygonize
@see https://pymupdf.readthedocs.io/en/latest/pixmap.html
@see https://pypdfium2.readthedocs.io/en/stable/python_api.html
@see ./🥒️.feature
@see ./🟦️.ts — the subject that writes the files
"""
import base64
import json
import os
import tempfile
from pathlib import Path

import pymupdf
import pypdfium2
from shapely.geometry import LineString, Point, Polygon
from shapely.ops import polygonize, unary_union

from semio_repo_test import Adapter, Outcome

ROOT = Path(__file__).resolve().parent.parent.parent
FIXTURE = json.loads((ROOT / "🧫️fixtures/🕳️fill-rule/🔣️.json").read_text(encoding="utf-8"))
ROWS = ["overlap-same-winding", "ring-in-ring-same-winding", "ring-in-ring-opposite-winding", "island-in-hole", "pentagram"]
PT_PER_MM = 72 / 25.4
MINIMUM_M2 = 1e-5
NESTED = 0.98


def crossings(point, rings):
    x, y = point
    count = 0
    for ring in rings:
        for index in range(len(ring)):
            (x0, y0), (x1, y1) = ring[index], ring[(index + 1) % len(ring)]
            if (y0 <= y) != (y1 <= y) and x0 + (y - y0) / (y1 - y0) * (x1 - x0) > x:
                count += 1
    return count


def painted_faces(rings):
    faces = polygonize(unary_union([LineString(ring + [ring[0]]) for ring in rings]))
    return [face for face in faces if crossings(face.representative_point().coords[0], rings) % 2]


def expected(case):
    rings = case["rings"]
    faces = painted_faces(rings)
    shape = unary_union(faces)
    xor = None
    if not case.get("selfCrossing"):
        xor = Polygon(rings[0])
        for ring in rings[1:]:
            xor = xor.symmetric_difference(Polygon(ring))
    return sum(face.area for face in faces), None if xor is None else xor.area, [shape.contains(Point(x, y)) for x, y, _ in case["samples"]]


def is_red(r, g, b):
    return r > 128 and g < 128 and b < 128


def verdict(width, height, pixel, per_mm, area, samples, case):
    count = sum(1 for y in range(height) for x in range(width) if is_red(*pixel(x, y)))
    painted = count / per_mm**2
    seen = [is_red(*pixel(min(round(x * per_mm), width - 1), min(round(y * per_mm), height - 1))) for x, y, _ in case["samples"]]
    return {"area": 0.985 < painted / area < 1.015, "samples": seen == samples}


def svg_verdict(text, case, area, samples, directory, name):
    path = os.path.join(directory, name + ".svg")
    Path(path).write_text(text, encoding="utf-8")
    scale = FIXTURE["pixelsPerMm"] / PT_PER_MM
    pixmap = pymupdf.open(path)[0].get_pixmap(matrix=pymupdf.Matrix(scale, scale), alpha=False)
    data, n = pixmap.samples, pixmap.n
    return verdict(pixmap.width, pixmap.height, lambda x, y: tuple(data[(y * pixmap.width + x) * n:(y * pixmap.width + x) * n + 3]), FIXTURE["pixelsPerMm"], area, samples, case)


def pdf_verdict(blob, case, area, samples):
    image = pypdfium2.PdfDocument(blob)[0].render(scale=FIXTURE["pixelsPerMm"] * 25.4 / 72).to_pil().convert("RGB")
    pixels = image.load()
    return verdict(image.width, image.height, lambda x, y: pixels[x, y], FIXTURE["pixelsPerMm"], area, samples, case)


def even_odd_area(ctx):
    case = FIXTURE["cases"][ROWS.index(ctx.row())]
    raw = json.loads(ctx.subject_raw_bytes("typescript"))
    area, xor, samples = expected(case)
    with tempfile.TemporaryDirectory() as directory:
        svg = svg_verdict(raw["svg"], case, area, samples, directory, "svg")
        compact = svg_verdict(raw["compact"], case, area, samples, directory, "compact")
    pdf = pdf_verdict(base64.b64decode(raw["pdf"]), case, area, samples)
    return Outcome({"areaMm2": round(area, 2), "xorAreaMm2": None if xor is None else round(xor, 5), "samples": samples, "svg": svg, "compact": compact, "pdf": pdf})


def no_self_overlap(ctx):
    found = []
    for shape in json.loads(ctx.subject_raw_bytes("typescript")):
        polygons = [Polygon(ring).buffer(0) for ring in shape["rings"] if len(ring) >= 3]
        for first in range(len(polygons)):
            for second in range(first + 1, len(polygons)):
                smaller = min(polygons[first].area, polygons[second].area)
                overlap = polygons[first].intersection(polygons[second]).area
                if overlap > MINIMUM_M2 and overlap < NESTED * smaller:
                    found.append({"asset": shape["asset"], "scale": shape["scale"], "view": shape["view"], "id": shape["id"], "rings": [first, second], "overlapM2": round(overlap, 6)})
    return Outcome(found)


def adapter() -> Adapter:
    return Adapter("python").oracle("even-odd-area", even_odd_area).oracle("no-self-overlap", no_self_overlap)
