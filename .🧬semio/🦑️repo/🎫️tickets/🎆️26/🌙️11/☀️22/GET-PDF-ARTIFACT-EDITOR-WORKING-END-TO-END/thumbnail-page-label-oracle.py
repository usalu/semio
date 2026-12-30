import json
from hashlib import sha256
import sys
from pathlib import Path
import fitz
from pypdf import PdfReader, PdfWriter
from pypdf.generic import ArrayObject, DictionaryObject, NameObject, NumberObject, TextStringObject

root = Path(__file__).parent
case = json.loads((root / "thumbnail-page-label-cases.json").read_text())
styles = {"Decimal": "/D", "RomanUpper": "/R", "RomanLower": "/r", "LettersUpper": "/A", "LettersLower": "/a"}
writer = PdfWriter()
for _ in range(case["pageCount"]):
    writer.add_blank_page(80, 120)
entries = ArrayObject()
invalid = [-1, 4_294_967_303] if "--malformed-indices" in sys.argv[2:] else []
if invalid:
    entries.extend([NumberObject(invalid[0]), DictionaryObject({NameObject("/P"): TextStringObject("InvalidNegative")})])
for item in case["ranges"]:
    label = DictionaryObject()
    if item["style"]:
        label[NameObject("/S")] = NameObject(styles[item["style"]])
    if item["start"] != 1:
        label[NameObject("/St")] = NumberObject(item["start"])
    if item["prefix"] is not None:
        label[NameObject("/P")] = TextStringObject(item["prefix"])
    entries.extend([NumberObject(item["index"]), label])
if invalid:
    entries.extend([NumberObject(invalid[1]), DictionaryObject({NameObject("/P"): TextStringObject("InvalidHigh")})])
writer.root_object[NameObject("/PageLabels")] = DictionaryObject({NameObject("/Nums"): entries})
output = Path(sys.argv[1]) if len(sys.argv) > 1 else root / "🗑️generated" / "thumbnail-page-labels.pdf"
with output.open("wb") as stream:
    writer.write(stream)
reader = PdfReader(output, strict=True)
keys = reader.trailer["/Root"]["/PageLabels"]["/Nums"][::2]
assert [int(key) for key in keys if key < 0 or key > 4_294_967_295] == invalid
assert reader.page_labels == case["expected"]
with fitz.open(output) as document:
    actual = [document[i].get_label() for i in range(len(document))]
    assert actual[:10] == case["expected"][:10], actual
    differing = [(i, observed, expected) for i, (observed, expected)
                 in enumerate(zip(actual, case["expected"], strict=True)) if observed != expected]
    known = {12: "AB", 13: "AZ", 14: "BA", 15: "App-az", 16: "App-ba", 17: "App-bb",
             18: "<FEFF4ED89332>", 19: "<FEFF4ED89332>"}
    assert all(known.get(i) == observed for i, observed, _ in differing), differing
print(f"pypdf reproduced all {len(case['expected'])} ISO labels; MuPDF agreed on {len(actual) - len(differing)}")
for difference in differing:
    print("MuPDF divergence", difference)
print(json.dumps({"sha256": sha256(output.read_bytes()).hexdigest(), "pages": len(actual),
                  "labels": case["expected"], "invalidIndices": invalid, "pypdfExact": True, "mupdfAgreed": len(actual) - len(differing)}))

