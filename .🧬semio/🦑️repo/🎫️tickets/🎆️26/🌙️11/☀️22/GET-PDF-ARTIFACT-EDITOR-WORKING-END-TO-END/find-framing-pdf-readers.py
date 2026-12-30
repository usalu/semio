import io
import math

import pymupdf
from pypdf import PdfReader, PdfWriter
from pypdf.generic import DecodedStreamObject, DictionaryObject, NameObject, RectangleObject

writer = PdfWriter()
for rotation in (0, 90, 180, 270):
    page = writer.add_blank_page(width=600, height=800)
    page.cropbox = RectangleObject((30, 100, 450, 650))
    page.rotate(rotation)
    page[NameObject("/Resources")] = DictionaryObject({
        NameObject("/Font"): DictionaryObject({
            NameObject("/F1"): DictionaryObject({
                NameObject("/Type"): NameObject("/Font"),
                NameObject("/Subtype"): NameObject("/Type1"),
                NameObject("/BaseFont"): NameObject("/Helvetica"),
            })
        })
    })
    content = DecodedStreamObject()
    content.set_data(b"BT /F1 14 Tf 40 400 Td (Needle) Tj ET")
    page[NameObject("/Contents")] = writer._add_object(content)

file = io.BytesIO()
writer.write(file)
data = file.getvalue()
assert [page.extract_text().strip() for page in PdfReader(io.BytesIO(data)).pages] == ["Needle"] * 4
with pymupdf.open(stream=data, filetype="pdf") as document:
    for page in document:
        (hit,) = page.search_for("Needle")
        hit = hit * page.rotation_matrix
        expected = hit & page.rect
        assert all(map(math.isfinite, expected)) and not expected.is_empty, page.rotation
        px, py = 620.0, 850.0
        canvas_hit = (hit.x0 + px, hit.y0 + py, hit.x1 + px, hit.y1 + py)
        translated = (
            max(px, canvas_hit[0]) - px,
            max(py, canvas_hit[1]) - py,
            min(px + page.rect.width, canvas_hit[2]) - px,
            min(py + page.rect.height, canvas_hit[3]) - py,
        )
        assert all(math.isclose(left, right, abs_tol=0.0001) for left, right in zip(expected, translated))
        assert round(page.rect.width) == (550 if page.rotation in (90, 270) else 420)
print("pypdf and MuPDF agree on the real text fixture across four crop and rotation projections.")
