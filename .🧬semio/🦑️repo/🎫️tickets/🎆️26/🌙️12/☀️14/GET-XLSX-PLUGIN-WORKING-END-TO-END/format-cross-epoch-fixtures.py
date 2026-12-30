"""Author and independently check the browser cross-epoch workbook pair."""
from datetime import datetime, time
from pathlib import Path
from sys import argv
from openpyxl import Workbook, load_workbook
from openpyxl.utils.datetime import WINDOWS_EPOCH, MAC_EPOCH

out = Path(argv[1])
out.mkdir(parents=True, exist_ok=True)
for filename, epoch, sheet, values in (("source.xlsx", WINDOWS_EPOCH, "Data", (45292.5, 123.5, 0.75)), ("target.xlsx", MAC_EPOCH, "Target", (1, 7, 0.25))):
    book = Workbook()
    book.epoch = epoch
    book.active.title = sheet
    for index, value in enumerate(values, 1):
        book.active.cell(1, index, value)
    book.active["A1"].number_format = "mm-dd-yy"
    book.active["C1"].number_format = "h:mm:ss"
    path = out / filename
    book.save(path)
    loaded = load_workbook(path)
    assert loaded.epoch == epoch
    assert loaded.active["A1"].number_format == "mm-dd-yy"
    assert loaded.active["B1"].value == values[1]
    assert loaded.active["C1"].value == (time(18, 0) if filename == "source.xlsx" else time(6, 0))
    if filename == "source.xlsx":
        assert loaded.active["A1"].value == datetime(2024, 1, 1, 12)
print("openpyxl authored and verified distinct-epoch fixture workbooks")
