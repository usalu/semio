"""Generate and independently read a neutral cached clustered-column workbook."""
from pathlib import Path
from json import loads
from openpyxl import Workbook, load_workbook
from openpyxl.chart import BarChart, Reference
from openpyxl.chart.data_source import NumData, NumVal

root = Path(__file__).resolve().parents[7]
fixtures = root / '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🧪️tests/🧫️fixtures'
spec = loads((fixtures / 'multi-column-chart.json').read_text())
w = Workbook(); s = w.active; s.title = spec['sheet']
for row in zip(*spec['series']): s.append(row)
c = BarChart(type='col', grouping='clustered'); c.add_data(Reference(s, min_col=1, max_col=2, min_row=1, max_row=3))
for series, values in zip(c.ser, spec['series']):
    series.val.numRef.numCache = NumData(ptCount=len(values), pt=[NumVal(idx=i, v=v) for i, v in enumerate(values)])
s.add_chart(c, 'E3'); target = fixtures / 'multi-column-chart.xlsx'; w.save(target)
loaded = load_workbook(target)[spec['sheet']]._charts[0]
assert loaded.type == 'col' and loaded.grouping == 'clustered' and len(loaded.ser) == len(spec['series'])
assert [[p.v for p in series.val.numRef.numCache.pt] for series in loaded.ser] == spec['series']
assert (loaded.anchor._from.col, loaded.anchor._from.row + 1) == (4, 3)
assert loaded.gapWidth == 150 and loaded.overlap is None
values = spec['series']; low = min(0, *(v for row in values for v in row)); high = max(0, *(v for row in values for v in row))
step = 280 / len(values[0]); width = step / (len(values) + 1.5); baseline = 140 - 120 * (0-low) / (high-low)
for i, row in enumerate(values):
    for j, value in enumerate(row):
        y = 140 - 120 * (value-low) / (high-low)
        rectangle = [20 + step*j + (step-width*len(values))/2 + width*i, min(y, baseline), width, abs(y-baseline)]
        assert all(abs(actual - expected) < .00051 for actual, expected in zip(rectangle, spec['rectangles'][i][j]))
print('openpyxl verified clustered column caches, anchor, gap and shared-baseline geometry')
