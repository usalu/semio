"""Round-trip workbook-shaped neutral fixtures through LibreOffice caches."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys

from openpyxl import load_workbook
from xlsxwriter import Workbook

source, output = map(Path, sys.argv[1:])
output = output.resolve()
cases = json.loads(source.read_text())["cases"]
verify = output / "workbook-oracle-calculated"
verify.mkdir(exist_ok=True)
for case in cases:
    book_path = output / f"{case['id']}.xlsx"
    calculated = verify / book_path.name
    calculated.unlink(missing_ok=True)
    with Workbook(book_path, {"tmpdir":str(output),"use_future_functions":True}) as book:
        worksheets = {data["name"]: book.add_worksheet(data["name"]) for data in case["sheets"]}
        for data in case["sheets"]:
            sheet = worksheets[data["name"]]
            for address,value in data["cells"].items():
                if isinstance(value,str) and value.startswith("="):
                    sheet.write_dynamic_array_formula(f"{address}:{address}",value)
                else:
                    sheet.write(address,value)
    proc=subprocess.run([shutil.which("soffice"),"--headless",f"-env:UserInstallation={(output/'lo-profile').as_uri()}",
                        "--convert-to","xlsx","--outdir",str(verify),str(book_path)],cwd=output,
                        env={**os.environ,"TMPDIR":str(output)},check=True,timeout=30,capture_output=True,text=True)
    if not calculated.exists(): raise RuntimeError(proc.stdout + proc.stderr)
    book=load_workbook(calculated,read_only=True,data_only=True)
    failures=[]
    for position,value in case["expected"].items():
        sheet,cell=position.split("!")
        actual=book[sheet][cell].value
        if isinstance(value,dict): value=value["error"]
        if actual!=value: failures.append((position,actual,value))
    book.close()
    print(case["id"], f"{len(case['expected'])-len(failures)}/{len(case['expected'])}")
    for failure in failures: print(failure)
