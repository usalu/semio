"""Generate and independently read a neutral two-series cached line workbook."""
from pathlib import Path
from json import loads
from openpyxl import Workbook, load_workbook
from openpyxl.chart import LineChart, Reference
from openpyxl.chart.data_source import NumData, NumVal

root = Path(__file__).resolve().parents[7]
fixtures = root / '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🧪️tests/🧫️fixtures'
spec = loads((fixtures / 'multi-line-chart.json').read_text())
w = Workbook(); s = w.active; s.title = spec['sheet']
for row in zip(*spec['series']): s.append(row)
c = LineChart(grouping='standard'); c.add_data(Reference(s, min_col=1, max_col=2, min_row=1, max_row=3))
for series, values in zip(c.ser, spec['series']):
    series.val.numRef.numCache = NumData(ptCount=len(values), pt=[NumVal(idx=i, v=v) for i, v in enumerate(values)])
s.add_chart(c, 'E3'); target = fixtures / 'multi-line-chart.xlsx'; w.save(target)
loaded = load_workbook(target)[spec['sheet']]._charts[0]
assert loaded.grouping == 'standard' and len(loaded.ser) == len(spec['series'])
assert [[p.v for p in series.val.numRef.numCache.pt] for series in loaded.ser] == spec['series']
assert (loaded.anchor._from.col, loaded.anchor._from.row + 1) == (4, 3)
low = min(0, *(v for values in spec['series'] for v in values))
high = max(0, *(v for values in spec['series'] for v in values))
positions = [[[20 + 280 * i / (len(values)-1), 140 - 120 * (v-low)/(high-low)] for i, v in enumerate(values)] for values in spec['series']]
assert positions == spec['positions']
print('openpyxl verified cached line series and anchor; Python verified shared-scale geometry')
