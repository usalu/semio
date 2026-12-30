import io
import json
import sys
import pymupdf
from pypdf import PdfReader

case = json.load(open(sys.argv[1]))["targetedReplacement"]
pages = len(case["expected"])
target = case["page"] - 1
at = case["offset"]
run = case["run"]
assert run[at : at + len(case["query"])] == case["query"]
with pymupdf.open() as pdf:
    for index in range(pages):
        text = run if index != target else run[:at] + case["replacement"] + run[at + len(case["query"]) :]
        pdf.new_page(width=200, height=300).insert_text((20, 100), "Hello" + text)
    data = pdf.tobytes()
with pymupdf.open(stream=data) as pdf:
    assert ["".join(page.get_text().split()) for page in pdf] == case["expected"]
assert ["".join(page.extract_text().split()) for page in PdfReader(io.BytesIO(data)).pages] == case["expected"]
print(f"{pages} pages checked by MuPDF and pypdf")
