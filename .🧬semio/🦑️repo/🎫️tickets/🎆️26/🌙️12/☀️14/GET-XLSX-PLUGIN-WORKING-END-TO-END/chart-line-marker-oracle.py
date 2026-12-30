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
spec = loads((fixtures / 'chart-line-marker.json').read_text())
w = load_workbook(fixtures / 'line-categories.xlsx')
chart = w['Categories']._charts[0]
chart.ser = chart.ser[:1]
chart.ser[0].marker.symbol = spec['marker']
assert [point.v for point in chart.ser[0].cat.strRef.strCache.pt] == spec['categories']
target = fixtures / 'line-single-no-markers.xlsx'
w.save(target)
assert load_workbook(target)['Categories']._charts[0].ser[0].marker.symbol is None
with ZipFile(target) as package:
    raw = package.read('xl/charts/chart1.xml')
assert ET.fromstring(raw).find('.//{http://schemas.openxmlformats.org/drawingml/2006/chart}marker/{http://schemas.openxmlformats.org/drawingml/2006/chart}symbol').attrib['val'] == spec['marker']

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

path = here / '🗑️generated/marker/single.bin'
path.write_bytes(encode(ET.fromstring(raw)))
lines = check_output([here / '🗑️generated/marker/parser', path], text=True, env={**environ, 'CHART_LABEL_SVG': '1'}).splitlines()
svg = ET.fromstring(lines[2])
assert len(svg.findall('.//{http://www.w3.org/2000/svg}circle')) == spec['visibleMarkerCount']
assert [node.text for node in svg.findall('.//{http://www.w3.org/2000/svg}text')] == spec['categories']
print('openpyxl single-series cached line marker and actual-source SVG agree')
