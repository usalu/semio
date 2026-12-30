"""🔬️ Independent two-reader positive and adversarial checks for repeat-restore-oracle."""
import contextlib
import importlib.util
import io
from pathlib import Path
import random
import sys
import pymupdf

output = Path(sys.argv[1])
output.mkdir(parents=True, exist_ok=True)
spec = importlib.util.spec_from_file_location("repeat_restore_oracle", Path(__file__).parent / "repeat-restore-oracle.py")
oracle = importlib.util.module_from_spec(spec)
spec.loader.exec_module(oracle)
source, first, second, corrupt = [output / name for name in ("source.pdf", "first.pdf", "second.pdf", "corrupt.pdf")]
rng = random.Random(23)
with pymupdf.open() as document:
    page = document.new_page(width=200, height=200)
    page.insert_text((20, 30), "Original", fontsize=12)
    pixels = pymupdf.Pixmap(pymupdf.csRGB, 64, 64, rng.randbytes(64 * 64 * 3), False)
    page.insert_image(pymupdf.Rect(20, 50, 148, 178), pixmap=pixels)
    document.save(source)
    page.insert_text((20, 190), "Edit one Edit two", fontsize=8)
    document.save(first)
    document.save(second)
    xref = page.get_images(full=True)[0][0]
    samples = bytearray(document.xref_stream(xref))
    samples[0] ^= 1
    document.update_stream(xref, bytes(samples))
    document.save(corrupt)
with contextlib.redirect_stdout(io.StringIO()):
    oracle.main(str(source), str(first), str(second), "Edit one", "Edit two")
before = oracle.inspect(source)
after = oracle.inspect(corrupt)
assert before[0][0]["images"] != after[0][0]["images"]
assert before[1][0]["images"] != after[1][0]["images"]
for files, markers in [((first, corrupt), ("Edit one", "Edit two")), ((first, second), ("Missing edit",))]:
    try:
        with contextlib.redirect_stdout(io.StringIO()):
            oracle.main(str(source), *(str(path) for path in files), *markers)
    except ValueError:
        pass
    else:
        raise AssertionError("oracle accepted corrupt images or a missing marker")
print("two-reader positive, altered-image and missing-marker checks passed")
