"""🧾 Checks a numeric key promotion law and its independent workbook values."""
import io
import json
from pathlib import Path
from openpyxl import Workbook, load_workbook
fixture=Path(__file__).parent / "🗑️generated" / "range-hit-candidate" / "accepted-numeric-law.json"
for case in json.loads(fixture.read_text())["cases"]:
    facts=case["facts"]
    acceptable=not facts["cancelled"] and all(value for name,value in facts.items() if name!="cancelled")
    assert acceptable==case["promote"],case["id"]
book=Workbook();sheet=book.active;sheet["B2"]=1;sheet["B2"]=2
buf=io.BytesIO();book.save(buf);buf.seek(0)
assert load_workbook(buf).active["B2"].value==2
print("numeric promotion model cases: 12; openpyxl preview value: 2")
