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
spec = loads((fixtures / 'chart-line-category-circles.json').read_text())
w = load_workbook(fixtures / 'line-categories.xlsx')
chart = w['Categories']._charts[0]
chart.ser = chart.ser[:1]
chart.ser[0].marker.symbol = spec['marker']
assert [point.v for point in chart.ser[0].cat.strRef.strCache.pt] == spec['categories']
target = here / '🗑️generated/marker/line-category-circles.xlsx'
w.save(target)
assert load_workbook(target)['Categories']._charts[0].ser[0].marker.symbol == 'circle'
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
circles = svg.findall('.//{http://www.w3.org/2000/svg}circle')
assert len(circles) == spec['visibleMarkerCount']
values = [float(p.v) for p in chart.ser[0].val.numRef.numCache.pt]
assert values == spec['series'][0]
low=min(0,*values); high=max(0,*values); span=high-low or 1
for i, (circle, value) in enumerate(zip(circles, values)):
    assert abs(float(circle.attrib['cx'])-(20+280*i/(len(values)-1))) < .002
    assert abs(float(circle.attrib['cy'])-(140-(value-low)/span*120)) < .002
assert [node.text for node in svg.findall('.//{http://www.w3.org/2000/svg}text')] == spec['categories']
for name, mutate in [
    ('square', lambda root: root.find('.//{http://schemas.openxmlformats.org/drawingml/2006/chart}marker/{http://schemas.openxmlformats.org/drawingml/2006/chart}symbol').set('val','square')),
    ('sized', lambda root: ET.SubElement(root.find('.//{http://schemas.openxmlformats.org/drawingml/2006/chart}marker'), '{http://schemas.openxmlformats.org/drawingml/2006/chart}size', {'val':'8'})),
]:
    invalid=ET.fromstring(raw);mutate(invalid);path.write_bytes(encode(invalid))
    assert check_output([here/'🗑️generated/marker/parser',path],text=True,env={**environ,'CHART_EXPECT_REJECT':'1'}).splitlines()[0]=='rejected',name
ns='{http://schemas.openxmlformats.org/drawingml/2006/chart}'
none=ET.fromstring(raw);none.find(f'.//{ns}marker/{ns}symbol').set('val','none');path.write_bytes(encode(none))
none_lines=check_output([here/'🗑️generated/marker/parser',path],text=True,env={**environ,'CHART_LABEL_SVG':'1'}).splitlines()
assert not ET.fromstring(none_lines[2]).findall('.//{http://www.w3.org/2000/svg}circle')
uncategorized=ET.fromstring(raw);ser=uncategorized.find(f'.//{ns}lineChart/{ns}ser');ser.remove(ser.find(f'{ns}cat'));path.write_bytes(encode(uncategorized))
plain_lines=check_output([here/'🗑️generated/marker/parser',path],text=True,env={**environ,'CHART_LABEL_SVG':'1'}).splitlines()
assert len(ET.fromstring(plain_lines[2]).findall('.//{http://www.w3.org/2000/svg}circle'))==3
multi=ET.fromstring(raw);plot=multi.find(f'.//{ns}lineChart');first=plot.find(f'{ns}ser');second=ET.fromstring(ET.tostring(first));second.find(f'{ns}order').set('val','1');second.find(f'{ns}idx').set('val','1');plot.append(second);path.write_bytes(encode(multi))
multi_lines=check_output([here/'🗑️generated/marker/parser',path],text=True,env={**environ,'CHART_LABEL_SVG':'1'}).splitlines()
assert len(ET.fromstring(multi_lines[2]).findall('.//{http://www.w3.org/2000/svg}circle'))==6
print('openpyxl authored categorized circle markers and actual-source SVG geometry agree')
