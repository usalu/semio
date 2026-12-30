"""Writes the staged form widget fixture; names, field types and values of every widget are read back with MuPDF."""
import json, pathlib, sys, pymupdf

ticket = pathlib.Path(__file__).resolve().parent
target = next(ticket.glob("STAGE-UI/tree/**/✏️editor/🖼️page")) / "🧪️tests/🔬️unit/🧪️form-widgets.json"

def stream(dictionary, body):
    return f"{dictionary[:-2]}/Length {len(body)} >>\nstream\n{body}\nendstream"

def widget(name, rect, extra):
    return f"<< /Type /Annot /Subtype /Widget /F 4 /Rect [{' '.join(map(str, rect))}] /T ({name}) {extra} >>"

mark = "<< /Type /XObject /Subtype /Form /BBox [0 0 16 16] >>"
states = lambda on: f"/AP << /N << /{on} 12 0 R /Off 13 0 R >> >>"
rects = [[20, 160, 120, 178], [20, 130, 36, 146], [20, 100, 36, 116], [44, 100, 60, 116], [20, 70, 120, 88], [20, 40, 120, 60], [20, 10, 120, 28]]
objects = [
    "<< /Type /Catalog /Pages 2 0 R /AcroForm << /Fields [5 0 R 6 0 R 14 0 R 9 0 R 10 0 R 11 0 R] >> >>",
    "<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
    "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 200] /Contents 4 0 R /Annots [5 0 R 6 0 R 7 0 R 8 0 R 9 0 R 10 0 R 11 0 R] >>",
    stream("<< >>", ""),
    widget("fullname", rects[0], "/FT /Tx /V (Ada) /TU (Full name)"),
    widget("agree", rects[1], "/FT /Btn /V /Off /AS /Off " + states("Yes")),
    f"<< /Type /Annot /Subtype /Widget /F 4 /Parent 14 0 R /Rect [{' '.join(map(str, rects[2]))}] /AS /a " + states("a") + " >>",
    f"<< /Type /Annot /Subtype /Widget /F 4 /Parent 14 0 R /Rect [{' '.join(map(str, rects[3]))}] /AS /Off " + states("b") + " >>",
    widget("country", rects[4], "/FT /Ch /Ff 131072 /Opt [(Switzerland) (Germany)] /V (Germany)"),
    widget("remarks", rects[5], "/FT /Tx /Ff 4096"),
    widget("locked", rects[6], "/FT /Tx /Ff 1 /V (fixed)"),
    stream(mark, "0 0 16 16 re S"),
    stream(mark, ""),
    "<< /FT /Btn /Ff 49152 /T (size) /V /a /Kids [7 0 R 8 0 R] >>",
]
cases = [
    {"object": "p0:a0", "label": "Full name", "control": {"text": {"multiline": False}}, "press": "type"},
    {"object": "p0:a1", "label": "agree", "control": {"toggle": False}, "press": {"fill": {"page": 1, "object": "agree", "text": "Yes"}}},
    {"object": "p0:a2", "label": "size", "control": {"radio": "a", "checked": True}, "press": "select"},
    {"object": "p0:a3", "label": "size", "control": {"radio": "b", "checked": False}, "press": {"fill": {"page": 1, "object": "size", "text": "b", "widget": "p0:a3"}}},
    {"object": "p0:a4", "label": "country", "control": "choice", "press": "select"},
    {"object": "p0:a5", "label": "remarks", "control": {"text": {"multiline": True}}, "press": "select"},
    {"object": "p0:a6", "label": None, "control": None, "press": None},
]

body, offsets = b"%PDF-1.7\n", []
for number, text in enumerate(objects, 1):
    offsets.append(len(body))
    body += f"{number} 0 obj\n{text}\nendobj\n".encode()
xref = len(body)
body += f"xref\n0 {len(objects) + 1}\n0000000000 65535 f \n".encode() + "".join(f"{o:010d} 00000 n \n" for o in offsets).encode()
body += f"trailer\n<< /Size {len(objects) + 1} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n".encode()
read = list(pymupdf.open(stream=body, filetype="pdf")[0].widgets())
assert len(read) == len(cases), [w.field_name for w in read]
for case, found, rect in zip(cases, read, rects):
    case["name"], case["type"], case["value"] = found.field_name, found.field_type_string, str(found.field_value)
    case["at"] = [(rect[0] + rect[2]) / 2, 200 - (rect[1] + rect[3]) / 2]
    print(case["object"], case["name"], case["type"], repr(case["value"]))
target.parent.mkdir(parents=True, exist_ok=True)
target.write_text('{"objects":[\n' + ",\n".join(json.dumps(o, ensure_ascii=False) for o in objects) + '\n],\n"widgets":[\n' + ",\n".join(json.dumps(c, ensure_ascii=False, separators=(",", ":")) for c in cases) + "\n]}\n")
