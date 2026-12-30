import csv
import subprocess
import tempfile
from pathlib import Path
import openpyxl

out = Path(__file__).parent / "🗑️generated"
out.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=out, prefix="formula-edge-") as temp:
    root = Path(temp).resolve()
    source = root / "in"
    source.mkdir()
    book = openpyxl.Workbook()
    sheet = book.active
    for cell, value in {"A1":1,"A2":2,"A3":3,"B1":"first","B3":"last","C1":1,"C2":"#DIV/0!","C3":1,"D1":"first","D2":"error","D3":"last"}.items():
        sheet[cell] = value
    cases = {
        "F1":"=ROUND(1.7E308,-308)",
        "F2":"=ROUND(9.9E307,-308)",
        "F3":"=ROUND(1E307,-308)",
        "F4":"=VLOOKUP(2,A1:B3,2,FALSE)",
        "F5":"=MATCH(1,C1:C3,0)",
        "F6":"=_xlfn.XLOOKUP(1,C1:C3,D1:D3,\"missing\",0,-1)",
        "F7":"=INDEX(B1:B3,2)",
        "F8":"=MATCH(0,A4:A6,0)",
    }
    for row, number in enumerate(("1.7E308", "-1.7E308", "8E307", "-8E307", "1.49E308", "-1.49E308"), 1):
        for column, function in enumerate(("ROUND", "ROUNDUP", "ROUNDDOWN"), 7):
            cases[f"{openpyxl.utils.get_column_letter(column)}{row}"] = f"={function}({number},-308)"
    cases["J1"] = "=ROUND(1E308,308)"
    for cell, formula in cases.items(): sheet[cell]=formula
    src=source/"test.xlsx"
    book.save(src)
    subprocess.run(["soffice", "--headless", f"-env:UserInstallation={(root / "profile").as_uri()}", "--convert-to", "xlsx:Calc MS Excel 2007 XML", "--outdir", str(root), str(src)], check=True, capture_output=True, timeout=30)
    result=openpyxl.load_workbook(root/"test.xlsx", data_only=True).active
    for cell, formula in cases.items():
        value=result[cell]
        print(f"{formula} => {value.value!r} ({value.data_type})")
