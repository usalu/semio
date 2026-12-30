"""🧾️ Third-party reading (pymupdf and pypdf) of the files `sweep-experience.ts` saved.

usage: oracle-experience.py text <pdf> <page> <marker> | absent <pdf> <marker> | pages <pdf> <count> | rect <pdf> <page> <x0> <y0> <x1> <y1>
"""
import pathlib
import sys

import pymupdf
import pypdf


def read(path):
    mu = pymupdf.open(path)
    py = pypdf.PdfReader(path)
    assert mu.page_count == len(py.pages) > 0, (mu.page_count, len(py.pages))
    return mu, py


def texts(path, page):
    mu, py = read(path)
    return mu[page - 1].get_text(), py.pages[page - 1].extract_text()


command, path, *rest = sys.argv[1:]
if command == "text":
    page, marker = int(rest[0]), rest[1]
    found = texts(path, page)
    assert all(marker in text for text in found), found
elif command == "absent":
    marker = rest[0]
    mu, py = read(path)
    assert all(marker not in page.get_text() for page in mu) and all(marker not in page.extract_text() for page in py.pages), marker
    data = pathlib.Path(path).read_bytes()
    assert marker.encode("latin-1") not in data and marker.encode("latin-1").hex().upper().encode() not in data.upper(), "the bytes still hold the removed text"
    for number in range(1, mu.xref_length()):
        if mu.xref_is_stream(number):
            assert marker.encode("latin-1") not in mu.xref_stream(number), ("stream holds the removed text", number)
elif command == "pages":
    mu, _ = read(path)
    assert mu.page_count == int(rest[0]), mu.page_count
elif command == "rect":
    mu, _ = read(path)
    page = mu[int(rest[0]) - 1]
    wanted = [float(value) for value in rest[1:5]]
    found = [list(drawing["rect"]) for drawing in page.get_drawings() if drawing.get("fill") == (0.0, 0.0, 1.0)]
    assert any(all(abs(a - b) <= 4 for a, b in zip(rect, wanted)) for rect in found), (found, wanted)
else:
    raise SystemExit(f"unknown command {command}")
print(f"ok {command} {pathlib.Path(path).name} {' '.join(rest)}")
