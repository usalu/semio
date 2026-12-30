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

spec = loads((fixtures / 'scatter-line-chart.json').read_text())
w = load_workbook(fixtures / 'scatter-chart.xlsx')
sheet = w[spec['sheet']]
chart = sheet._charts[0]
chart.scatterStyle = 'lineMarker'
series = chart.ser[0]
for row, (x, y) in enumerate(zip(spec['chart']['xValues'], spec['chart']['values']), 1):
    sheet.cell(row, 1, x)
    sheet.cell(row, 2, y)
for source, key in [(series.xVal, 'xValues'), (series.yVal, 'values')]:
    for point, value in zip(source.numRef.numCache.pt, spec['chart'][key]):
        point.v = value
target = fixtures / 'scatter-line-chart.xlsx'
w.save(target)
loaded = load_workbook(target)[spec['sheet']]._charts[0]
assert loaded.scatterStyle == 'lineMarker' and loaded.ser[0].marker.symbol == 'circle'
xs = [float(p.v) for p in loaded.ser[0].xVal.numRef.numCache.pt]
ys = [float(p.v) for p in loaded.ser[0].yVal.numRef.numCache.pt]
assert xs == spec['chart']['xValues'] and ys == spec['chart']['values']
with ZipFile(target) as package:
    raw = package.read('xl/charts/chart1.xml')
root = ET.fromstring(raw)
ns = '{http://schemas.openxmlformats.org/drawingml/2006/chart}'
assert root.find(f'.//{ns}scatterStyle').attrib['val'] == 'lineMarker'
path = here / '🗑️generated/scatter-line/line.bin'
path.write_bytes(encode(root))
lines = check_output([here / '🗑️generated/scatter-line/parser', path], text=True, env={**environ, 'CHART_LABEL_SVG':'1'}).splitlines()
assert lines[:2] == [spec['captions']['en'], spec['captions']['de']]
for markup in lines[2:4]:
    svg = ET.fromstring(markup)
    ns = '{http://www.w3.org/2000/svg}'
    polyline = svg.find(f'{ns}polyline')
    coords = [tuple(map(float, pair.split(','))) for pair in polyline.attrib['points'].split()]
    circles = svg.findall(f'{ns}circle')
    assert len(coords) == len(circles) == len(xs)
    expected = [(20 + 280*(x-min(xs))/(max(xs)-min(xs)), 140 - 120*(y-min(ys))/(max(ys)-min(ys))) for x,y in zip(xs,ys)]
    for (x,y), circle, (ex,ey), recorded in zip(coords,circles,expected,spec['positions']):
        assert abs(x-ex)<0.001 and abs(y-ey)<0.001
        assert abs(float(circle.attrib['cx'])-x)<0.001 and abs(float(circle.attrib['cy'])-y)<0.001
        assert abs(recorded[0]-ex)<0.001 and abs(recorded[1]-ey)<0.001
print('openpyxl XY caches and actual-source connected scatter geometry agree')
