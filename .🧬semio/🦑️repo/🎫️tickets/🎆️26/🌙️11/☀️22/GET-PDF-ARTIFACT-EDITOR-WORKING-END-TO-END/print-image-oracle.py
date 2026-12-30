import fitz
good = b'<svg xmlns="http://www.w3.org/2000/svg" width="32" height="24"><rect x="0" y="0" width="32" height="24" fill="#ff0000"/></svg>'
bad = b'<svg xmlns="http://www.w3.org/2000/svg" width="32" height="24"><path d="M'
with fitz.open(stream=good, filetype="svg") as document:
    pix = document[0].get_pixmap(alpha=False)
    assert (pix.width, pix.height) == (32, 24)
    assert pix.pixel(16, 12)[:3] == (255, 0, 0)
try:
    with fitz.open(stream=bad, filetype="svg") as document:
        document[0].get_pixmap(alpha=False)
except Exception:
    print("MuPDF renders the valid SVG and rejects the truncated SVG")
else:
    raise AssertionError("truncated SVG was accepted")
