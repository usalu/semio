"""Check XLSX 3-D cache witnesses with an independent spreadsheet engine."""
from pathlib import Path
import json
import shutil
import subprocess
import sys

repo = Path.cwd()
packages = next((repo / ".venv").glob("lib/python*/site-packages"), repo / ".venv/Lib/site-packages")
sys.path.insert(0, str(packages))
from openpyxl import Workbook, load_workbook
from openpyxl.workbook.defined_name import DefinedName

workdir = Path(__file__).parent / "🗑️generated" / "xlsx-defined-ranges-oracle"
source = workdir / "input"
output = workdir / "output"
source.mkdir(parents=True, exist_ok=True)
output.mkdir(exist_ok=True)
engine = shutil.which("soffice")
if engine is None:
    raise RuntimeError("The LibreOffice spreadsheet oracle is unavailable")
fixture = repo / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🧮️formula-recalculation/🏷️defined-ranges.json"
for case in json.loads(fixture.read_text(encoding="utf-8"))["cases"]:
    if "--edited" in sys.argv:
        case["sheets"][0]["cells"]["A1"] = 4
        case["expected"].update({"Summary!A1": 7, "Summary!A3": 7, "Summary!A7": 4, "Summary!A8": 7})
    book = Workbook()
    book.remove(book.active)
    for row in case["sheets"]:
        sheet = book.create_sheet(row["name"])
        for cell, value in row["cells"].items():
            sheet[cell] = value
    for name in case["names"]:
        local = name.get("local_sheet")
        definition = DefinedName(name=name["name"], attr_text=name["expression"], localSheetId=local)
        if local is None:
            book.defined_names.add(definition)
        else:
            book.worksheets[local].defined_names.add(definition)
    input_book = source / (case["id"] + ".xlsx")
    book.save(input_book)
    subprocess.run(
        [engine, "-env:UserInstallation=" + (workdir / "profile").as_uri(),
         "--headless", "--convert-to", "xlsx:Calc MS Excel 2007 XML",
         "--outdir", str(output), str(input_book)],
        check=True, timeout=60, capture_output=True, text=True,
    )
    with (output / input_book.name).open("rb") as stream:
        results = load_workbook(stream, data_only=True)
        discrepancies = []
        for reference, expected in case["expected"].items():
            sheet, cell = reference.rsplit("!", 1)
            value = results[sheet][cell].value
            print(f"{reference} {book[sheet][cell].value} {value!r} expected {expected}")
            if type(value) not in (int, float) or abs(value - expected) > 1e-12:
                discrepancies.append(reference)
        results.close()
        if discrepancies:
            raise AssertionError(f"Different third-party results at {', '.join(discrepancies)}")
