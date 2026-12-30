from pathlib import Path
import json
from openpyxl import Workbook, load_workbook
from openpyxl.chart import DoughnutChart, Reference
from openpyxl.chart.data_source import NumData, NumVal

base = Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🧪️tests/🧫️fixtures')
fixture = json.loads((base / 'doughnut-chart.json').read_text())
target = base / 'doughnut-chart.xlsx'
if not target.exists():
    workbook = Workbook()
    sheet = workbook.active
    sheet.title = fixture['sheet']
    for value in fixture['chart']['values']:
        sheet.append([value])
    chart = DoughnutChart(holeSize=fixture['chart']['holeSize'])
    chart.title = fixture['unsafeTitle']
    chart.add_data(Reference(sheet, min_col=1, min_row=1, max_row=len(fixture['chart']['values'])))
    chart.ser[0].val.numRef.numCache = NumData(ptCount=len(fixture['chart']['values']), pt=[NumVal(idx=index, v=value) for index, value in enumerate(fixture['chart']['values'])])
    sheet.add_chart(chart, 'E3')
    workbook.save(target)
workbook = load_workbook(target)
chart = workbook[fixture['sheet']]._charts[0]
cache = chart.ser[0].val.numRef.numCache
actual = {'row': chart.anchor._from.row + 1, 'column': chart.anchor._from.col, 'values': [point.v for point in sorted(cache.pt, key=lambda point: point.idx)], 'holeSize': chart.holeSize}
assert isinstance(chart, DoughnutChart) and len(chart.ser) == 1
assert actual == fixture['chart'], (actual, fixture['chart'])
assert [value / sum(actual['values']) for value in actual['values']] == fixture['fractions']
print('openpyxl verified the authored cached doughnut chart')
