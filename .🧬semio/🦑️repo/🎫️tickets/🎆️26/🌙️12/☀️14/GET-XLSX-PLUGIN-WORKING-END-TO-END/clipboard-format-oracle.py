"""🧪 Compare independent spreadsheet style copies against the language-neutral cases."""
import copy
import datetime
import json
from pathlib import Path
from openpyxl import Workbook
from openpyxl.styles import Border, Font, PatternFill, Side

cases = json.loads(Path(__file__).with_name("clipboard-format-cases.json").read_text())
source = Workbook()
sheet = source.active
date = cases["source"]["date"]
sheet["A1"] = date["value"]
sheet["A1"].number_format = date["numberFormat"]
styled = cases["source"]["styled"]
sheet["B1"] = styled["value"]
sheet["B1"].font = Font(bold=styled["font"]["bold"], color=styled["font"]["color"])
sheet["B1"].fill = PatternFill("solid", fgColor=styled["fill"])
sheet["B1"].border = Border(left=Side(style=styled["border"]))
sheet["C1"].number_format = cases["source"]["blank"]["numberFormat"]
sheet["D1"] = cases["source"]["plain"]["value"]
destination = Workbook()
target = destination.active
target["D1"].number_format = "0.00"
for index in range(1, 5):
    target.cell(1, index).value = sheet.cell(1, index).value
    for component in ("font", "fill", "border", "alignment", "protection"):
        setattr(target.cell(1, index), component, copy.copy(getattr(sheet.cell(1, index), component)))
    target.cell(1, index).number_format = sheet.cell(1, index).number_format
expected = cases["expected"]
assert target["A1"].number_format == expected["date"]["numberFormat"]
assert (datetime.datetime(1899, 12, 30) + datetime.timedelta(days=target["A1"].value)).date().isoformat() == expected["date"]["value"]
assert target["B1"].font.bold == expected["styled"]["bold"]
assert target["B1"].font.color.rgb == expected["styled"]["fontColor"]
assert target["B1"].fill.fgColor.rgb == expected["styled"]["fill"]
assert target["B1"].border.left.style == expected["styled"]["border"]
assert target["C1"].value is None and target["C1"].number_format == expected["blank"]["numberFormat"]
assert target["D1"].value == expected["plain"]["value"] and target["D1"].number_format == expected["plain"]["numberFormat"]
print("openpyxl style-copy oracle: 4 cases passed")
