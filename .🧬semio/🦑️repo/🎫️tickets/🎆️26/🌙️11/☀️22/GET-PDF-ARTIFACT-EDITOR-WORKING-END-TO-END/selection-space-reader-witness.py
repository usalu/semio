from pathlib import Path
import json
import fitz
from pypdf import PdfWriter, PdfReader
from pypdf.generic import DecodedStreamObject, DictionaryObject, NameObject, ContentStream

root = Path(__file__).parent / "🗑️generated" / "selection-space-witness"
root.mkdir(parents=True, exist_ok=True)
path = root / "space.pdf"
w = PdfWriter()
p = w.add_blank_page(width=400, height=200)
font = DictionaryObject({NameObject("/Type"): NameObject("/Font"), NameObject("/Subtype"): NameObject("/Type1"), NameObject("/BaseFont"): NameObject("/Helvetica")})
p[NameObject("/Resources")] = DictionaryObject({NameObject("/Font"): DictionaryObject({NameObject("/F1"): w._add_object(font)})})
s = DecodedStreamObject()
s.set_data(b"BT /F1 14 Tf 40 150 Td (A B ) Tj ET\nBT /F1 14 Tf 40 100 Td (C) Tj 30 0 Td (D) Tj ET\n")
p[NameObject("/Contents")] = w._add_object(s)
with path.open("wb") as f: w.write(f)
r = PdfReader(path)
ops = [[str(x) for x in operands] for operands, op in ContentStream(r.pages[0].get_contents(), r).operations if op == b"Tj"]
assert ops == [["A B "], ["C"], ["D"]], ops
doc = fitz.open(path)
trace = [[chr(c[0]) for c in span["chars"]] for span in doc[0].get_texttrace()]
assert ["".join(chars) for chars in trace] == ["A B ", "CD"], trace
glyphs = doc[0].get_texttrace()[1]["chars"]
assert glyphs[1][3][0] - glyphs[0][3][2] > 15
text = doc[0].get_text()
print(json.dumps({"content_Tj": ops, "trace_chars": ["".join(c) for c in trace], "trace_boxes": [[list(c[3]) for c in span["chars"]] for span in doc[0].get_texttrace()], "pymupdf_text": text, "pypdf_text": r.pages[0].extract_text()}, ensure_ascii=False))
