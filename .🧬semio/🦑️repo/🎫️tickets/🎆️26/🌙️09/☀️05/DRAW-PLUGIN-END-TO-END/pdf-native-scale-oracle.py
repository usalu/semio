"""🔮️ Independently checks the rendered scale PDF against the neutral grid recipe."""
import json
import sys
from pathlib import Path

import pypdfium2 as pdfium
from pypdfium2 import raw

law = json.loads((Path(__file__).parent / "pdf-native-scale-fixture.json").read_text())
scale = law["rasterScale"]
with pdfium.PdfDocument(Path(sys.argv[1]).read_bytes()) as document:
    assert len(document) == 1
    page = document[0]
    try:
        bitmap = page.render(scale=scale, force_bitmap_format=raw.FPDFBitmap_BGRA)
        try:
            assert (bitmap.width, bitmap.height) == (law["artboardWidth"] * scale, law["artboardHeight"] * scale)
            pixels = memoryview(bitmap.buffer).cast("B")
            for row in range(law["rows"]):
                for column in range(law["columns"]):
                    for dx, expected in ((0.5, law["opaqueRed"]), (1.5, law["opaqueWhite"])):
                        x = int((column * law["spacing"] + dx) * scale)
                        y = int((row * law["spacing"] + 0.5) * scale)
                        offset = y * bitmap.stride + x * 4
                        blue, green, red, alpha = pixels[offset:offset + 4]
                        assert [red, green, blue, alpha] == expected, (row, column, dx, [red, green, blue, alpha], expected)
        finally:
            bitmap.close()
    finally:
        page.close()
print(f"PDFium verified {law['rows'] * law['columns']} red cells and white gaps")
