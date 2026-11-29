"""🎛️ Exercise inline and indirect graphics states sharing names across a page and a form."""
from pathlib import Path
import sys
import pymupdf
from pypdf import PdfReader

output = Path(sys.argv[1])
document = pymupdf.open()
page = document.new_page(width=160, height=120)
def obj(value, stream=None):
    number = document.get_new_xref()
    document.update_object(number, value)
    if stream is not None:
        document.update_stream(number, stream)
    return number

form = obj("<< /Type /XObject /Subtype /Form /BBox [0 0 30 30] /Resources << /ExtGState << /alpha << /ca 1 >> >> >> >>", b"/alpha gs 0 0 30 30 re f")
shared = obj("<< /Type /ExtGState /ca 0.5 >>")
document.xref_set_key(page.xref, "Resources", f"<< /XObject << /F {form} 0 R >> /ExtGState << /alpha << /ca 0.75 >> /alpha_2 {shared} 0 R /alias {shared} 0 R >> >>")
content = obj("<< >>", b"/F Do /alpha gs 32 0 30 30 re f /alpha_2 gs 64 0 30 30 re f /alias gs 96 0 30 30 re f")
document.xref_set_key(page.xref, "Contents", f"{content} 0 R")
document.save(output)
read = PdfReader(output, strict=True)
assert read.pages[0]["/Resources"]["/ExtGState"].raw_get("/alpha_2") == read.pages[0]["/Resources"]["/ExtGState"].raw_get("/alias")
with pymupdf.open(output) as check:
    opacity = [round(x["fill_opacity"],2) for x in check[0].get_drawings()]
    assert opacity == [1, .75, .5, .5], opacity
