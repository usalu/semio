import json
import pathlib
import sys

import pymupdf
from pypdf import PdfReader, PdfWriter
from pypdf.generic import ArrayObject, BooleanObject, DictionaryObject, NameObject, NumberObject, TextStringObject

here = pathlib.Path(__file__).parent
vectors = json.loads((here / "form-widget-readonly-vectors.json").read_text())
target = pathlib.Path(sys.argv[1])
target.parent.mkdir(parents=True, exist_ok=True)

def name(value):
    return NameObject("/" + value)

writer = PdfWriter()
page = writer.add_blank_page(360, 480)
annotations = ArrayObject()
for slot, case in enumerate(vectors):
    low = 20 + 40 * slot
    button = case["type"] == "Btn"
    field = DictionaryObject({
        name("Type"): name("Annot"), name("Subtype"): name("Widget"),
        name("FT"): name(case["type"]), name("T"): TextStringObject(case["name"]),
        name("Ff"): NumberObject(case["flags"]),
        name("V"): name(case["value"]) if button else TextStringObject(case["value"]),
        name("Rect"): ArrayObject([NumberObject(x) for x in [20, low, 200, low + 22]]),
    })
    if button:
        field[name("AS")] = name(case["value"])
    if "option" in case:
        field[name("Opt")] = ArrayObject([ArrayObject([TextStringObject(x) for x in case["option"]])])
    annotations.append(writer._add_object(field))
page[name("Annots")] = annotations
writer.root_object[name("AcroForm")] = writer._add_object(DictionaryObject({name("Fields"): annotations, name("NeedAppearances"): BooleanObject(True)}))
writer.write(target)

read = PdfReader(target)
actual = {}
for slot, item in enumerate(read.pages[0]["/Annots"]):
    item = item.get_object()
    actual[item["/T"]] = (slot, item["/FT"][1:], item["/Ff"], str(item["/V"]).removeprefix("/") if item["/FT"] == "/Btn" else str(item["/V"]))
with pymupdf.open(target) as document:
    widgets = [xref for xref, kind, _ in document[0].annot_xrefs() if kind == pymupdf.PDF_ANNOT_WIDGET]
    assert len(widgets) == len(vectors)
    for slot, xref in enumerate(widgets):
        case = vectors[slot]
        label = document.xref_get_key(xref, "T")[1]
        type_ = document.xref_get_key(xref, "FT")[1].removeprefix("/")
        flags = int(document.xref_get_key(xref, "Ff")[1])
        kind, value = document.xref_get_key(xref, "V")
        value = value.removeprefix("/") if kind == "name" else value
        assert actual[label] == (slot, type_, flags, value) == (slot, case["type"], case["flags"], case["value"])
        assert label == case["name"]
        assert bool(flags & 1) == (case["display"] is not None)
        if "option" in case:
            assert list(read.pages[0]["/Annots"][slot].get_object()["/Opt"][0]) == case["option"]
            assert document.xref_get_key(xref, "Opt") == ("array", "[[(B)(Blue)]]")
        print(label, slot, flags, case["display"])
