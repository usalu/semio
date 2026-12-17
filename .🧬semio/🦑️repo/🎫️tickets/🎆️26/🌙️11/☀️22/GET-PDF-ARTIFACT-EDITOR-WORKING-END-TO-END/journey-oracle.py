"""🧾️ Third-party oracle for the PDFs the pane journey saved (pymupdf and pypdf must both read them).

Usage: `uv run --offline --with pymupdf==1.26.7 --with pypdf python -I journey-oracle.py ops <pdf> <title> <marker>`
or `... journey-oracle.py all <journey out dir>` to validate every saved `*.pdf` of a run.
See ./🌐️pdf-browser-journey.md
"""
import pathlib
import re
import sys

import pymupdf
import pypdf


def xref_offsets(path):
    data = pathlib.Path(path).read_bytes()
    assert data.startswith(b"%PDF-") and data.rstrip().endswith(b"%%EOF"), path
    terminal = re.search(rb"startxref\s+(\d+)\s+%%EOF\s*\Z", data)
    assert terminal is not None, f"{path}: missing terminal startxref"
    offset = int(terminal.group(1))
    head = data[offset:offset + 64]
    if not re.match(rb"xref\s", head):
        indirect = re.match(rb"(\d+)\s+\d+\s+obj\b", head)
        assert indirect is not None, (path, "invalid startxref", offset)
        with pymupdf.open(path) as doc:
            assert doc.xref_get_key(int(indirect.group(1)), "Type") == ("name", "/XRef"), (path, offset)
    entry = rb"\d{10}[ \t]+\d{5}[ \t]+[nf][ \t]*(?:\r\n|\r|\n)"
    subsection = rb"(\d+)[ \t]+(\d+)[ \t]*(?:\r\n|\r|\n)\s*((?:" + entry + rb"\s*)+)"
    table_pattern = re.compile(rb"(?<!\S)xref\s+((?:" + subsection + rb")+)trailer\b")
    if re.match(rb"xref\s", head):
        assert table_pattern.match(data, offset), (path, "unrecognized terminal xref table", offset)
    sections = 0
    for table in table_pattern.finditer(data):
        sections += 1
        for sub in re.finditer(subsection, table.group(1)):
            entries = re.findall(rb"(\d{10})[ \t]+(\d{5})[ \t]+([nf])", sub.group(3))
            assert len(entries) == int(sub.group(2)), (path, "xref subsection length", sub.group(1))
            for index, (offset, generation, state) in enumerate(entries):
                if state == b"n":
                    number = int(sub.group(1)) + index
                    position = int(offset)
                    header = rb"%d\s+%d\s+obj\b" % (number, int(generation))
                    assert re.match(header, data[position:position + 64]), (path, number, position)
    return sections


def read(path, password="", expected_encrypted=None):
    mu = pymupdf.open(path)
    py = pypdf.PdfReader(path, strict=True)
    if expected_encrypted is not None:
        assert bool(mu.needs_pass) == py.is_encrypted == expected_encrypted, (path, mu.needs_pass, py.is_encrypted, expected_encrypted)
    if mu.needs_pass or py.is_encrypted:
        assert password and mu.authenticate(password) > 0 and py.decrypt(password) > 0, path
    assert mu.page_count == len(py.pages) > 0, (mu.page_count, len(py.pages))
    for index, page in enumerate(py.pages):
        page.extract_text()
        assert mu[index].get_text() is not None
    return mu, py


def ops(path, title, marker):
    mu, py = read(path)
    xref_offsets(path)
    assert mu.page_count == 2, mu.page_count
    assert mu.metadata["title"] == title == py.metadata.title, (mu.metadata, py.metadata)
    assert mu[1].rotation == 90 == py.pages[1].rotation, (mu[1].rotation, py.pages[1].rotation)
    assert [round(v) for v in mu[1].mediabox] == [0, 0, 595, 842], mu[1].mediabox
    assert [round(v) for v in mu[0].mediabox] == [0, 0, 612, 792], mu[0].mediabox
    assert marker in mu[1].get_text(), repr(mu[1].get_text())
    assert marker in py.pages[1].extract_text(), repr(py.pages[1].extract_text())
    assert any(drawing.get("fill") == (1.0, 0.0, 0.0) for drawing in mu[1].get_drawings()), mu[1].get_drawings()
    print(f"ok ops {path}: 2 pages, rotation 90, A4, text, red rectangle, title")


def encryption_expectation(name):
    algorithms = {"aes128": (4, 4), "aes256": (5, 6), "rc4-128": (2, 3), "rc4-40": (1, 2)}
    if re.fullmatch(r"(?:en|de)-encrypt-removed\.pdf", name):
        return None
    if re.fullmatch(r"(?:en|de)-encrypt-before-removal\.pdf", name):
        return algorithms["aes128"]
    match = re.fullmatch(r"(?:en|de)-encrypt-(aes128|aes256|rc4-128|rc4-40)(?:-(redone|undone|reopened-resaved))?\.pdf", name)
    if match:
        algorithm, stage = match.groups()
        assert stage != "reopened-resaved" or algorithm.startswith("aes"), name
        return None if stage == "undone" else algorithms[algorithm]
    assert not re.match(r"(?:en|de)-encrypt-", name), f"unknown encryption artifact: {name}"
    return None


def every(folder):
    files = sorted(pathlib.Path(folder).glob("*.pdf"))
    assert files, f"no saved PDFs in {folder}"
    for file in files:
        encryption = encryption_expectation(file.name)
        mu, py = read(str(file), "user" if encryption else "", encryption is not None)
        if encryption:
            actual = py.trailer["/Encrypt"]
            assert (int(actual["/V"]), int(actual["/R"])) == encryption, (file, actual)
        for page in mu:
            pixmap = page.get_pixmap(dpi=36)
            assert pixmap.width > 0 and pixmap.height > 0, (file.name, page.number)
        protection = "plain" if encryption is None else f"password protected V={encryption[0]} R={encryption[1]}"
        print(f"ok {file.name}: {protection}, {xref_offsets(str(file))} xref sections with exact offsets, {mu.page_count} pages, pdf {py.pdf_header}, title {mu.metadata.get('title')!r}, text {mu[0].get_text().strip()[:60]!r}")


def thumbnail_order(path, marker, page="1"):
    mu, py = read(path)
    assert mu.page_count == len(py.pages) == 2
    assert page in ("1", "2"), page
    expected = [page == "1", page == "2"]
    for texts in ([page.get_text() for page in mu], [page.extract_text() for page in py.pages]):
        assert [marker in text for text in texts] == expected, (path, texts)
    xref_offsets(path)
    print(f"both readers found {marker!r} only on page {page}")


if __name__ == "__main__":
    if sys.argv[1] == "thumbnail":
        thumbnail_order(*sys.argv[2:5])
    elif sys.argv[1] == "ops":
        ops(*sys.argv[2:5])
    else:
        every(sys.argv[2])
