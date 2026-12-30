"""Round-trip a neutral cached line chart through openpyxl."""
from fractions import Fraction
from io import BytesIO
from json import loads
from pathlib import Path
from sys import argv

from openpyxl import Workbook, load_workbook
from openpyxl.chart import LineChart, Reference
from openpyxl.chart.data_source import NumData, NumVal
from openpyxl.utils import get_column_letter

fixture = loads(Path(argv[1]).read_text(encoding="utf-8"))
spec = fixture["chart"]
workbook = Workbook()
sheet = workbook.active
sheet.title = fixture["sheet"]
for number in spec["values"]:
    sheet.append([number])
chart = LineChart(grouping=spec["grouping"])
chart.add_data(Reference(sheet, min_col=1, min_row=1, max_row=len(spec["values"])))
chart.ser[0].val.numRef.numCache = NumData(
    ptCount=len(spec["values"]),
    pt=[NumVal(idx=index, v=value) for index, value in enumerate(spec["values"])],
)
expected_anchor = fixture["anchor"]
sheet.add_chart(chart, get_column_letter(expected_anchor["column"] + 1) + str(expected_anchor["row"]))
package = BytesIO()
workbook.save(package)
loaded = load_workbook(package)[fixture["sheet"]]._charts[0]
assert isinstance(loaded, LineChart) and loaded.grouping == spec["grouping"], loaded
assert len(loaded.ser) == 1
cache = loaded.ser[0].val.numRef.numCache
values = [point.v for point in sorted(cache.pt, key=lambda point: point.idx)]
assert values == spec["values"] and cache.ptCount == len(values)
anchor = loaded.anchor._from
assert {"row": anchor.row + 1, "column": anchor.col} == expected_anchor
bottom, top = min(0, *values), max(0, *values)
extent = top - bottom or 1
positions = [
    (
        20 + 280 * Fraction(index, len(values) - 1),
        140 - 120 * Fraction(str(value - bottom)) / Fraction(str(extent)),
    )
    for index, value in enumerate(values)
]
assert [[float(x), float(y)] for x, y in positions] == spec["positions"]
print(f"openpyxl verified cached {loaded.grouping} line chart and {len(values)} points")
