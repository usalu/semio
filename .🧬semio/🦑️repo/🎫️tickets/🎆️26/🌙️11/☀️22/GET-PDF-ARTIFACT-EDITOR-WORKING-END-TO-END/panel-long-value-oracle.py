import json
import pathlib
import sys
import pymupdf
from pypdf import PdfReader, PdfWriter
from pypdf.generic import DictionaryObject, NameObject, TextStringObject

vectors, output = map(pathlib.Path, sys.argv[1:])
output.mkdir(parents=True, exist_ok=True)
for index, (_, unit, count, editable) in enumerate(json.loads(vectors.read_text(encoding="utf-8"))["cases"]):
    value = unit * count + "TAIL"
    assert (len(value.encode("utf-8")) <= 512) == editable
    path = output / f"{index}.pdf"
    writer = PdfWriter()
    page = writer.add_blank_page(220, 220)
    writer.add_outline_item(title=value, page_number=0)
    writer.add_metadata({"/Title": value})
    writer.root_object[NameObject("/Lang")] = TextStringObject("de-DE")
    structure = DictionaryObject({
        NameObject("/Type"): NameObject("/StructElem"),
        NameObject("/S"): NameObject("/Figure"),
        NameObject("/Alt"): TextStringObject(value),
        NameObject("/Pg"): page.indirect_reference,
    })
    structure_ref = writer._add_object(structure)
    tree = DictionaryObject({
        NameObject("/Type"): NameObject("/StructTreeRoot"),
        NameObject("/K"): structure_ref,
    })
    tree_ref = writer._add_object(tree)
    structure[NameObject("/P")] = tree_ref
    writer.root_object[NameObject("/StructTreeRoot")] = tree_ref
    with path.open("wb") as stream:
        writer.write(stream)
    reader = PdfReader(path)
    assert reader.outline[0].title == value
    assert reader.metadata.title == value
    assert reader.trailer["/Root"]["/Lang"] == "de-DE"
    assert reader.trailer["/Root"]["/StructTreeRoot"]["/K"]["/Alt"] == value
    with pymupdf.open(path) as document:
        assert document.get_toc()[0][1] == value
        assert document.metadata["title"] == value
        assert document.xref_get_key(document.pdf_catalog(), "Lang") == ("string", "de-DE")
        kind, alternative = document.xref_get_key(structure_ref.idnum, "Alt")
        assert kind == "string" and alternative == value
print("6 metadata, bookmark title and figure alternative controls read identically with pypdf and PyMuPDF")
