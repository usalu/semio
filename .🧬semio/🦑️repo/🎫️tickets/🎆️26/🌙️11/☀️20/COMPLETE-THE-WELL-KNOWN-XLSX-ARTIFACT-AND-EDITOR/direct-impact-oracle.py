"""🎯 Checks supported direct inverse references independently with openpyxl."""
import json
from pathlib import Path
from openpyxl import Workbook
from openpyxl.formula.tokenizer import Tokenizer
from openpyxl.worksheet.cell_range import CellRange
fixture=Path(__file__).parent / "🗑️generated" / "range-hit-candidate" / "direct-impact-law.json"
for case in json.loads(fixture.read_text())["cases"]:
    tokens=Tokenizer("="+case["formula"]).items
    if case["range"] is None:
        assert case["expected"]=="general"
        continue
    assert len(tokens)==1 and tokens[0].subtype=="RANGE"
    area=CellRange(tokens[0].value)
    part,row,col=case["changed"]
    hit=part==case["part"] and area.min_row<=row<=area.max_row and area.min_col<=col+1<=area.max_col
    assert ("invalidated" if hit else "unaffected")==case["expected"]
    if "computed" in case:
        book=Workbook();sheet=book.active;sheet.cell(row=row,column=col+1,value=case["numericInput"])
        assert area.min_row==area.max_row==row and area.min_col==area.max_col==col+1
        assert sheet.cell(row=area.min_row,column=area.min_col).value==case["computed"]
print("openpyxl direct dependency cases: 6")
