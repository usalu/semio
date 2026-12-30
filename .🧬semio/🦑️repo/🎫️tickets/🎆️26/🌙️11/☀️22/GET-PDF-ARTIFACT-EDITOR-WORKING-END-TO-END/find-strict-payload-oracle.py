import json
from pathlib import Path
import fitz
from pypdf import PdfReader

root = Path(__file__).resolve().parent
vectors = json.loads((root / "find-strict-payload-vectors.json").read_text())

def unique(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError("duplicate key")
        result[key] = value
    return result

def valid(raw):
    try:
        data = json.loads(raw, object_pairs_hook=unique, parse_constant=lambda _: (_ for _ in ()).throw(ValueError()))
        if set(data) != {"page", "object", "text", "extra", "x", "y"}:
            return False
        unsigned = lambda n: type(n) is int and 0 <= n <= 4294967295
        return (unsigned(data["page"]) and isinstance(data["object"], str) and isinstance(data["text"], str) and isinstance(data["extra"], str) and type(data["x"]) is int and data["x"] in (0, 1) and unsigned(data["y"]))
    except (ValueError, TypeError):
        return False

for case in vectors:
    assert valid(case["raw"]) == case["accept"], case["id"]
source = root / "🗑️generated/find-address/source.pdf"
assert source.exists(), "run find-address-oracle.py first"
output = root / "🗑️generated/find-address/deleted.pdf"
with fitz.open(source) as doc:
    page = doc[0]
    matches = page.search_for("SAME MARKER")
    assert len(matches) == 1
    page.add_redact_annot(matches[0])
    page.apply_redactions()
    doc.save(output)
with fitz.open(output) as doc:
    assert [page.get_text().strip() for page in doc] == ["", "SAME MARKER"]
assert [page.extract_text().strip() for page in PdfReader(output).pages] == ["", "SAME MARKER"]
print(f"{len(vectors)} strict payload vectors and deletion verified by two PDF readers")
