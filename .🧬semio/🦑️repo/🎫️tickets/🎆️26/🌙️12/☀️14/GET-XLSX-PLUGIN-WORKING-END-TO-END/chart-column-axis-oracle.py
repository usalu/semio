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
spec = loads((fixtures / 'column-axis-scaling.json').read_text())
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

for case, multi in [(case, False) for case in spec['cases'] + spec['explicitBounds']] + [(case, True) for case in spec['multiBounds']]:
    w = load_workbook(fixtures / 'column-categories.xlsx')
    chart = w['Categories']._charts[0]
    if not multi:
        chart.ser = chart.ser[:1]
    for series in chart.ser:
        series.cat = None
    chart.y_axis.scaling.orientation = case['orientation']
    if 'min' in case:
        chart.y_axis.scaling.min, chart.y_axis.scaling.max = case['min'], case['max']
    prefix = 'column-axis-multi-bounds' if multi else 'column-axis-bounds' if 'min' in case else 'column-axis'
    target = fixtures / f"{prefix}-{case['orientation']}.xlsx"
    w.save(target)
    loaded = load_workbook(target)['Categories']._charts[0]
    assert loaded.y_axis.scaling.orientation == case['orientation']
    if 'min' in case:
        assert (loaded.y_axis.scaling.min, loaded.y_axis.scaling.max) == (case['min'], case['max'])
    assert all(series.cat is None for series in loaded.ser)
    assert len(loaded.ser) == (2 if multi else 1)
    with ZipFile(target) as package:
        raw = package.read('xl/charts/chart1.xml')
    root = ET.fromstring(raw)
    ns = '{http://schemas.openxmlformats.org/drawingml/2006/chart}'
    assert root.find(f'.//{ns}valAx/{ns}scaling/{ns}orientation').attrib['val'] == case['orientation']
    path = here / f"🗑️generated/axis/{case['orientation']}.bin"
    path.write_bytes(encode(root))
    env = {**environ, 'CHART_LABEL_SVG': '1'}
    if not case.get('accepted', True):
        env['CHART_EXPECT_REJECT'] = '1'
    lines = check_output([here / '🗑️generated/axis/parser', path], text=True, env=env).splitlines()
    if case.get('accepted', True):
        svg = ET.fromstring(lines[2])
        rects = svg.findall('./{http://www.w3.org/2000/svg}rect')
        values = [float(point.v) for series in loaded.ser for point in series.val.numRef.numCache.pt]
        assert len(rects) == 1 + len(values)
        low, high = (case['min'], case['max']) if 'min' in case else (min(0.0, *values), max(0.0, *values))
        project = lambda v: (20 + 120 * (v-low)/(high-low)) if case['orientation'] == 'maxMin' else (140 - 120 * (v-low)/(high-low))
        baseline = project(0)
        for rect, value in zip(rects[1:], values):
            assert abs(float(rect.attrib['y']) - min(project(value), baseline)) < 0.001
            assert abs(float(rect.attrib['height']) - abs(project(value)-baseline)) < 0.001
        if 'rectangles' in case:
            assert abs(baseline-case['baseline']) < 0.001
            assert [{'y':float(rect.attrib['y']),'height':float(rect.attrib['height'])} for rect in rects[1:]] == case['rectangles']
    else:
        assert lines[0] == 'rejected'
print('openpyxl axis orientation and actual-source preview geometry agree')
