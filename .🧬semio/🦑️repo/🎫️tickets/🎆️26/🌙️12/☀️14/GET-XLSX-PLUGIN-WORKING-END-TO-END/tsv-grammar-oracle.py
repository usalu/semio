from csv import Error, reader
from io import BytesIO, StringIO
from pathlib import Path
from subprocess import run
from sys import argv
from openpyxl import Workbook, load_workbook
import json

probe, fixture = argv[1:]
corpus = json.loads(Path(fixture).read_text(encoding="utf-8"))
for case in corpus["cases"]:
    data = case["text"]
    rust = run([probe], input=data, text=True, encoding="utf-8", capture_output=True, check=True).stdout
    try:
        # A spreadsheet represents a blank physical row as one empty field.
        csv = [row or [""] for row in reader(StringIO(data, newline=""), dialect="excel-tab", strict=True)]
    except Error:
        assert rust == f"!{case['error']}\n", (case["name"], rust)
        continue
    parsed = [[bytes.fromhex(value).decode() for value in line.split("\t")] for line in rust.splitlines()]
    assert parsed == csv == case["rows"], (case["name"], parsed, csv)
    if not parsed:
        continue
    book = Workbook()
    sheet = book.active
    for index, row in enumerate(parsed, 1):
        for column, value in enumerate(row, 1):
            sheet.cell(index, column, value)
    archive = BytesIO()
    book.save(archive)
    archive.seek(0)
    restored = load_workbook(archive).active
    for row_index, row in enumerate(csv, 1):
        for column, value in enumerate(row, 1):
            assert (restored.cell(row_index, column).value or "") == value, (case["name"], row_index, column)
limit = corpus["limits"]["cells"]
for count in [limit, limit + 1]:
    data = corpus["limits"]["delimiter"].join([corpus["limits"]["field"]] * count)
    csv = list(reader(StringIO(data), dialect="excel-tab", strict=True))
    assert len(csv[0]) == count
    rust = run([probe], input=data, text=True, encoding="utf-8", capture_output=True, check=True).stdout
    if count <= limit:
        assert len(rust.rstrip("\n").split("\t")) == count
    else:
        assert rust.startswith("!the clipboard holds more than the paste capacity")
print(f"{len(corpus['cases'])} grammar cases and 2 capacity boundaries passed Rust, CSV and workbook checks")
