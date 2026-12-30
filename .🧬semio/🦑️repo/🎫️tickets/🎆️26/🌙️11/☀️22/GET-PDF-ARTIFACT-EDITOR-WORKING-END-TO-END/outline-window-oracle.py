import io
import json
import pathlib
import sys
import pymupdf
from pypdf import PdfReader, PdfWriter

cases = json.loads(pathlib.Path(sys.argv[1]).read_text(encoding="utf-8"))

def write_outline(writer, nodes, parent=None):
    for node in nodes:
        row = writer.add_outline_item(title=node["title"], page_number=0, parent=parent)
        write_outline(writer, node.get("children", []), row)

def pypdf_rows(nodes, prefix=()):
    slot = -1
    for node in nodes:
        if isinstance(node, list):
            yield from pypdf_rows(node, prefix + (slot,))
        else:
            slot += 1
            yield [".".join(map(str, prefix + (slot,))), node.title]

def mupdf_rows(document):
    path = []
    for depth, title, _ in document.get_toc():
        if depth > len(path):
            path.append(0)
        else:
            path = path[:depth]
            path[-1] += 1
        yield [".".join(map(str, path)), title]

for case in cases:
    writer = PdfWriter()
    writer.add_blank_page(220, 220)
    write_outline(writer, case["nodes"])
    buffer = io.BytesIO()
    writer.write(buffer)
    start, stop = case["offset"], case["offset"] + case["count"]
    reference = list(pypdf_rows(PdfReader(buffer).outline))
    with pymupdf.open(stream=buffer.getvalue(), filetype="pdf") as document:
        assert list(mupdf_rows(document)) == reference, case["id"]
    assert reference[:case["cap"]][start:stop] == case["expected"], case["id"]
    assert (len(reference) > case["cap"]) == case["truncated"], case["id"]
print(f"{len(cases)} outline window controls agree with pypdf and PyMuPDF")
