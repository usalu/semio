"""🔮️ Third-party oracle of the views-and-history sweep: reads a saved PDF with pymupdf and pypdf and checks facts.

Usage: `uv run --offline --with pymupdf==1.26.7 --with pypdf python -I sweep-views-history-oracle.py <pdf> [title=X] [has=X] [lacks=X] [pages=N] [rotation=P:D] [box=P:l,b,r,t] [info=Key:Value] [info-missing=Key] [pagehas=P:Text] [pagelacks=P:Text] [position=P:X,Y:Text]`
Reports one JSON line and exits 1 when any check fails. Page indexes are zero-based and positions use PDF user space.
"""
import json
from math import isclose
import sys

import pymupdf
import pypdf

path = sys.argv[1]
mu = pymupdf.open(path)
py = pypdf.PdfReader(path)
assert mu.page_count == len(py.pages), (mu.page_count, len(py.pages))
text = "\n".join(page.get_text() for page in mu)
pytext = "\n".join(page.extract_text() for page in py.pages)
facts = {"pages": mu.page_count, "title": mu.metadata.get("title"), "pypdf_title": py.metadata.title if py.metadata else None, "text": text.strip()[:200], "rotations": [page.rotation for page in mu], "mediaboxes": [[round(v, 2) for v in page.mediabox] for page in mu], "cropboxes": [[round(v, 2) for v in page.cropbox] for page in mu], "info": {key: str(value) for key, value in (py.metadata or {}).items()}, "lang": str(py.trailer["/Root"].get("/Lang"))}
failures = []
for check in sys.argv[2:]:
    key, _, value = check.partition("=")
    if key == "title" and not (facts["title"] == value == facts["pypdf_title"]):
        failures.append(f"title {facts['title']!r}/{facts['pypdf_title']!r} != {value!r}")
    elif key == "has" and not (value in text and value in pytext):
        failures.append(f"text lacks {value!r}: {text.strip()[:120]!r}")
    elif key == "lacks" and (value in text or value in pytext):
        failures.append(f"text still has {value!r}")
    elif key == "pages" and mu.page_count != int(value):
        failures.append(f"pages {mu.page_count} != {value}")
    elif key == "rotation":
        page, _, degrees = value.partition(":")
        if mu[int(page)].rotation != int(degrees):
            failures.append(f"rotation {mu[int(page)].rotation} != {degrees}")
    elif key == "box":
        page, _, box = value.partition(":")
        if [round(v) for v in mu[int(page)].mediabox] != [int(v) for v in box.split(",")]:
            failures.append(f"mediabox {mu[int(page)].mediabox} != {box}")
    elif key == "info":
        name, _, expected = value.partition(":")
        if facts["info"].get("/" + name) != expected:
            failures.append(f"info {name} {facts['info'].get('/' + name)!r} != {expected!r}")
        if name.lower() in mu.metadata and mu.metadata[name.lower()] != expected:
            failures.append(f"PyMuPDF info {name} {mu.metadata[name.lower()]!r} != {expected!r}")
    elif key == "info-missing":
        if "/" + value in facts["info"] or mu.metadata.get(value.lower()) not in (None, ""):
            failures.append(f"info {value} remains: {facts['info'].get('/' + value)!r}/{mu.metadata.get(value.lower())!r}")
    elif key == "crop":
        page, _, box = value.partition(":")
        pdf_box = [round(float(v)) for v in py.pages[int(page)].cropbox]
        if pdf_box != [int(v) for v in box.split(",")]:
            failures.append(f"cropbox (pypdf, PDF user space) {pdf_box} != {box}")
    elif key in ("pagehas", "pagelacks"):
        page, _, expected = value.partition(":")
        found = [expected in mu[int(page)].get_text(), expected in py.pages[int(page)].extract_text()]
        if any(present != (key == "pagehas") for present in found):
            failures.append(f"{key} {page} {expected!r}: PyMuPDF and pypdf presence {found}")
    elif key == "position":
        page, point, expected = value.split(":", 2)
        x, y = (float(axis) for axis in point.split(","))
        mu_page = mu[int(page)]
        mu_points = [tuple(pymupdf.Point(span["origin"]) * ~mu_page.transformation_matrix)
                     for block in mu_page.get_text("dict")["blocks"]
                     for line in block.get("lines", []) for span in line["spans"]
                     if span["text"].strip() == expected]
        py_points = []

        def visit(text, transform, text_matrix, *_):
            if text.strip() == expected:
                a, b, c, d, e, f = transform
                u, v = text_matrix[4:6]
                py_points.append((a * u + c * v + e, b * u + d * v + f))

        py.pages[int(page)].extract_text(visitor_text=visit)
        facts.setdefault("positions", {})[f"{page}:{expected}"] = [mu_points, py_points]
        if any(not any(isclose(a, x, abs_tol=0.1) and isclose(b, y, abs_tol=0.1) for a, b in points)
               for points in (mu_points, py_points)):
            failures.append(f"position {page} {expected!r}: PyMuPDF {mu_points}, pypdf {py_points}, expected {(x, y)}")
    elif key == "lang" and facts["lang"] != value:
        failures.append(f"lang {facts['lang']!r} != {value!r}")
print(json.dumps({"path": path, "facts": facts, "failures": failures}, ensure_ascii=False))
sys.exit(1 if failures else 0)
