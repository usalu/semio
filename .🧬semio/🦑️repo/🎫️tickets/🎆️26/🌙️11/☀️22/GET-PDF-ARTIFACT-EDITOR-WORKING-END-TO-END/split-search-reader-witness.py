from pathlib import Path
import json
import fitz
from pypdf import PdfWriter, PdfReader
from pypdf.generic import DecodedStreamObject, DictionaryObject, NameObject, ContentStream
root = Path(__file__).parent / "🗑️generated" / "split-search-witness"
root.mkdir(parents=True, exist_ok=True)
path = root / "split.pdf"
w = PdfWriter()
p = w.add_blank_page(width=400, height=200)
font = DictionaryObject({NameObject("/Type"): NameObject("/Font"), NameObject("/Subtype"): NameObject("/Type1"), NameObject("/BaseFont"): NameObject("/Helvetica")})
p[NameObject("/Resources")] = DictionaryObject({NameObject("/Font"): DictionaryObject({NameObject("/F1"): w._add_object(font)})})
s = DecodedStreamObject()
s.set_data(b"BT /F1 14 Tf 40 150 Td (hel) Tj 1 0 0 rg (lo) Tj ET\n")
p[NameObject("/Contents")] = w._add_object(s)
with path.open("wb") as f: w.write(f)
r = PdfReader(path)
ops = [str(x[0][0]) for x in ContentStream(r.pages[0].get_contents(), r).operations if x[1] == b"Tj"]
assert ops == ["hel", "lo"], ops
with fitz.open(path) as doc:
    text = doc[0].get_text().strip()
    matches = len(doc[0].search_for("hello"))
    assert text == "hello" and matches >= 1, (text, matches)
    print(json.dumps({"authoredTj": ops, "pypdfText": r.pages[0].extract_text().strip(), "mupdfText": text, "mupdfMatchRects": matches}))
