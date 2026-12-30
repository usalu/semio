import io
import pymupdf
from pypdf import PdfReader, PdfWriter

values = ("Résumé", " Résumé ", "RESUME", "Re\u0301sume\u0301")
for title in values:
    writer = PdfWriter()
    writer.add_blank_page(220, 220)
    writer.add_outline_item(title=title, page_number=0)
    out = io.BytesIO()
    writer.write(out)
    assert PdfReader(out).outline[0].title == title
    with pymupdf.open(stream=out.getvalue(), filetype="pdf") as document:
        assert document.get_toc()[0][1] == title
assert all(title != values[0] for title in values[1:])
print("Four exact bookmark title variants agree in pypdf and PyMuPDF")
