import json
from pathlib import Path
import fitz
from pypdf import PdfReader

root = Path(__file__).resolve().parent
vectors = json.loads((root / "find-address-vectors.json").read_text())
out = root / "🗑️generated" / "find-address"
out.mkdir(parents=True, exist_ok=True)
source = out / "source.pdf"
doc = fitz.open()
for _ in range(2):
    page = doc.new_page(width=240, height=120)
    page.insert_text((30, 60), vectors["text"], fontsize=14)
doc.save(source)
doc.close()

def check(path, expected):
    with fitz.open(path) as d:
        actual = [p.get_text().strip() for p in d]
    other = [p.extract_text().strip() for p in PdfReader(path).pages]
    assert actual == expected, (path, actual, expected)
    assert other == expected, (path, other, expected)

check(source, [vectors["text"]] * 2)
for case in vectors["cases"]:
    doc = fitz.open(source)
    allowed = case["declaredPage"] == case["objectPage"]
    assert allowed == case["accepted"]
    if allowed:
        page = doc[case["objectPage"]]
        matches = page.search_for(vectors["text"])
        assert len(matches) == 1
        page.add_redact_annot(matches[0], text=vectors["replacement"], fontsize=12)
        page.apply_redactions()
    target = out / (case["id"] + ".pdf")
    doc.save(target)
    doc.close()
    check(target, case["expected"])
print("two readers agree on source and four address cases")
