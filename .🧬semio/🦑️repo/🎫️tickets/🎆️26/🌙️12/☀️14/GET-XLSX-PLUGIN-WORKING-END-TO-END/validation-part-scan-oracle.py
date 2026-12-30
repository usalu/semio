import io
import json
import warnings
import zipfile
from pathlib import Path
from openpyxl import Workbook, load_workbook

cases = json.loads(Path(__file__).with_name("validation-part-scan-cases.json").read_text())["cases"]
for case in cases:
    positions = [i for i, path in enumerate(case["paths"]) if path == case["target"]]
    assert (positions[0] if positions else None) == case["first"], case["id"]
    assert (len(positions) > 1) == case["duplicate"], case["id"]

book = Workbook()
book.active["A1"] = "original"
archive = io.BytesIO()
book.save(archive)
with zipfile.ZipFile(archive, "a") as package:
    path = "xl/worksheets/sheet1.xml"
    original = package.read(path)
    replacement = original.replace(b"original", b"changed")
    assert replacement != original
    with warnings.catch_warnings():
        warnings.simplefilter("ignore", UserWarning)
        package.writestr(path, replacement)
    assert package.namelist().count(path) == 2
archive.seek(0)
assert load_workbook(archive).active["A1"].value == "changed"
print(f"{len(cases)} exact-path cases pass; openpyxl accepted an archive with a duplicate worksheet entry")
