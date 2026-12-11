"""📐️ Oracle of the paper dimensions: PyMuPDF (MuPDF) rasterises the figure element of the SVG the subject wrote and the figure path, the root size and the view box are read with its own parsing.

The pixel rows of the figure are the rows with at least one pixel at least half covered (alpha >= 128) at ten pixels per millimetre; the oracle compares them with the stated millimetres.

@see https://pymupdf.readthedocs.io/en/latest/page.html#Page.get_pixmap
@see ./🥒️.feature
"""
import json
import re
from pathlib import Path

import pymupdf

from semio_repo_test import Adapter, Outcome

ROOT = Path(__file__).resolve().parent.parent.parent
FIXTURE = json.loads((ROOT / "🧫️fixtures/📐️paper-dimensions/🔣️.json").read_text(encoding="utf-8"))
PT_PER_MM = 72 / 25.4


def svg_of(ctx):
    return ctx.subject_raw_bytes("typescript").decode("utf-8")


def figure_points(text):
    path = re.search(r'<g id="shape-figure"[^>]*>(?:<title>[^<]*</title>)?<path d="([^"]+)"', text).group(1)
    numbers = [float(token) for token in re.findall(r"-?\d+(?:\.\d+)?", path)]
    return numbers[0::2], numbers[1::2]


def pixel_rows(text, pixels_per_mm):
    root = re.search(r"<svg\b[^>]*>", text).group(0)
    body = re.search(r'<g id="shape-figure"[^>]*>.*?</g>', text, re.S).group(0)
    document = pymupdf.open(stream=(root + body + "</svg>").encode("utf8"), filetype="svg")
    pixmap = document[0].get_pixmap(matrix=pymupdf.Matrix(pixels_per_mm / PT_PER_MM, pixels_per_mm / PT_PER_MM), alpha=True)
    alpha = memoryview(pixmap.samples)[pixmap.n - 1 :: pixmap.n]
    rows = [y for y in range(pixmap.height) if any(alpha[y * pixmap.width + x] >= 128 for x in range(pixmap.width))]
    return rows[-1] - rows[0] + 1


def figure_height(ctx):
    denominator = int(ctx.row()[1:])
    figure_mm = next(scale["figureMm"] for scale in FIXTURE["scales"] if scale["denominator"] == denominator)
    text = svg_of(ctx)
    _, ys = figure_points(text)
    width = float(re.search(r'<svg [^>]*width="([\d.]+)mm"', text).group(1))
    view = [float(token) for token in re.search(r'viewBox="0 0 ([\d.]+) ([\d.]+)"', text).groups()]
    height = view[1]
    attribute = float(re.search(r'<svg [^>]*height="([\d.]+)mm"', text).group(1))
    return Outcome({
        "figureMm": round(max(ys) - min(ys), 3) + 0.0,
        "widthIsSceneWidth": abs(width - view[0]) < 1e-3,
        "viewBoxIsSceneSize": abs(view[0] - width) < 1e-3 and abs(height - attribute) < 1e-3,
        "heightIsFigurePlusMargins": abs(height - (figure_mm + 2 * 5)) < 1e-3,
        "pixelsWithinTolerance": abs(pixel_rows(text, FIXTURE["pixelsPerMm"]) - figure_mm * FIXTURE["pixelsPerMm"]) <= FIXTURE["pixelTolerance"],
    })


def model_origin(ctx):
    xs, ys = figure_points(svg_of(ctx))
    return Outcome({"xMm": round(min(xs) + (max(xs) - min(xs)) / 2, 3) + 0.0, "yMm": round(max(ys), 3) + 0.0, "mmPerMetre": round((max(ys) - min(ys)) / 1.8, 6) + 0.0})


def adapter() -> Adapter:
    return Adapter("python").oracle("figure-height", figure_height).oracle("model-origin", model_origin)
