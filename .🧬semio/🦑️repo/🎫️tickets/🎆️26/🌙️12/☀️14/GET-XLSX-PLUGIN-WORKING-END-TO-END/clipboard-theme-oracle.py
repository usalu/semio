"""🧪 Cross-check neutral source-theme cases and explicit output with openpyxl."""
import json
import math
from io import BytesIO
from pathlib import Path
from xml.etree import ElementTree as ET
from openpyxl import Workbook, load_workbook
from openpyxl.styles import Font, Color, PatternFill, Border, Side

fixture = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🎨️style-translation/🧪️tests/theme-cases.json"
cases = json.loads(Path(fixture).read_text())
s = "{http://schemas.openxmlformats.org/spreadsheetml/2006/main}"
a = "{http://schemas.openxmlformats.org/drawingml/2006/main}"
names = ["lt1", "dk1", "lt2", "dk2", "accent1", "accent2", "accent3", "accent4", "accent5", "accent6", "hlink", "folHlink"]
for case in cases:
    styles = ET.fromstring(case["styles"])
    theme = ET.fromstring(case["theme"])
    font = styles.find(f"{s}fonts/{s}font")
    kind = case.get("kind", "font")
    color = {"font": f"{s}fonts/{s}font/{s}color", "fill": f"{s}fills/{s}fill/{s}patternFill/{s}fgColor", "border": f"{s}borders/{s}border/{s}left/{s}color"}[kind]
    color = styles.find(color)
    scheme = font.find(f"{s}scheme")
    minor = theme.find(f"{a}themeElements/{a}fontScheme/{a}minorFont")
    color_slot = theme.find(f"{a}themeElements/{a}clrScheme/{a}{names[int(color.get('theme'))]}")
    value = list(color_slot)[0]
    tint = float(color.get("tint", "0"))
    supported = value.tag == f"{a}srgbClr" and math.isfinite(tint) and -1 <= tint <= 1 and not list(value) and (scheme is None or not minor.findall(f"{a}font"))
    assert supported == case["accepted"], case["id"]
    if not supported:
        continue
    rgb = "FF" + value.get("val").upper()
    name = minor.find(f"{a}latin").get("typeface") if scheme is not None else None
    assert rgb == case["rgb"] and (name is None or name == case["font"]), case["id"]
    workbook = Workbook()
    cell = workbook.active["A1"]
    if kind == "font":
        cell.font = Font(name=name, color=Color(rgb=rgb, tint=tint))
    elif kind == "fill":
        cell.fill = PatternFill("solid", fgColor=Color(rgb=rgb, tint=tint))
    else:
        cell.border = Border(left=Side(style="thin", color=Color(rgb=rgb, tint=tint)))
    data = BytesIO()
    workbook.save(data)
    data.seek(0)
    actual = load_workbook(data).active["A1"]
    actual_rgb = actual.font.color.rgb if kind == "font" else actual.fill.fgColor.rgb if kind == "fill" else actual.border.left.color.rgb
    assert actual_rgb == rgb, case["id"]
    actual_color = actual.font.color if kind == "font" else actual.fill.fgColor if kind == "fill" else actual.border.left.color
    assert actual_color.tint == tint, case["id"]
    if name is not None:
        assert actual.font.name == name, case["id"]
print("openpyxl explicit theme-facet oracle passed")
