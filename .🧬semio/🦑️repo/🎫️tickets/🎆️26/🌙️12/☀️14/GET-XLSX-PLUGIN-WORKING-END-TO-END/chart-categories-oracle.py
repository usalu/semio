"""Author and independently read cached categorical line and clustered-column workbooks."""
from json import loads
from pathlib import Path
from openpyxl import Workbook, load_workbook
from openpyxl.chart import BarChart, LineChart, Reference
from openpyxl.chart.data_source import AxDataSource, NumData, NumRef, NumVal, StrData, StrRef, StrVal

root = Path(__file__).resolve().parents[7]
fixtures = root / '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🧪️tests/🧫️fixtures'
spec = loads((fixtures / 'chart-categories.json').read_text())
for kind in ['line', 'column']:
    w = Workbook(); s = w.active; s.title = spec['sheet']
    for label, *values in zip(spec['categories'], *spec['series']): s.append([label, *values])
    chart = LineChart(grouping='standard') if kind == 'line' else BarChart(type='col', grouping='clustered')
    chart.add_data(Reference(s, min_col=2, max_col=3, min_row=1, max_row=3))
    for series, values in zip(chart.ser, spec['series']):
        series.val.numRef.numCache = NumData(ptCount=len(values), pt=[NumVal(idx=i, v=v) for i, v in enumerate(values)])
        series.cat = AxDataSource(strRef=StrRef(f="'Categories'!$A$1:$A$3", strCache=StrData(ptCount=len(spec['categories']), pt=[StrVal(idx=i, v=v) for i, v in enumerate(spec['categories'])])))
    s.add_chart(chart, 'E3'); target = fixtures / f'{kind}-categories.xlsx'; w.save(target)
    loaded = load_workbook(target)[spec['sheet']]._charts[0]
    assert len(loaded.ser) == len(spec['series'])
    for series, values in zip(loaded.ser, spec['series']):
        assert [p.v for p in series.val.numRef.numCache.pt] == values
        assert [p.v for p in series.cat.strRef.strCache.pt] == spec['categories']
        assert [p.idx for p in series.cat.strRef.strCache.pt] == list(range(len(values)))
    assert (loaded.anchor._from.col, loaded.anchor._from.row + 1) == (4, 3)
w = Workbook(); s = w.active; s.title = spec['sheet']
numbers = spec["numericCategories"]
for label, *values in zip(numbers, *spec['series']): s.append([label, *values])
chart = BarChart(type='col', grouping='clustered'); chart.add_data(Reference(s, min_col=2, max_col=3, min_row=1, max_row=3))
for series, values in zip(chart.ser, spec['series']):
    series.val.numRef.numCache = NumData(ptCount=len(values), pt=[NumVal(idx=i, v=v) for i, v in enumerate(values)])
    series.cat = AxDataSource(numRef=NumRef(f="'Categories'!$A$1:$A$3", numCache=NumData(formatCode='General', ptCount=len(numbers), pt=[NumVal(idx=i, v=v) for i, v in enumerate(numbers)])))
s.add_chart(chart, 'E3'); target = fixtures / 'numeric-categories.xlsx'; w.save(target)
loaded = load_workbook(target)[spec['sheet']]._charts[0]
for series in loaded.ser:
    assert series.cat.numRef.numCache.formatCode == 'General'
    assert [float(p.v) for p in series.cat.numRef.numCache.pt] == numbers
    assert [p.idx for p in series.cat.numRef.numCache.pt] == list(range(len(numbers)))
for kind, key in [('unsafe', 'unsafeCategories'), ('long', 'longCategories')]:
    w = Workbook(); s = w.active; s.title = spec['sheet']; labels = spec[key]
    for label, *values in zip(labels, *spec['series']): s.append([label, *values])
    chart = BarChart(type='col', grouping='clustered'); chart.add_data(Reference(s, min_col=2, max_col=3, min_row=1, max_row=3))
    for series, values in zip(chart.ser, spec['series']):
        series.val.numRef.numCache = NumData(ptCount=len(values), pt=[NumVal(idx=i, v=v) for i, v in enumerate(values)])
        series.cat = AxDataSource(strRef=StrRef(f="'Categories'!$A$1:$A$3", strCache=StrData(ptCount=len(labels), pt=[StrVal(idx=i, v=v) for i, v in enumerate(labels)])))
    s.add_chart(chart, 'E3'); target = fixtures / f'{kind}-categories.xlsx'; w.save(target)
    loaded = load_workbook(target)[spec['sheet']]._charts[0]
    assert all([p.v for p in series.cat.strRef.strCache.pt] == labels for series in loaded.ser)
w = Workbook(); s = w.active; s.title = spec['sheet']; labels = spec['denseCategories']
for i, label in enumerate(labels): s.append([label, i])
chart = LineChart(grouping='standard'); chart.add_data(Reference(s, min_col=2, min_row=1, max_row=len(labels)))
series = chart.ser[0]; series.val.numRef.numCache = NumData(ptCount=len(labels), pt=[NumVal(idx=i, v=i) for i in range(len(labels))])
series.cat = AxDataSource(strRef=StrRef(f="'Categories'!$A$1:$A$16", strCache=StrData(ptCount=len(labels), pt=[StrVal(idx=i, v=v) for i, v in enumerate(labels)])))
s.add_chart(chart, 'E3'); target = fixtures / 'dense-categories.xlsx'; w.save(target)
loaded = load_workbook(target)[spec['sheet']]._charts[0]
assert [p.v for p in loaded.ser[0].cat.strRef.strCache.pt] == labels
print('openpyxl verified string, escaped, dense and General numeric category caches')
