"""Verify authored openpyxl line markers against the actual-source SVG."""
from json import loads
from os import environ
from pathlib import Path
from struct import pack
from subprocess import check_output
from zipfile import ZipFile
from xml.etree import ElementTree as ET
from openpyxl import load_workbook

here = Path(__file__).resolve().parent
root = here.parents[6]
fixtures = root / '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🧪️tests/🧫️fixtures'
from openpyxl.chart import Reference, Series
from openpyxl.chart.data_source import NumData, NumVal
def string(value):
    value = value.encode('utf8')
    return pack('<I', len(value)) + value

def local(value):
    return value.rsplit('}', 1)[-1]

def encode(element):
    attrs = b''.join(string(local(k)) + string(v) for k, v in element.attrib.items())
    children = []
    if element.text:
        children.append(b'\x01' + string(element.text))
    for child in element:
        children.append(encode(child))
        if child.tail:
            children.append(b'\x01' + string(child.tail))
    return b'\x00' + string(local(element.tag)) + pack('<I', len(element.attrib)) + attrs + pack('<I', len(children)) + b''.join(children)

spec=loads((fixtures/'scatter-multi-chart.json').read_text())
for connected in [False, True]:
    w=load_workbook(fixtures/'scatter-chart.xlsx');sheet=w[spec['sheet']];chart=sheet._charts[0]
    chart.scatterStyle='lineMarker' if connected else 'marker'
    data=spec['chart']['additionalSeries'][0]
    for row,(x,y) in enumerate(zip(data['xValues'],data['values']),1):sheet.cell(row,3,x);sheet.cell(row,4,y)
    series=Series(Reference(sheet,min_col=4,min_row=1,max_row=len(data['values'])),Reference(sheet,min_col=3,min_row=1,max_row=len(data['xValues'])))
    series.marker.symbol='circle'
    for source,key in [(series.xVal,'xValues'),(series.yVal,'values')]:
        source.numRef.numCache=NumData(ptCount=len(data[key]),pt=[NumVal(idx=index,v=value) for index,value in enumerate(data[key])])
    chart.ser.append(series)
    target=fixtures/('scatter-multi-line-chart.xlsx' if connected else 'scatter-multi-chart.xlsx');w.save(target)
    loaded=load_workbook(target)[spec['sheet']]._charts[0]
    assert loaded.scatterStyle==('lineMarker' if connected else 'marker') and len(loaded.ser)==2
    actual=[{'xValues':[float(p.v) for p in series.xVal.numRef.numCache.pt], 'values':[float(p.v) for p in series.yVal.numRef.numCache.pt]} for series in loaded.ser]
    expected=[{'xValues':spec['chart']['xValues'],'values':spec['chart']['values']},*spec['chart']['additionalSeries']]
    assert actual==expected and all(series.marker.symbol=='circle' for series in loaded.ser)
    with ZipFile(target) as package:raw=package.read('xl/charts/chart1.xml')
    path=here/'🗑️generated/scatter-multi'/('line.bin' if connected else 'marker.bin');path.write_bytes(encode(ET.fromstring(raw)))
    lines=check_output([here/'🗑️generated/scatter-multi/parser',path],text=True,env={**environ,'CHART_LABEL_SVG':'1'}).splitlines()
    captions=spec['connectedCaptions'] if connected else spec['captions'];assert lines[:2]==[captions['en'],captions['de']]
    xs=[x for series in actual for x in series['xValues']];ys=[y for series in actual for y in series['values']]
    ns='{http://www.w3.org/2000/svg}'
    for markup in lines[2:4]:
        svg=ET.fromstring(markup);circles=svg.findall(f'{ns}circle');assert len(circles)==len(xs)
        polyline=svg.findall(f'{ns}polyline');assert len(polyline)==(2 if connected else 0)
        offset=0
        for index,series in enumerate(actual):
            points=[]
            for x,y in zip(series['xValues'],series['values']):
                point=(20+280*(x-min(xs))/(max(xs)-min(xs)),140-120*(y-min(ys))/(max(ys)-min(ys)));points.append(point)
                circle=circles[offset];offset+=1
                assert abs(float(circle.attrib['cx'])-point[0])<0.001 and abs(float(circle.attrib['cy'])-point[1])<0.001
                assert circle.attrib['fill']==['#1769aa','#b33a20'][index]
            for actual_point,recorded in zip(points,spec['positions'][index]):assert all(abs(a-b)<0.001 for a,b in zip(actual_point,recorded))
            if connected:
                coords=[tuple(map(float,pair.split(','))) for pair in polyline[index].attrib['points'].split()]
                assert all(abs(a-b)<0.001 for point,expected_point in zip(coords,points) for a,b in zip(point,expected_point))
                assert polyline[index].attrib['stroke']==['#1769aa','#b33a20'][index]
        if connected:assert polyline[1].attrib['stroke-dasharray']=='5 3'
        legends=svg.findall(f'{ns}svg');assert len(legends)==2 and all(slot.find(f'{ns}circle') is not None for slot in legends)
print('openpyxl multi-series XY pairs and actual-source shared-axis scatter geometry agree')
