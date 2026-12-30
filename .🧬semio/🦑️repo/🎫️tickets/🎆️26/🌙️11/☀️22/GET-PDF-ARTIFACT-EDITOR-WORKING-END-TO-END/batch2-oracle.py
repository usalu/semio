"""🧾️ Fixtures and third-party checks (pymupdf, pypdf, openssl) of `sweep-batch2.ts` and `sweep-timings.ts`.

usage: batch2-oracle.py fixtures <dir> <signature documents.json> | timing-fixtures <dir>
     | highlight <pdf> <x0> <y0> <x1> <y1> | ink <pdf> <rgb> <width> <x0> <y0> <x1> <y1> | cropbox <pdf> <page> <x0> <y0> <x1> <y1>
     | stamps <pdf> present|absent | labels <pdf> <prefix> | font <pdf> <name> <marker> | copies <pdf> <marker> <count>
     | signatures <pdf> <authority.pem> | text <pdf> <page> <marker>
All coordinates are points from the top left of the displayed page.
"""
import base64
import json
import pathlib
import random
import re
import subprocess
import sys
import tempfile

import pymupdf
import pypdf

COLORS = [(1, 0, 0), (0, 0.8, 0), (0, 0, 1), (1, 0, 1)]
LINES = ["The quick brown fox", "Second line of words"]


def marked_page(doc, index):
    page = doc.new_page(width=612, height=792)
    color = COLORS[index % len(COLORS)]
    page.draw_rect(pymupdf.Rect(40, 40, 120, 120), color=None, fill=color)
    return page


def fixtures(folder, documents):
    folder.mkdir(parents=True, exist_ok=True)
    doc = pymupdf.open()
    for index in range(4):
        page = marked_page(doc, index)
        if index == 0:
            for row, line in enumerate(LINES):
                page.insert_text((72, 200 + 48 * row), line, fontsize=24)
        else:
            page.insert_text((72, 200), f"Page body {index + 1}", fontsize=24)
    doc.set_metadata({"title": "Batch Fixture"})
    doc.save(str(folder / "tools.pdf"), deflate=False)
    empty = folder / "empty-pages.pdf"
    with empty.open("wb") as stream:
        pypdf.PdfWriter().write(stream)
    page_count(empty, 0)
    with pymupdf.open(folder / "tools.pdf") as saved:
        words = {word[4]: list(word[:4]) for word in saved[0].get_text("words")}
    (folder / "words.json").write_text(json.dumps(words))
    data = json.loads(pathlib.Path(documents).read_text())
    wanted = {"unsigned-table", "approval", "tampered-signed-bytes", "shadow-replace-content", "two-signatures"}
    for case in data["cases"]:
        if case["name"] in wanted:
            (folder / f"signature-{case['name']}.pdf").write_bytes(base64.b64decode(case["data"]))
            wanted.remove(case["name"])
    assert not wanted, f"missing signature cases {wanted}"
    body = base64.encodebytes(base64.b64decode(data["authority"])).decode()
    (folder / "authority.pem").write_text(f"-----BEGIN CERTIFICATE-----\n{body}-----END CERTIFICATE-----\n")


def timing_fixtures(folder):
    folder.mkdir(parents=True, exist_ok=True)
    generator = random.Random(7)
    for name, pages, image in [("small", 3, None), ("long", 120, None), ("images", 30, (1200, 900))]:
        doc = pymupdf.open()
        for index in range(pages):
            page = marked_page(doc, index)
            for row in range(30):
                page.insert_text((72, 180 + 18 * row), f"Page {index + 1} line {row + 1} of the timing fixture", fontsize=11)
            if image:
                width, height = image
                pixels = pymupdf.Pixmap(pymupdf.csRGB, width, height, generator.randbytes(width * height * 3), False)
                page.insert_image(pymupdf.Rect(150, 40, 550, 340), stream=pixels.tobytes("jpeg", jpg_quality=75))
        doc.save(str(folder / f"{name}.pdf"), deflate=True)
        print(f"{name}.pdf {pages} pages {(folder / f'{name}.pdf').stat().st_size} bytes")


def read(path):
    mu = pymupdf.open(path)
    py = pypdf.PdfReader(path)
    assert mu.page_count == len(py.pages) > 0, (mu.page_count, len(py.pages))
    return mu, py


def close(found, wanted, tolerance):
    return len(found) == len(wanted) and all(abs(a - b) <= tolerance for a, b in zip(found, wanted))


def highlight(path, *box):
    mu, _ = read(path)
    found = [list(annotation.rect) for annotation in mu[0].annots() if annotation.type[1] == "Highlight"]
    assert any(close(rect, box, 8) for rect in found), (found, box)


def ink(path, rgb, width, *box):
    mu, _ = read(path)
    found = []
    for annotation in mu[0].annots():
        if annotation.type[1] != "Ink":
            continue
        points = [point for stroke in annotation.vertices for point in stroke]
        bounds = [min(p[0] for p in points), min(p[1] for p in points), max(p[0] for p in points), max(p[1] for p in points)]
        found.append((bounds, list(annotation.colors["stroke"]), annotation.border["width"]))
    color = [float(value) for value in rgb.split(",")]
    assert any(close(bounds, box, 5) and close(stroke, color, 0.02) and abs(thick - width) < 0.1 for bounds, stroke, thick in found), (found, box, color, width)


def cropbox(path, page, *box):
    mu, py = read(path)
    index = int(page) - 1
    target = py.pages[index]
    crop, height = target.cropbox, float(target.mediabox.top)
    pypdf = [float(crop.left), height - float(crop.top), float(crop.right), height - float(crop.bottom)]
    mupdf = list(mu[index].cropbox)
    assert close(pypdf, box, 5) and close(mupdf, box, 5), (pypdf, mupdf, box)
    assert close(pypdf, mupdf, 0.01), (pypdf, mupdf)


def stamps(path, state):
    mu, py = read(path)
    for index in range(mu.page_count):
        for text in (mu[index].get_text(), py.pages[index].extract_text()):
            wanted = [f"Confidential {index + 1}/{mu.page_count}", f"BATES-{100 + index:06d}", f"{index + 1} / {mu.page_count}", "DRAFT"]
            held = [marker for marker in wanted if marker in text]
            assert held == (wanted if state == "present" else []), (index + 1, held, text)


def labels(path, prefix):
    mu, py = read(path)
    assert [label.startswith(prefix) for label in py.page_labels] == [True] * len(py.pages), py.page_labels
    assert mu[0].get_label().startswith(prefix), mu[0].get_label()


def font(path, name, marker):
    mu, py = read(path)
    held = [entry for entry in mu[0].get_fonts() if name.lower() in entry[3].lower()]
    assert held and any(entry[1] == "ttf" for entry in held), mu[0].get_fonts()
    assert len(mu.extract_font(held[0][0])[3]) > 1000, "no embedded font program"
    assert marker in mu[0].get_text() and marker in py.pages[0].extract_text(), (mu[0].get_text(), py.pages[0].extract_text())


def copies(path, marker, count):
    mu, _ = read(path)
    found = mu[0].get_text().count(marker)
    assert found == int(count), (found, count, mu[0].get_text())


def page_count(path, expected):
    with pymupdf.open(path) as mu:
        py = pypdf.PdfReader(path, strict=True)
        assert mu.page_count == len(py.pages) == expected, (mu.page_count, len(py.pages), expected)


def rotations(path, cases):
    mu, py = read(path)
    expected = [0] * len(py.pages)
    for step in json.loads(pathlib.Path(cases).read_text(encoding="utf-8")):
        if step["rotate"] is not None:
            expected[step["page"] - 1] = step["rotate"]
    pypdf = [page.rotation for page in py.pages]
    mupdf = [page.rotation for page in mu]
    assert pypdf == mupdf == expected, (pypdf, mupdf, expected)


def signatures(path, authority):
    data = pathlib.Path(path).read_bytes()
    verdicts = []
    for match in re.finditer(rb"/ByteRange\s*\[\s*(\d+)\s+(\d+)\s+(\d+)\s+(\d+)\s*\]", data):
        start, first, resume, last = map(int, match.groups())
        with tempfile.TemporaryDirectory() as folder:
            work = pathlib.Path(folder)
            (work / "content").write_bytes(data[start:start + first] + data[resume:resume + last])
            (work / "signature").write_bytes(bytes.fromhex(data[start + first + 1:resume - 1].decode("ascii")))
            run = subprocess.run(["openssl", "cms", "-verify", "-binary", "-inform", "DER", "-in", str(work / "signature"), "-content", str(work / "content"), "-CAfile", authority, "-purpose", "any", "-out", str(work / "out")], capture_output=True, text=True)
            verdicts.append(run.returncode == 0)
    print(json.dumps(verdicts))


def text(path, page, marker):
    mu, py = read(path)
    found = [mu[int(page) - 1].get_text(), py.pages[int(page) - 1].extract_text()]
    assert all(marker in value for value in found), (marker, found)


def main(command, path, *rest):
    if command == "fixtures":
        fixtures(pathlib.Path(path), rest[0])
    elif command == "timing-fixtures":
        timing_fixtures(pathlib.Path(path))
    elif command == "signatures":
        signatures(path, rest[0])
        return
    elif command == "highlight":
        highlight(path, *map(float, rest))
    elif command == "ink":
        ink(path, rest[0], *map(float, rest[1:]))
    elif command == "cropbox":
        cropbox(path, rest[0], *map(float, rest[1:]))
    elif command == "stamps":
        stamps(path, rest[0])
    elif command == "labels":
        labels(path, rest[0])
    elif command == "page-count":
        page_count(path, int(rest[0]))
    elif command == "rotations":
        rotations(path, rest[0])
    elif command == "font":
        font(path, *rest)
    elif command == "copies":
        copies(path, *rest)
    elif command == "text":
        text(path, *rest)
    else:
        raise SystemExit(f"unknown command {command}")
    print(f"ok {command} {pathlib.Path(path).name} {' '.join(rest)}")


if __name__ == "__main__":
    main(*sys.argv[1:])
