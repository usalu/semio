"""📎️ Portable attachment fixture checked independently by MuPDF and pypdf."""
import pathlib
import sys

import pymupdf
import pypdf

ORIGINAL = "original.bin"
ADDED = "added.bin"
MARKER = "Attachment document marker"


def contents(folder):
    return {ORIGINAL: (folder / ORIGINAL).read_bytes(), ADDED: (folder / ADDED).read_bytes()}


def fixture(folder):
    folder.mkdir(parents=True, exist_ok=True)
    (folder / ORIGINAL).write_bytes(bytes((0, 1, 2, 127, 128, 254, 255)) + b"existing\n")
    (folder / ADDED).write_bytes(bytes((255, 0, 100, 50, 0, 200)) + b"added\n")
    doc = pymupdf.open()
    doc.new_page(width=400, height=500).insert_text((36, 60), MARKER)
    doc.embfile_add(ORIGINAL, contents(folder)[ORIGINAL], filename=ORIGINAL, desc="Existing binary file")
    doc.save(folder / "attachment-source.pdf")
    doc.close()
    check(folder, folder / "attachment-source.pdf", "source")


def check(folder, pdf, stage):
    expected = contents(folder)
    selected = {"source": [ORIGINAL], "added": [ORIGINAL, ADDED], "removed": [ADDED]}[stage]
    expected = {key: expected[key] for key in selected}
    mu = pymupdf.open(pdf)
    py = pypdf.PdfReader(pdf)
    assert len(mu) == len(py.pages) == 1
    assert MARKER in mu[0].get_text() and MARKER in py.pages[0].extract_text()
    names = mu.embfile_names()
    assert len(names) == len(expected) and set(names) == set(expected), (names, list(expected))
    assert {name: mu.embfile_get(name) for name in names} == expected
    found = py.attachments
    assert set(found) == set(expected), (list(found), list(expected))
    assert all(len(found[name]) == 1 and found[name][0] == body for name, body in expected.items())
    print("both PDF readers agree on " + stage + " attachment names, bytes and document text")


def downloaded(folder, name, path):
    assert name in (ORIGINAL, ADDED)
    assert path.read_bytes() == contents(folder)[name], "download bytes differ"
    print("download bytes match " + name)


if __name__ == "__main__":
    if len(sys.argv) == 3 and sys.argv[1] == "fixture":
        fixture(pathlib.Path(sys.argv[2]))
    elif len(sys.argv) == 5 and sys.argv[1] == "check":
        check(pathlib.Path(sys.argv[2]), pathlib.Path(sys.argv[3]), sys.argv[4])
    elif len(sys.argv) == 5 and sys.argv[1] == "download":
        downloaded(pathlib.Path(sys.argv[2]), sys.argv[3], pathlib.Path(sys.argv[4]))
    else:
        raise SystemExit("usage: attachment-neutral.py fixture <dir> | check <dir> <pdf> source|added|removed | download <dir> <name> <file>")
