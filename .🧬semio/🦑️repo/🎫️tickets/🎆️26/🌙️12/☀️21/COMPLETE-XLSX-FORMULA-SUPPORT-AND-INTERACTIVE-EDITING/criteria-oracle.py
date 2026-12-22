"""Evaluate the workbook fixture independently with LibreOffice."""
import json
import math
import os
from pathlib import Path
import subprocess
import sys
from openpyxl import load_workbook
from xlsxwriter import Workbook

source, output = map(Path, sys.argv[1:])
output = output.resolve()
cases = json.loads(source.read_text())["cases"]
target = output / source.with_suffix(".xlsx").name
with Workbook(target, {"tmpdir": str(output), "use_future_functions": True}) as workbook:
    for case in cases:
        for sheet in case["sheets"]:
            worksheet = workbook.add_worksheet(sheet["name"])
            for address, value in sheet["cells"].items():
                if isinstance(value, str) and value.startswith("="):
                    worksheet.write_dynamic_array_formula(f"{address}:{address}", value)
                else:
                    worksheet.write(address, value)
calculated = output / "criteria-lo"
calculated.mkdir(exist_ok=True)
result = calculated / target.name
result.unlink(missing_ok=True)
profile = (output / "lo-profile-criteria").as_uri()
subprocess.run(["soffice","--headless",f"-env:UserInstallation={profile}","--convert-to","xlsx","--outdir",str(calculated),str(target)], check=True, capture_output=True, timeout=30, env={**os.environ,"TMPDIR":str(output)})
book = load_workbook(result, data_only=True)
passed = count = 0
for case in cases:
    for key, wanted in case["expected"].items():
        sheet, address = key.rsplit("!",1)
        actual = book[sheet][address].value
        if isinstance(wanted, dict):
            wanted = wanted["error"]
        count += 1
        if actual == wanted or all(isinstance(value, (int,float)) for value in (actual,wanted)) and math.isclose(actual,wanted,rel_tol=1e-12,abs_tol=1e-12):
            passed += 1
        else:
            formula=next(entry["cells"][address] for entry in case["sheets"] if entry["name"]==sheet)
            print(formula, actual, wanted)
print(f"Verified {passed}/{count} independent LibreOffice results")
if passed != count:
    raise SystemExit(1)
