import json
import pathlib
import sys

import pymupdf
from pypdf import PdfReader

case = json.loads(pathlib.Path(__file__).with_name("find-requested-index-vectors.json").read_text())
target = pathlib.Path(sys.argv[1])
target.parent.mkdir(parents=True, exist_ok=True)
with pymupdf.open() as document:
    for index in range(case["pages"]):
        page = document.new_page(width=240, height=240)
        if index in case["printedOn"]:
            page.insert_text((30, 30), case["query"])
    document.save(target)

pdf = PdfReader(target)
pypdf_matches = [index for index, page in enumerate(pdf.pages) if case["query"] in page.extract_text()]
with pymupdf.open(target) as file:
    mupdf_matches = [index for index, page in enumerate(file) if case["query"] in page.get_text()]
assert pypdf_matches == mupdf_matches == case["printedOn"]

for step in case["steps"]:
    target_index = step["target"]
    target_page = pypdf_matches[target_index] if target_index is not None and target_index < len(pypdf_matches) else None
    scan = case["pages"] if target_page is None else max(step["asOf"], target_page + 1)
    assert scan == step["expectedScanned"]
    print(step["asOf"], target_index, scan)

for step in case["paintedSlices"]:
    lower, upper = step["painted"]
    for matches in (pypdf_matches, mupdf_matches):
        visible = any(step["previous"] <= page < step["scanned"] and lower <= page < upper for page in matches)
        assert visible == step["visible"]
        assert (step["previous"] < step["scanned"]) == step["controls"]
        assert (step["scanned"] < case["pages"]) == step["pending"]
print(f"{len(case['paintedSlices'])} visible projection cases passed pypdf and MuPDF")
