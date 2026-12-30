import io
import json
import sys
from pathlib import Path

import fitz
from pypdf import PdfReader, PdfWriter


fixture = json.loads(Path(sys.argv[1]).read_text())
for case in fixture["keyboardCrop"]:
    width, height = case["size"]
    pdf = PdfWriter()
    page = pdf.add_blank_page(width=width, height=height)
    page.rotate(case["rotate"])
    uncut = io.BytesIO()
    pdf.write(uncut)
    with fitz.open(stream=uncut.getvalue(), filetype="pdf") as source:
        original = source[0]
        rotated = fitz.Rect(*case["finish"])
        target = rotated * original.derotation_matrix * ~original.transformation_matrix
        assert all(abs(a - b) < 1e-5 for a, b in zip(target, case["box"])), (case["name"], target)
    page.cropbox.lower_left = target.x0, target.y0
    page.cropbox.upper_right = target.x1, target.y1
    data = io.BytesIO()
    pdf.write(data)
    reopened = PdfReader(io.BytesIO(data.getvalue()), strict=True).pages[0]
    assert all(abs(float(a) - b) < 1e-5 for a, b in zip(reopened.cropbox, case["box"]))
    with fitz.open(stream=data.getvalue(), filetype="pdf") as reread:
        x0, y0, x1, y1 = case["finish"]
        assert abs(reread[0].rect.width - (x1 - x0)) < 1e-5
        assert abs(reread[0].rect.height - (y1 - y0)) < 1e-5
    print(case["name"], list(reopened.cropbox))
