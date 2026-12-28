from pathlib import Path
import json
import openpyxl
from openpyxl.chart.data_source import NumData, NumVal

base = Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🧪️tests/🧫️fixtures')
fixture = json.loads((base / 'chart.json').read_text())
target = base / 'chart.xlsx'
if not target.exists():
    workbook = openpyxl.load_workbook(base / 'picture.xlsx')
    sheet = workbook[fixture['sheet']]
    chart = sheet._charts[0]
    chart.ser[:] = chart.ser[:1]
    chart.ser[0].val.numRef.numCache = NumData(ptCount=len(fixture['chart']['values']), pt=[NumVal(idx=index, v=value) for index, value in enumerate(fixture['chart']['values'])])
    sheet._charts[:] = [chart]
    sheet._images.clear()
    workbook.save(target)
workbook = openpyxl.load_workbook(target)
chart = workbook[fixture['sheet']]._charts[0]
cache = chart.ser[0].val.numRef.numCache
actual = {'row': chart.anchor._from.row + 1, 'column': chart.anchor._from.col, 'values': [point.v for point in sorted(cache.pt, key=lambda point: point.idx)]}
assert actual == fixture['chart'], (actual, fixture['chart'])
assert chart.type == 'col' and chart.grouping == 'clustered' and len(chart.ser) == 1
print('openpyxl verified the cached column chart')
