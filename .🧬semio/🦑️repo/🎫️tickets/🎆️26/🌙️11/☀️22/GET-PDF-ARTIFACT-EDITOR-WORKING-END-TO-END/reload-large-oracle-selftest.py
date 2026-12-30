"""🧪️ Exercise the shared acceptance vectors with both PDF readers and nested XObjects."""
import contextlib
import importlib.util
import io
import json
from pathlib import Path
import random
import sys

import pymupdf

sys.dont_write_bytecode = True
home = Path(__file__).parent
vectors = json.loads((home / "reload-large-oracle-cases.json").read_text())
assert vectors["schema"] == "semio.pdf.reload-large.oracle/v1"
spec = importlib.util.spec_from_file_location("reload_large_oracle", home / "reload-large-oracle.py")
oracle = importlib.util.module_from_spec(spec)
spec.loader.exec_module(oracle)

output = Path(sys.argv[1])
output.mkdir(parents=True, exist_ok=True)
original = random.Random(23).randbytes(64 * 64 * 3)


def fixture(name, *, samples=original, repeat=True, offset=0, markers=tuple(vectors["markers"])):
    """🎨️ Paint the same nested image once or twice with controlled sample or placement changes."""
    with pymupdf.open() as image, pymupdf.open() as document:
        image_page = image.new_page(width=64, height=64)
        pixmap = pymupdf.Pixmap(pymupdf.csRGB, 64, 64, samples, False)
        image_page.insert_image(image_page.rect, pixmap=pixmap)
        page = document.new_page(width=280, height=180)
        page.insert_text((20, 20), "Original")
        page.show_pdf_page(pymupdf.Rect(20, 40, 84, 104), image, 0)
        if repeat:
            page.show_pdf_page(pymupdf.Rect(110 + offset, 40, 174 + offset, 104), image, 0)
        for index, marker in enumerate(markers):
            page.insert_text((20, 130 + index * 20), marker)
        document.save(output / name, deflate=True)


fixture("source.pdf", markers=())
fixture("edited.pdf")
fixture("changed-samples.pdf", samples=bytes([original[0] ^ 1]) + original[1:])
fixture("missing-occurrence.pdf", repeat=False)
fixture("shifted-occurrence.pdf", offset=8)
fixture("missing-edit.pdf", markers=(vectors["markers"][0],))
source = str(output / "source.pdf")
reader = oracle.PdfReader(source, strict=True)
assert sum(oracle.drawn_samples(reader, reader.pages[0]).values()) == 2

for vector in vectors["cases"]:
    saved = str(output / vector["file"])
    for check, key in [
        (lambda: oracle.main(source, saved, *vectors["markers"]), "accepted"),
        (lambda: oracle.verify_pypdf(source, saved, vectors["markers"]), "independent"),
    ]:
        try:
            with contextlib.redirect_stdout(io.StringIO()):
                check()
            actual = True
        except ValueError:
            actual = False
        assert actual == vector[key], (vector["file"], key, actual)
print(f"{len(vectors['cases'])} two-reader cases passed with nested and repeated drawn images")
