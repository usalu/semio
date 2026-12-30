"""🔤️ Generate two independent scanned-page OCR vectors with MuPDF word geometry."""
import json
from pathlib import Path
import sys
import pymupdf

output = Path(sys.argv[1])
output.mkdir(parents=True, exist_ok=True)
cases = json.loads((Path(__file__).parent / "ocr-offline-cases.json").read_text(encoding="utf-8"))["cases"]
results = []
for case in cases:
    language, text = case["language"], case["text"]
    with pymupdf.open() as document:
        page = document.new_page(width=400, height=120)
        page.insert_text((30, 65), text, fontsize=24, fontname="helv")
        raster = page.get_pixmap(matrix=pymupdf.Matrix(3, 3), alpha=False)
        raster.save(output / (language + ".png"))
        words = [{"text": w[4], "box": [w[0]*3, w[1]*3, w[2]*3, w[3]*3]} for w in page.get_text("words")]
        results.append({"language": language, "width": raster.width, "height": raster.height, "words": words})
(output / "expected.json").write_text(json.dumps({"cases": results}, ensure_ascii=False, indent=2), encoding="utf-8")
