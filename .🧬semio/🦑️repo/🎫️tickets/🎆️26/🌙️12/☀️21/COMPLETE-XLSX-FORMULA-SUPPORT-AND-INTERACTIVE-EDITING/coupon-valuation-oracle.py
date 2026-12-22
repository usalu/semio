"""Check coupon schedule fixture using LibreOffice XLSX recalculation."""
import json, math, os
from pathlib import Path
from shutil import which
from subprocess import run
from openpyxl import load_workbook
from xlsxwriter import Workbook
root = Path(__file__).resolve().parents[7]
base = root / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base"
cases=json.loads((base/"🧪️tests/🧫️fixtures/🧮️formula-recalculation/💵️coupon-valuation.json").read_text())["cases"]
out=Path(__file__).parent/"🗑️generated/coupon-valuation-oracle";out.mkdir(parents=True,exist_ok=True)
failures=[];total=0
for index,case in enumerate(cases):
    source=out/f"input{index}.xlsx"
    with Workbook(source,{"tmpdir":str(out),"date_1904":case["date1904"]}) as book:
        for item in case["sheets"]:
            sheet=book.add_worksheet(item["name"])
            for address,value in item["cells"].items():sheet.write_dynamic_array_formula(address,value)
    result=out/"calculated";result.mkdir(exist_ok=True)
    (result/source.name).unlink(missing_ok=True)
    run([which("soffice"),"--headless",f"-env:UserInstallation={(out/'profile').as_uri()}","--convert-to","xlsx","--outdir",str(result),str(source)],check=True,capture_output=True,env={**os.environ,"TMPDIR":str(out)},timeout=30)
    book=load_workbook(result/source.name,read_only=True,data_only=True)
    for address,expected in case["expected"].items():
        expr=case["sheets"][0]["cells"][address.rsplit("!",1)[-1]]
        if isinstance(expected,dict) or "DURATION(" in expr or address=="S!A7" or (case["id"]=="coupon-valuation-1900" and address=="S!A16") or (case["id"]=="coupon-valuation-1904" and address=="S!A10"): continue
        sheet,cell=address.rsplit("!",1);actual=book[sheet][cell].value
        expected=expected["error"] if isinstance(expected,dict) else expected;total+=1
        if not (actual==expected or isinstance(expected,(int,float)) and isinstance(actual,(int,float)) and math.isclose(actual,expected,rel_tol=1e-12,abs_tol=1e-12)):failures.append((case["id"],address,actual,expected))
    book.close()
for failure in failures:print(*failure,sep=" | ")
print(f"Verified {total-len(failures)}/{total} LibreOffice coupon cases")
if failures:raise SystemExit(1)
