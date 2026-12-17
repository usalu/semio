"""🧮 Checks the staged cache author law and independent formula identity."""
import io
import json
from pathlib import Path
from openpyxl import Workbook, load_workbook
fixture=Path(__file__).parent / "🗑️generated" / "range-hit-candidate" / "cache-author-law.json"
law=json.loads(fixture.read_text())
for case in law["cases"]:
    f=case["facts"]
    good=all(f[k] for k in ("impact","same_working_read","address_valid","address_equal","ordinary","sole_formula_child")) and f["original_formula"]==f["working_formula"]==f["owned_formula"] and f["computed"]==f["owned_cache"]
    result="pending" if f["cancelled"] else "set-cell" if good else "general"
    assert result==case["result"],case["id"]
assert law["ordering"]==["authored","array-caches","scalar-caches","calculation"]
book=Workbook();sheet=book.active;sheet["A1"]=2;sheet["B1"]="=A1";out=io.BytesIO();book.save(out);out.seek(0)
read=load_workbook(out,data_only=False).active
assert read["B1"].value=="=A1" and read["A1"].value==2
print("cache author model cases:",len(law["cases"]),"; openpyxl formula and value preserved")
