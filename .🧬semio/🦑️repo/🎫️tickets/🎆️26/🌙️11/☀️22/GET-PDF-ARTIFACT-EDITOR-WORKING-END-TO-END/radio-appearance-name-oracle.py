import io
import json
import sys
from pathlib import Path

import pymupdf
from pypdf import PdfReader, PdfWriter
from pypdf.generic import ArrayObject, DecodedStreamObject, DictionaryObject, NameObject, NumberObject, RectangleObject, TextStringObject

def n(value):
    return NameObject("/" + value)

def appearance(writer, selected):
    stream = DecodedStreamObject()
    stream.update({n("Type"): n("XObject"), n("Subtype"): n("Form"), n("BBox"): RectangleObject([0, 0, 12, 12])})
    stream.set_data(b"0 g 2 2 8 8 re f" if selected else b"")
    return writer._add_object(stream)

def baseline(states, locked):
    writer = PdfWriter()
    page = writer.add_blank_page(150, 100)
    group = DictionaryObject({n("FT"): n("Btn"), n("T"): TextStringObject("group"), n("Ff"): NumberObject((1 << 15) | ((1 << 14) if locked else 0)), n("V"): n(states[0]), n("Kids"): ArrayObject()})
    parent = writer._add_object(group)
    on, off = appearance(writer, True), appearance(writer, False)
    for index, on_name in enumerate(states):
        x = 20 + index * 30
        widget = DictionaryObject({n("Type"): n("Annot"), n("Subtype"): n("Widget"), n("Rect"): RectangleObject([x, 20, x + 12, 32]), n("Parent"): parent, n("AS"): n(on_name if index == 0 else "Off"), n("AP"): DictionaryObject({n("N"): DictionaryObject({n(on_name): on, n("Off"): off})})})
        group[n("Kids")].append(writer._add_object(widget))
    page[n("Annots")] = group[n("Kids")]
    writer._root_object[n("AcroForm")] = writer._add_object(DictionaryObject({n("Fields"): ArrayObject([parent])}))
    return writer

def bytes_of(writer):
    output = io.BytesIO()
    writer.write(output)
    return output.getvalue()

def values(data, expected, states):
    reader = PdfReader(io.BytesIO(data))
    field = reader.get_fields()["group"]
    kids = field["/Kids"]
    want = ["/" + (name if name == expected else "Off") for name in states]
    assert field["/V"] == "/" + expected
    assert [kid.get_object()["/AS"] for kid in kids] == want
    with pymupdf.open(stream=data, filetype="pdf") as doc:
        assert [doc.xref_get_key(kid.idnum, "AS")[1] for kid in kids] == want
        group = kids[0].get_object().raw_get("/Parent").idnum
        assert doc.xref_get_key(group, "V")[1] == "/" + expected
        return doc[0].get_pixmap().samples

cases = json.loads(Path(sys.argv[1]).read_text())["radioAppearanceNames"]
for case in cases:
    states, value, locked = case["states"], case["input"], case["locked"]
    base = baseline(states, locked)
    source = bytes_of(base)
    reference = value if value in states or (value == "Off" and not locked) else None
    assert reference == case["selection"], case
    source_pixels = values(source, states[0], states)
    if reference is None:
        continue
    base.update_page_form_field_values(base.pages[0], {"group": "/" + value}, auto_regenerate=False)
    result_pixels = values(bytes_of(base), value, states)
    assert (source_pixels == result_pixels) == (value == states[0]), case
print(f"{len(cases)} radio state cases passed exact pypdf and MuPDF reads and render checks")
