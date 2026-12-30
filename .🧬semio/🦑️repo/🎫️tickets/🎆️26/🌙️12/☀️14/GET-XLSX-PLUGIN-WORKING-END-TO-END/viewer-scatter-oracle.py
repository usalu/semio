from pathlib import Path
import json
from openpyxl import Workbook, load_workbook
from openpyxl.chart import ScatterChart, Reference, Series
from openpyxl.chart.data_source import NumData, NumVal

base = Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🧪️tests/🧫️fixtures')
fixture = json.loads((base / 'scatter-chart.json').read_text())
target = base / 'scatter-chart.xlsx'
if not target.exists():
    workbook = Workbook()
    sheet = workbook.active
    sheet.title = fixture['sheet']
    for x, y in zip(fixture['chart']['xValues'], fixture['chart']['values']):
        sheet.append([x, y])
    chart = ScatterChart(scatterStyle='marker')
    chart.title = fixture['unsafeTitle']
    series = Series(Reference(sheet, min_col=2, min_row=1, max_row=len(fixture['chart']['values'])), Reference(sheet, min_col=1, min_row=1, max_row=len(fixture['chart']['values'])))
    series.marker.symbol = 'circle'
    for axis, key in [(series.xVal, 'xValues'), (series.yVal, 'values')]:
        axis.numRef.numCache = NumData(ptCount=len(fixture['chart'][key]), pt=[NumVal(idx=index, v=value) for index, value in enumerate(fixture['chart'][key])])
    chart.ser.append(series)
    sheet.add_chart(chart, 'E3')
    workbook.save(target)
workbook = load_workbook(target)
chart = workbook[fixture['sheet']]._charts[0]
series = chart.ser[0]
cache = lambda data: [point.v for point in sorted(data.numRef.numCache.pt, key=lambda point: point.idx)]
actual = {'row': chart.anchor._from.row + 1, 'column': chart.anchor._from.col, 'xValues': cache(series.xVal), 'values': cache(series.yVal), 'connected': chart.scatterStyle == 'lineMarker', 'additionalSeries': [], 'markers': True}
assert isinstance(chart, ScatterChart) and chart.scatterStyle == 'marker' and len(chart.ser) == 1 and series.marker.symbol == 'circle'
assert actual == fixture['chart'], (actual, fixture['chart'])
print('openpyxl verified the authored paired scatter caches')
