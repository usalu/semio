"""🧊️ Neutral cold-offline PDF and independent two-reader assertions."""
import json
import pathlib
import sys

import pymupdf
import pypdf

MARKERS = ("ColdOfflineBase", "First durable edit", "Second offline edit")


def fixture(path):
    path.parent.mkdir(parents=True, exist_ok=True)
    doc = pymupdf.open()
    doc.new_page(width=400, height=500).insert_text((36, 60), MARKERS[0])
    doc.save(path)
    doc.close()
    verify(path, "source")


def verify(path, stage):
    count = {"source": 1, "online": 2, "offline": 3}[stage]
    mu, py = pymupdf.open(path), pypdf.PdfReader(path)
    assert len(mu) == len(py.pages) == 1
    output = {}
    for name, text in (("mupdf", mu[0].get_text()), ("pypdf", py.pages[0].extract_text())):
        assert all((marker in text) == (index < count) for index, marker in enumerate(MARKERS)), (name, stage)
        output[name] = {"pages": 1, "markers": list(MARKERS[:count])}
    print(json.dumps({"stage": stage, "readers": output}))


if __name__ == "__main__":
    if len(sys.argv) == 3 and sys.argv[1] == "fixture":
        fixture(pathlib.Path(sys.argv[2]))
    elif len(sys.argv) == 4 and sys.argv[1] == "verify":
        verify(pathlib.Path(sys.argv[2]), sys.argv[3])
    else:
        raise SystemExit("usage: cold-offline-oracle.py fixture <pdf> | verify <pdf> source|online|offline")
