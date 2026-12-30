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

for case in spec['categoryFree']:
    w = load_workbook(fixtures / 'line-categories.xlsx')
    chart = w['Categories']._charts[0]
    chart.ser = chart.ser[:1]
    chart.ser[0].cat = None
    chart.ser[0].marker.symbol = case['marker']
    target = fixtures / f"line-no-categories-{case['marker']}.xlsx"
    w.save(target)
    loaded = load_workbook(target)['Categories']._charts[0].ser[0]
    assert loaded.cat is None
    assert loaded.marker.symbol == (None if case['marker'] == 'none' else case['marker'])
    with ZipFile(target) as package:
        raw = package.read('xl/charts/chart1.xml')
    root = ET.fromstring(raw)
    ns = '{http://schemas.openxmlformats.org/drawingml/2006/chart}'
    assert root.find(f'.//{ns}marker/{ns}symbol').attrib['val'] == case['marker']
    path = here / f"🗑️generated/marker/{case['marker']}.bin"
    path.write_bytes(encode(root))
    lines = check_output([here / '🗑️generated/marker/parser', path], text=True, env={**environ, 'CHART_LABEL_SVG': '1'}).splitlines()
    for svg_text in lines[2:4]:
        svg = ET.fromstring(svg_text)
        assert len(svg.findall('.//{http://www.w3.org/2000/svg}circle')) == case['visibleMarkerCount']
        assert len(svg.findall('.//{http://www.w3.org/2000/svg}polyline')) == 1
print('openpyxl category-free marker settings and actual-source localized SVGs agree')
