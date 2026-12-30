import json
import pathlib
import sys

import pymupdf
from pypdf import PdfReader, PdfWriter
from pypdf.generic import ArrayObject, DictionaryObject, FloatObject, NameObject, TextStringObject

here = pathlib.Path(__file__).parent
directory = pathlib.Path(sys.argv[1])
directory.mkdir(parents=True, exist_ok=True)
vectors = json.loads((here / "comment-window-vectors.json").read_text())
vectors += json.loads((here / "comment-navigation-vectors.json").read_text())

def name(value):
    return NameObject("/" + value)

def fixture(path, counts):
    writer = PdfWriter()
    for page, count in enumerate(counts):
        sheet = writer.add_blank_page(240, 240)
        annotations = ArrayObject()
        for row in range(count):
            for subtype in ["Link", "Text"]:
                annotation = DictionaryObject({
                    name("Type"): name("Annot"), name("Subtype"): name(subtype),
                    name("Rect"): ArrayObject([FloatObject(x) for x in [20, 20, 40, 40]]),
                })
                if subtype == "Text":
                    annotation[name("Contents")] = TextStringObject(f"Comment {page} {row}")
                annotations.append(writer._add_object(annotation))
        sheet[name("Annots")] = annotations
    writer.write(path)

def selected(rows, current, offset):
    if offset is not None and offset < len(rows):
        start = offset
    else:
        index = len(rows) if offset is not None else next((index for index, (page, _) in enumerate(rows) if page >= current), len(rows))
        start = min(index, max(0, len(rows) - 40))
    return [[row, *value] for row, value in enumerate(rows) if start <= row < start + 40]

for case in vectors:
    path = directory / (case["name"] + ".pdf")
    fixture(path, case["pages"])
    pypdf = [(page, slot) for page, sheet in enumerate(PdfReader(path).pages)
             for slot, ref in enumerate(sheet["/Annots"]) if ref.get_object()["/Subtype"] == "/Text"]
    with pymupdf.open(path) as document:
        mupdf = [(page, slot) for page, sheet in enumerate(document)
                 for slot, (_, kind, _) in enumerate(sheet.annot_xrefs()) if kind == pymupdf.PDF_ANNOT_TEXT]
    assert pypdf == mupdf and len(mupdf) == sum(case["pages"]), case["name"]
    visible = selected(mupdf, case["current"], case.get("offset"))
    expected = [case["first"], case["last"]]
    assert ([visible[0], visible[-1]] if visible else [None, None]) == expected, case["name"]
    print(case["name"], len(visible), visible[:1], visible[-1:])
