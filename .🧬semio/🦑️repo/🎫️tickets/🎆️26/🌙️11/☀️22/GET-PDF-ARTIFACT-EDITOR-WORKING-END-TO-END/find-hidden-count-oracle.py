import json, re
from pathlib import Path
import fitz
from pypdf import PdfReader
from pypdf.generic import ContentStream

root = Path(__file__).resolve().parent
vectors = json.loads((root / "find-hidden-count-vectors.json").read_text())
for case in vectors:
    needle = case["query"].lower()
    pattern = re.compile("(?=" + re.escape(needle) + ")")
    counts = []
    for run in case["runs"]:
        folded = "".join(c.lower() for c in run)
        boundaries = {0}
        pos = 0
        for char in run:
            pos += len(char.lower())
            boundaries.add(pos)
        counts.append(sum(m.start() in boundaries and m.start() + len(needle) in boundaries for m in pattern.finditer(folded)))
    assert sum(counts) == case["count"], (case["id"], counts)

out = root / "🗑️generated/find-hidden-count"
out.mkdir(parents=True, exist_ok=True)
path = out / "hidden.pdf"
doc = fitz.open()
hidden = doc.add_ocg("Hidden", on=False)
page = doc.new_page()
page.insert_text((30, 40), "aaa", oc=hidden)
doc.save(path)
doc.close()
reader = PdfReader(path)
oc = reader.trailer["/Root"]["/OCProperties"]
assert [str(x.get_object()["/Name"]) for x in oc["/OCGs"]] == ["Hidden"]
assert len(oc["/D"]["/OFF"]) == 1
assert reader.pages[0].extract_text().strip() == "aaa"
assert sum(op == b"BDC" for _, op in ContentStream(reader.pages[0].get_contents(), reader).operations) == 1
with fitz.open(path) as doc:
    assert doc[0].get_text().strip() == ""
print(f"{len(vectors)} regex controls and hidden OCG fixture passed")
