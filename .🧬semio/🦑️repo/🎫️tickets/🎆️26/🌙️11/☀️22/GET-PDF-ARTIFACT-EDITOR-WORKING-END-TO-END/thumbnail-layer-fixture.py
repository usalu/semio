import json, pathlib, sys
from pypdf import PdfWriter, PdfReader
from pypdf.generic import DecodedStreamObject, NameObject
import fitz

root = pathlib.Path(__file__).parent
spec = json.loads((root / "thumbnail-layer-fixture.json").read_text())
out = root / "🗑️generated" / "thumbnail-layer-fixture"
out.mkdir(parents=True, exist_ok=True)
for case in spec["cases"]:
    writer = PdfWriter()
    page = writer.add_blank_page(width=100, height=100)
    data = b"0 0 0 rg\n" + b"10 10 20 20 re f\n" * case["marks"]
    stream = DecodedStreamObject()
    stream.set_data(data)
    page[NameObject("/Contents")] = writer._add_object(stream.flate_encode())
    writer.add_blank_page(width=100, height=100)
    path = out / (case["name"] + ".pdf")
    with path.open("wb") as target: writer.write(target)
    reader = PdfReader(path, strict=True)
    ops = reader.pages[0].get_contents().operations
    assert sum(op == b"re" for _, op in ops) == case["marks"]
    assert sum(op == b"f" for _, op in ops) == case["marks"]
    assert len(reader.pages) == spec["pages"]
    doc = fitz.open(path)
    assert len(doc) == spec["pages"]
    pix = doc[0].get_pixmap(alpha=False)
    assert min(pix.samples) < 32 and max(pix.samples) > 240
    print(json.dumps({"case":case["name"],"marks":case["marks"],"pages":len(doc),"bytes":path.stat().st_size,"pixSize":[pix.width,pix.height],"blackWhite":True}))
