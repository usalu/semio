from pathlib import Path
import json, sys
import fitz
from pypdf import PdfReader, PdfWriter
from pypdf.generic import ArrayObject, DictionaryObject, FloatObject, NameObject, NumberObject, TextStringObject

mode, name = sys.argv[1:3]
path = Path(name)
if mode == "create":
    w = PdfWriter()
    p = w.add_blank_page(width=400, height=160)
    a = DictionaryObject({NameObject("/Type"):NameObject("/Annot"), NameObject("/Subtype"):NameObject("/Square"), NameObject("/Rect"):ArrayObject([NumberObject(20),NumberObject(50),NumberObject(80),NumberObject(110)]), NameObject("/Border"):ArrayObject([NumberObject(0),NumberObject(0),NumberObject(6)]), NameObject("/C"):ArrayObject([FloatObject(0.5)]), NameObject("/Contents"):TextStringObject("Gray witness")})
    p[NameObject("/Annots")] = ArrayObject([w._add_object(a)])
    with path.open("wb") as f: w.write(f)
elif mode != "check":
    raise ValueError(mode)
r = PdfReader(path)
matches = [a.get_object() for a in r.pages[0].get("/Annots", []) if a.get_object().get("/Contents") == "Gray witness"]
assert len(matches) == 1, len(matches)
a = matches[0]
actual = [float(v) for v in a.get("/C", [])]
expected = [0.5] if mode == "create" else [0.5, 0.6, 0.5]
assert len(actual) == len(expected) and all(abs(x-y)<1e-5 for x,y in zip(actual,expected)), actual
if mode == "create": assert "/AP" not in a
doc = fitz.open(path)
annotations = [a for a in doc[0].annots() if a.info.get("content") == "Gray witness"]
assert len(annotations) == 1
stroke = annotations[0].colors["stroke"]
assert len(stroke)==len(expected) and all(abs(x-y)<1e-5 for x,y in zip(stroke,expected)), stroke
print(json.dumps({"mode":mode,"pdfColor":actual,"mupdfColor":stroke,"appearance": "/AP" in a}))
