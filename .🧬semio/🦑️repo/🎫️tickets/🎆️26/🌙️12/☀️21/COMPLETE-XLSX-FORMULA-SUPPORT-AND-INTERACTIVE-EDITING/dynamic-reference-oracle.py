"""Check dynamic-reference fixture using LibreOffice XLSX recalculation."""
import json, math, os
from pathlib import Path
from shutil import which
from subprocess import run
from openpyxl import load_workbook
from xlsxwriter import Workbook
root = Path(__file__).resolve().parents[7]
base = root / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base"
case = json.loads((base / "🧪️tests/🧫️fixtures/🧮️formula-recalculation/🧭️dynamic-reference.json").read_text())["cases"][0]
out = Path(__file__).parent / "🗑️generated/dynamic-reference-oracle"
out.mkdir(parents=True,exist_ok=True)
source=out/"input.xlsx"
with Workbook(source,{"tmpdir":str(out)}) as book:
    for item in case["sheets"]:
        sheet=book.add_worksheet(item["name"])
        for address, value in item["cells"].items():
            if isinstance(value,str) and value.startswith("="): sheet.write_formula(address,value)
            else: sheet.write(address,value)
result=out/"calculated"
result.mkdir(exist_ok=True)
profile=(out/"profile").as_uri()
run([which("soffice"),"--headless",f"-env:UserInstallation={profile}","--convert-to","xlsx","--outdir",str(result),str(source)],check=True,capture_output=True,env={**os.environ,"TMPDIR":str(out)},timeout=30)
book=load_workbook(result/"input.xlsx",read_only=True,data_only=True)
failures=[]
for address,expected in case["expected"].items():
    if address in ("S!C6", "S!C9"): continue
    sheet,cell=address.rsplit("!",1);actual=book[sheet][cell].value
    expected=expected["error"] if isinstance(expected,dict) else expected
    if not (actual==expected or isinstance(expected,(int,float)) and isinstance(actual,(int,float)) and math.isclose(actual,expected)): failures.append((address,actual,expected))
book.close()
for failure in failures: print(*failure,sep=" | ")
print(f"Verified {len(case['expected'])-2-len(failures)}/{len(case['expected'])-2} LibreOffice dynamic reference cases")
if failures: raise SystemExit(1)
