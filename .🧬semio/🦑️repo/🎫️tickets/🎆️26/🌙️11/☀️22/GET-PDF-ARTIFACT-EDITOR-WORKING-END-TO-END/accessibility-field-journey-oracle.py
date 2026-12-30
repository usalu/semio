import hashlib
import json
import pathlib
import re
import sys
import pymupdf
from pypdf import PdfReader, PdfWriter
from pypdf.generic import ArrayObject, BooleanObject, DictionaryObject, NameObject, TextStringObject

vectors = json.loads(pathlib.Path(__file__).with_name("accessibility-field-journey-vectors.json").read_text(encoding="utf-8"))

def dictionary(**entries):
    return DictionaryObject({NameObject("/" + key): value for key, value in entries.items()})

def names(value):
    return NameObject("/" + value)

def write_fixture(path, values):
    writer = PdfWriter()
    page = writer.add_blank_page(220, 220)
    writer.add_metadata({"/Title": values["title"]})
    writer.root_object[names("Lang")] = TextStringObject(values["language"])
    writer.root_object[names("MarkInfo")] = dictionary(Marked=BooleanObject(True))
    item = dictionary(Type=names("StructElem"), S=names("Figure"), Alt=TextStringObject(values["alt"]), Pg=page.indirect_reference)
    item_ref = writer._add_object(item)
    tree = dictionary(Type=names("StructTreeRoot"), K=ArrayObject([item_ref]))
    tree_ref = writer._add_object(tree)
    item[names("P")] = tree_ref
    writer.root_object[names("StructTreeRoot")] = tree_ref
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("wb") as stream:
        writer.write(stream)

def pypdf_figures(node):
    item = node.get_object()
    if isinstance(item, list):
        return [figure for child in item for figure in pypdf_figures(child)]
    if not isinstance(item, DictionaryObject):
        return []
    own = [item["/Alt"]] if item.get("/S") == "/Figure" else []
    return own + (pypdf_figures(item["/K"]) if "/K" in item else [])

def references(kind, value):
    if kind == "xref":
        return [int(value.split()[0])]
    if kind == "array":
        return [int(reference) for reference in re.findall(r"(?<!\d)(\d+)\s+\d+\s+R\b", value)]
    return []

def mupdf_figures(document, catalog):
    pending = references(*document.xref_get_key(catalog, "StructTreeRoot"))
    seen = set()
    figures = []
    while pending:
        reference = pending.pop()
        assert reference not in seen
        seen.add(reference)
        if document.xref_get_key(reference, "S") == ("name", "/Figure"):
            kind, alternative = document.xref_get_key(reference, "Alt")
            assert kind == "string"
            figures.append(alternative)
        pending.extend(reversed(references(*document.xref_get_key(reference, "K"))))
    return figures

def read_fields(path):
    reader = PdfReader(path)
    root = reader.trailer["/Root"]
    [alt] = pypdf_figures(root["/StructTreeRoot"])
    pypdf = {"title": reader.metadata.title, "language": root["/Lang"], "alt": alt}
    with pymupdf.open(path) as document:
        catalog = document.pdf_catalog()
        [alt] = mupdf_figures(document, catalog)
        mupdf = {"title": document.metadata["title"], "language": document.xref_get_key(catalog, "Lang")[1], "alt": alt}
    assert pypdf == mupdf, (pypdf, mupdf)
    return pypdf

command, filename, variant = sys.argv[1:]
path = pathlib.Path(filename)
if command == "fixture":
    write_fixture(path, vectors[variant])
elif command != "check":
    raise ValueError(command)
observed = read_fields(path)
assert observed == vectors[variant], (observed, vectors[variant])
contents = path.read_bytes()
print(json.dumps({"readers": ["pypdf", "MuPDF"], "fields": observed, "bytes": len(contents), "sha256": hashlib.sha256(contents).hexdigest()}, ensure_ascii=False))
