import json
import sys
from pathlib import Path
from subprocess import run
from tempfile import TemporaryDirectory
import csv
import openpyxl
out = Path(__file__).parent/"🗑️generated"
with TemporaryDirectory(dir=out, prefix="fractional-seconds-") as work:
    root = Path(work).resolve()
    wb = openpyxl.Workbook()
    neutral = Path(sys.argv[1])/"🧪️tests/🧫️fixtures/🔢️number-format/extended-display.json"
    cases = [case for case in json.loads(neutral.read_text())["cases"] if case["id"] == 47]
    values = [case["value"] for case in cases]
    for line, value in enumerate(values, 1):
        for index, code in enumerate(("mmss.0", "mm:ss.0", "[m]:ss.0"), 1):
            wb.active.cell(line, index, value).number_format = code
    src = root/"test.xlsx"
    wb.save(src)
    run(["soffice", f"-env:UserInstallation={(root/'profile').as_uri()}", "--headless", "--convert-to", "csv:Text - txt - csv (StarCalc):44,34,76,1,,0,false,true,true", "--outdir", str(root), str(src)], check=True, capture_output=True)
    with (root/"test.csv").open() as exported:
        rows = list(csv.reader(exported))
    assert len(rows) == len(cases)
    for case, row in zip(cases,rows):
        assert row[0].replace(":", "") == case["en"], (case,row)
    print(f"LibreOffice verified {len(rows)} fractional-clock boundary values")
