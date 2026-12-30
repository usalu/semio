"""🧪️ Check both PDF readers against exact crop, media and page-count controls."""
import hashlib
import json
import runpy
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

from pypdf import PdfWriter
from pypdf.generic import RectangleObject

HERE = Path(__file__).parent
CASE = json.loads((HERE / "pdf-crop-document-cases.json").read_text(encoding="utf-8"))
baseline = "--baseline" in sys.argv
oracle = runpy.run_path(str(HERE / ("batch2-oracle.py" if baseline else "pdf-crop-document-oracle.py")))
failures = []
with TemporaryDirectory(dir=HERE / "🗑️generated") as directory:
    for index, row in enumerate(CASE["controls"]):
        writer = PdfWriter()
        for _ in range(row.get("count", CASE["pages"])):
            writer.add_blank_page(width=CASE["media"][2], height=CASE["media"][3])
        for page, field, box in row["edits"]:
            target = writer.pages[page - 1]
            if field == "media":
                target.mediabox = RectangleObject(box)
            else:
                height = float(target.mediabox.top)
                target.cropbox = RectangleObject([box[0], height - box[3], box[2], height - box[1]])
        path = Path(directory) / f"{index}.pdf"
        with path.open("wb") as stream:
            writer.write(stream)
        try:
            if baseline:
                expected = CASE["crop"] if row["mode"] == "cropped" else CASE["media"]
                oracle["cropbox"](path, "1", *expected)
                oracle["cropbox"](path, "2", *CASE["media"])
            else:
                data = path.read_bytes()
                witness = oracle["crop_document"](data, row["mode"])
                assert witness["mode"] == row["mode"] and witness["pages"] == CASE["pages"]
                assert witness["sha256"] == hashlib.sha256(data).hexdigest()
                assert [reader["name"] for reader in witness["readers"]] == ["pypdf", "PyMuPDF"]
        except (ValueError, AssertionError, IndexError):
            if row["pass"]:
                failures.append((row["name"], "unexpected refusal"))
        else:
            if not row["pass"]:
                failures.append((row["name"], "wrong geometry admitted"))
assert not failures, failures
print(f"{len(CASE['controls'])} dual-parser crop document controls passed")
