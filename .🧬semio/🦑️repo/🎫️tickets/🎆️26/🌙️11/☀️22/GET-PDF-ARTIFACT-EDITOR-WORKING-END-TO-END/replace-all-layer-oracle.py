import json
from pathlib import Path
import fitz
from pypdf import PdfReader
from pypdf.generic import ContentStream

root = Path(__file__).resolve().parent
vectors = json.loads((root / "replace-all-layer-vectors.json").read_text())
out = root / "🗑️generated/replace-all-layer"
out.mkdir(parents=True, exist_ok=True)

def create(path, text):
    doc = fitz.open()
    a = doc.add_ocg("A", on=True)
    b = doc.add_ocg("B", on=False)
    page = doc.new_page(width=240, height=120)
    page.insert_text((20, 40), text["A"], oc=a)
    page.insert_text((20, 80), text["B"], oc=b)
    doc.save(path)
    doc.close()

def check(path, expected):
    reader = PdfReader(path)
    oc = reader.trailer["/Root"]["/OCProperties"]
    names = {str(ref.get_object()["/Name"]) for ref in oc["/OCGs"]}
    assert names == {"A", "B"}
    ops = ContentStream(reader.pages[0].get_contents(), reader).operations
    assert sum(op == b"BDC" for _, op in ops) == 2
    for value in expected.values():
        assert value in reader.pages[0].extract_text()
    for name in ("A", "B"):
        with fitz.open(path) as doc:
            groups = {v["name"]: k for k, v in doc.get_ocgs().items()}
            doc.set_layer(-1, on=[groups[name]], off=[groups["B" if name == "A" else "A"]])
            toggled = out / (path.stem + "-view-" + name + ".pdf")
            doc.save(toggled)
        with fitz.open(toggled) as view:
            actual = view[0].get_text().strip()
            assert actual == expected[name], (name, actual, expected[name])

initial = {"A": "MARK A", "B": "MARK B"}
create(out / "source.pdf", initial)
check(out / "source.pdf", initial)
for case in vectors:
    expected = {name: text.replace("MARK", "CHANGED") if case["includeHidden"] or name in case["visible"] else text for name, text in initial.items()}
    assert expected == case["expected"]
    path = out / (case["id"] + ".pdf")
    create(path, expected)
    check(path, expected)
print("three layer selection controls verified by pypdf and MuPDF")
