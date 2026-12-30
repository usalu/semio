from datetime import datetime, timedelta
from pathlib import Path
import csv
import subprocess
import tempfile
import openpyxl

ticket = Path(__file__).parent.resolve()
values = [45292.9993, 45292.99965, 45292.99999, 45292.99999884259, 45293.000001, 0.999, 0.0208333333333333, 0.7503472222222223]
masks = ["h:mm", "h:mm:ss", "mm-dd-yy", "m/d/yy h:mm", "mm:ss", "[h]:mm:ss"]
with tempfile.TemporaryDirectory(dir=ticket/"🗑️generated", prefix="midnight-") as work:
    root = Path(work)
    workbook = openpyxl.Workbook()
    for row, value in enumerate(values, 1):
        for col, code in enumerate(masks, 1):
            workbook.active.cell(row, col, value).number_format = code
    src = root/"boundaries.xlsx"
    workbook.save(src)
    shell = subprocess.run(["soffice", f"-env:UserInstallation={(root/'profile').as_uri()}", "--headless", "--convert-to", "csv:Text - txt - csv (StarCalc):44,34,76,1,,0,false,true,true", "--outdir", str(root), str(src)], check=True, text=True, capture_output=True)
    for value, row in zip(values, csv.reader((root/"boundaries.csv").open())):
        exact = datetime(2024, 1, 1) + timedelta(days=value-45292)
        print(exact.isoformat(), row)
