"""🧪 Regression for isolated page renders and exact incremental preservation."""
import subprocess
import sys
import tempfile
from pathlib import Path

import pymupdf

root = Path(__file__).parent
generated = root / "🗑️generated"
generated.mkdir(exist_ok=True)
oracle = root / "real-world-oracle.py"

def check(original, saved, title, marker):
    return subprocess.run([sys.executable, str(oracle), str(original), str(saved), title, marker], capture_output=True, text=True)

with tempfile.TemporaryDirectory(dir=generated) as directory:
    directory = Path(directory)
    original, saved = directory / "original.pdf", directory / "saved.pdf"
    doc = pymupdf.open()
    for number in range(2):
        page = doc.new_page()
        page.insert_text((72, 72), f"Page {number + 1} original")
    doc.save(original)
    doc.close()
    saved.write_bytes(original.read_bytes())
    doc = pymupdf.open(saved)
    doc[0].insert_text((72, 120), "Hello")
    doc.set_metadata({**doc.metadata, "title": "Thesis Retitled"})
    doc.saveIncr()
    doc.close()
    result = check(original, saved, "Thesis Retitled", "Hello")
    assert result.returncode == 0 and "17 of 17 checks OK" in result.stdout, result.stdout + result.stderr
    doc = pymupdf.open(saved)
    doc[1].insert_text((72, 120), "Unwanted change")
    doc.saveIncr()
    doc.close()
    result = check(original, saved, "Thesis Retitled", "Hello")
    assert result.returncode != 0 and "page 2 rendered pixels" in result.stdout, result.stdout + result.stderr

if len(sys.argv) > 1:
    assert len(sys.argv) == 5, "expected original.pdf saved.pdf title marker"
    result = check(*sys.argv[1:])
    assert result.returncode == 0, result.stdout + result.stderr
    print(result.stdout.strip())
print("isolated raster oracle regression passed")
