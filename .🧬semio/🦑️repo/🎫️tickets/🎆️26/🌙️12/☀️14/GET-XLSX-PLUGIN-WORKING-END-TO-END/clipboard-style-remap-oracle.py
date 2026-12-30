"""🧪 Verify destination-local style identifiers with openpyxl."""
from copy import copy
from io import BytesIO
from openpyxl import Workbook, load_workbook
from openpyxl.styles import Font, PatternFill, Border, Side, Color

source = Workbook()
s = source.active["A1"]
s.value = 45292
s.font = Font(name="Example", bold=True, color="FF112233")
s.fill = PatternFill("solid", fgColor="FFABCDEF")
s.border = Border(left=Side(style="thin"))
s.number_format = "yyyy-mm-dd"
target = Workbook()
junk = target.active["A1"]
junk.font = Font(name="Other", italic=True)
junk.fill = PatternFill("solid", fgColor="FF000000")
junk.border = Border(left=Side(style="dashed"))
junk.number_format = "0.0000"
d = target.active["B1"]
d.value = s.value
for component in ("font", "fill", "border", "alignment", "protection"):
    setattr(d, component, copy(getattr(s, component)))
d.number_format = s.number_format
assert (s._style.fontId, s._style.fillId, s._style.borderId, s._style.numFmtId) != (d._style.fontId, d._style.fillId, d._style.borderId, d._style.numFmtId)
assert copy(d.font) == copy(s.font) and copy(d.fill) == copy(s.fill) and copy(d.border) == copy(s.border)
assert d.number_format == s.number_format
source.active["A2"].font = Font(name="Theme Font", color=Color(theme=1))
target.active["B2"].font = copy(source.active["A2"].font)
a, b = BytesIO(), BytesIO()
source.save(a)
target.save(b)
a.seek(0)
b.seek(0)
source_reopened, target_reopened = load_workbook(a), load_workbook(b)
assert source_reopened.loaded_theme == target_reopened.loaded_theme
assert source_reopened.active["A2"].font.color.theme == target_reopened.active["B2"].font.color.theme == 1
assert source_reopened.loaded_theme != source_reopened.loaded_theme.replace(b"Office Theme", b"Other Theme", 1)
print("openpyxl cross-workbook style and theme oracle passed")
