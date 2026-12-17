"""🧮 Compare sparse calculation fixture values with LibreOffice caches."""
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

from openpyxl import Workbook, load_workbook
from openpyxl.worksheet.formula import ArrayFormula

root = Path(__file__).parent / "🗑️generated" / "paste-calculation"
soffice = shutil.which("soffice")
if not soffice and sys.platform == "darwin":
    soffice = "/Applications/LibreOffice.app/Contents/MacOS/soffice"
if not soffice:
    raise RuntimeError("LibreOffice unavailable")

with tempfile.TemporaryDirectory(prefix="oracle-", dir=root) as temporary:
    directory = Path(temporary).resolve()
    out = directory / "out"
    out.mkdir()
    source = directory / "values.xlsx"
    workbook = Workbook()
    sheet = workbook.active
    for cell, value in {
        "A1": "New value", "B1": '=COUNTIF(A1:A2,"New*")', "C1": "=B1+1",
        "D1": "=SUMPRODUCT(A3:A4,B3:B4)", "A3": 7, "B3": 3, "A4": 10, "B4": 2,
    }.items():
        sheet[cell] = value
    arrays = workbook.create_sheet("Array")
    arrays["A1"], arrays["A2"] = 2, 5
    arrays["B1"] = ArrayFormula("B1:B2", "=A1:A2*3")
    workbook.save(source)
    workbook.close()
    subprocess.run(
        [soffice, "-env:UserInstallation=" + (directory / "profile").as_uri(),
         "--headless", "--convert-to", "xlsx", "--outdir", str(out), str(source)],
        check=True, stdout=subprocess.DEVNULL,
    )
    verified = load_workbook(out / source.name, read_only=True, data_only=True)
    try:
        values = [verified["Sheet"][cell].value for cell in ["B1", "C1", "D1"]]
        values += [verified["Array"][cell].value for cell in ["B1", "B2"]]
    finally:
        verified.close()
    assert values == [1, 2, 41, 6, 15], values
    print(values)
