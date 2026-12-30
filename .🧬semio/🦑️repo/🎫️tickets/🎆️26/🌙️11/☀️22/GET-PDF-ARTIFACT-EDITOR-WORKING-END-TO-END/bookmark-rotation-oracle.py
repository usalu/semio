"""📐 Independently transform PDF destination lines with PyMuPDF affine matrices."""
import fitz

box = fitz.Rect(10, 20, 210, 320)
for rotation in (0, 90, 180, 270):
    flip = fitz.Matrix(1, -1)
    transform = flip * fitz.Matrix(rotation)
    outer = box * transform
    shift = fitz.Matrix(1, 0, 0, 1, -outer.x0, -outer.y0)
    transform = transform * shift
    for kind, a, b in (("H", fitz.Point(10, 220), fitz.Point(210, 220)), ("V", fitz.Point(60, 20), fitz.Point(60, 320))):
        first, second = a * transform, b * transform
        pin = (abs(first.x - second.x) < 1e-6, abs(first.y - second.y) < 1e-6)
        assert pin == ((rotation % 180 == 90, rotation % 180 == 0) if kind == "H" else (rotation % 180 == 0, rotation % 180 == 90))
        print(rotation, kind, tuple(round(v, 4) for v in (first.x, first.y, second.x, second.y)), pin)
