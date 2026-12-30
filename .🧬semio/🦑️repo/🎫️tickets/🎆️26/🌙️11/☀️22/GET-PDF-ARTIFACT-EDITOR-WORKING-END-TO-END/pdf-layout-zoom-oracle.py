from io import BytesIO
from pathlib import Path
import json
import sys
from pypdf import PdfReader, PdfWriter

fixture = json.loads(Path(sys.argv[1]).read_text())
box = fixture["page"]
out = PdfWriter()
for _ in range(2):
    out.add_blank_page(box["width"], box["height"])
stream = BytesIO()
out.write(stream)
pages = PdfReader(stream).pages
stride = float(pages[0].mediabox.height) + box["gap"]
explicit = None
for case in fixture["zoomReports"]:
    args = case["args"]
    number = int((args["y"] + args["height"] / 2) // stride) + 1
    assert 1 <= number <= len(pages)
    explicit = args.get("zoom", explicit)
    factor = args.get("layoutZoom") if explicit is None else explicit
    calls = [{"action": "go-to-page", "args": {"page": number}}]
    if explicit is None:
        calls.append({"action": "actual-size"})
    else:
        calls[0]["args"]["extra"] = str(explicit)
    assert factor == case["expectFactor"]
    assert (explicit is None and number == 1) == case["initial"]
    assert calls == case["calls"]
print(f"{len(fixture['zoomReports'])} PDF viewport reports match the independently read page boxes")
