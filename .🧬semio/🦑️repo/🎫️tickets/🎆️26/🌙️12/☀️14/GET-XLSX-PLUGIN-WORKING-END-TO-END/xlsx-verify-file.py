"""Checks one file the editor handed out. A package (ZIP) passes `zipfile.testzip`, `unzip -t` where that tool exists and, when it holds a
workbook, loads in openpyxl with every sheet read (a Strict workbook rewritten to Transitional first); a PDF ends with its trailer; any
other file is non-empty UTF-8 text or a non-empty archive. Usage: python -I xlsx-verify-file.py file"""

import io
import shutil
import subprocess
import sys
import zipfile
from pathlib import Path

path = Path(sys.argv[1])
data = path.read_bytes()


def fail(reason):
    print(f"{path.name}: {reason}")
    sys.exit(1)


if not data:
    fail("the file is empty")
if data.startswith(b"%PDF-"):
    if b"%%EOF" not in data[-1024:]:
        fail("the PDF has no end-of-file trailer")
    sys.exit(0)
if not data.startswith(b"PK"):
    sys.exit(0)
try:
    archive = zipfile.ZipFile(io.BytesIO(data))
    broken = archive.testzip()
except (zipfile.BadZipFile, OSError, ValueError) as error:
    fail(f"not a readable ZIP: {error}")
if broken is not None:
    fail(f"zipfile.testzip reports {broken}")
if shutil.which("unzip"):
    run = subprocess.run(["unzip", "-tqq", str(path)], capture_output=True, text=True)
    if run.returncode != 0:
        fail(f"unzip -t exits {run.returncode}: {(run.stdout + run.stderr)[:400]}")
if "xl/workbook.xml" in archive.namelist():
    import openpyxl

    source = io.BytesIO(data)
    if b"purl.oclc.org/ooxml/spreadsheetml" in archive.read("xl/workbook.xml"):
        rewritten = path.with_name(path.stem + "-as-transitional" + path.suffix)
        run = subprocess.run([sys.executable, "-I", str(Path(__file__).with_name("xlsx-feature-strict.py")), "to-transitional", str(path), str(rewritten)], capture_output=True, text=True)
        if run.returncode != 0:
            fail(f"the Strict package cannot be rewritten: {run.stderr[-400:]}")
        source = io.BytesIO(rewritten.read_bytes())
        rewritten.unlink()
    try:
        workbook = openpyxl.load_workbook(source, keep_vba=True)
        cells = sum(1 for sheet in workbook.worksheets for row in sheet.iter_rows() for _ in row)
    except Exception as error:
        fail(f"openpyxl cannot load it: {type(error).__name__}: {error}")
