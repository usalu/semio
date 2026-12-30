"""Author and independently read cached, literal and uncached series titles."""
from json import loads
from pathlib import Path
from openpyxl import Workbook, load_workbook
from openpyxl.chart import BarChart, LineChart, Reference
from openpyxl.chart.data_source import AxDataSource, NumData, NumVal, StrData, StrRef, StrVal
from openpyxl.chart.series import SeriesLabel
root=Path(__file__).resolve().parents[7]
fixtures=root/'✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🧪️tests/🧫️fixtures'
spec=loads((fixtures/'series-legend.json').read_text())
for kind in ['line','column']:
    w=Workbook(); sheet=w.active; sheet.title=spec['sheet']
    for label, *values in zip(spec['categories'], *spec['series']): sheet.append([label, *values])
    chart=LineChart(grouping='standard') if kind=='line' else BarChart(type='col',grouping='clustered')
    chart.add_data(Reference(sheet,min_col=2,max_col=5,min_row=1,max_row=3))
    for i,(series,values) in enumerate(zip(chart.ser,spec['series'])):
        series.val.numRef.numCache=NumData(ptCount=len(values),pt=[NumVal(idx=j,v=v) for j,v in enumerate(values)])
        series.cat=AxDataSource(strRef=StrRef(f="'Legend'!$A$1:$A$3",strCache=StrData(ptCount=3,pt=[StrVal(idx=j,v=v) for j,v in enumerate(spec['categories'])])))
        if i<2: series.tx=SeriesLabel(strRef=StrRef(f=f"'Legend'!${chr(66+i)}$4",strCache=StrData(ptCount=1,pt=[StrVal(idx=0,v=spec['titles'][i])])))
        elif i==2: series.tx=SeriesLabel(v=spec['titles'][i])
        else: series.tx=SeriesLabel(strRef=StrRef(f="'Legend'!$E$4"))
    sheet.add_chart(chart,'E3'); target=fixtures/f'{kind}-series-legend.xlsx'; w.save(target)
    loaded=load_workbook(target)[spec['sheet']]._charts[0]
    assert len(loaded.ser)==4
    assert [loaded.ser[i].tx.strRef.strCache.pt[0].v for i in range(2)]==spec['titles'][:2]
    assert loaded.ser[2].tx.v==spec['titles'][2] and loaded.ser[3].tx.strRef.strCache is None
    assert all([p.v for p in series.cat.strRef.strCache.pt]==spec['categories'] for series in loaded.ser)
    assert [[p.v for p in series.val.numRef.numCache.pt] for series in loaded.ser]==spec['series']
print('openpyxl verified cached, literal and uncached series titles for line and columns')
