import io
import json
import re
import sys
from pathlib import Path

import pymupdf
from pypdf import PdfReader, PdfWriter
from pypdf.generic import DecodedStreamObject, DictionaryObject, NameObject

def document(second):
    writer = PdfWriter()
    page = writer.add_blank_page(300, 240)
    font = DictionaryObject({NameObject("/Type"): NameObject("/Font"), NameObject("/Subtype"): NameObject("/Type1"), NameObject("/BaseFont"): NameObject("/Helvetica")})
    page[NameObject("/Resources")] = DictionaryObject({NameObject("/Font"): DictionaryObject({NameObject("/F1"): font})})
    stream = DecodedStreamObject()
    stream.set_data(f"BT /F1 10 Tf 1 0 0 1 20 200 Tm [(Hel) (lo)] TJ 1 0 0 1 20 160 Tm ({second}) Tj ET".encode("ascii"))
    page[NameObject("/Contents")] = writer._add_object(stream)
    out = io.BytesIO()
    writer.write(out)
    return out.getvalue()

def read(content):
    page = PdfReader(io.BytesIO(content)).pages[0]
    with pymupdf.open(stream=content, filetype="pdf") as doc:
        assert page.extract_text().split() == doc[0].get_text().split()
        assert sum(name == b"TJ" for _, name in page.get_contents().operations) == 1
        return page.extract_text().split(), doc[0].get_pixmap().samples

source = document("hello")
before, pixels = read(source)
for case in json.loads(Path(sys.argv[1]).read_text())["replacementNoop"]:
    pattern = re.compile(re.escape(case["query"]), 0 if case["matchCase"] else re.I)
    after = before.copy()
    if case["target"] is None:
        after = [pattern.sub(case["replacement"], line) for line in before]
    else:
        at = case["target"]
        hit = pattern.match(before[at], case["offset"])
        if hit is None:
            assert case["expected"] is None, case
            continue
        after[at] = before[at][:hit.start()] + case["replacement"] + before[at][hit.end():]
    assert after == case["expected"], case
    assert sum(a != b for a, b in zip(after, before)) == case["changed"], case
    other = source if after == before else document(after[1])
    readback, new_pixels = read(other)
    assert readback == after and (new_pixels == pixels) == (after == before), case
print("Six replacement no-op/changed/missing cases passed pypdf, MuPDF, and regex custody")
