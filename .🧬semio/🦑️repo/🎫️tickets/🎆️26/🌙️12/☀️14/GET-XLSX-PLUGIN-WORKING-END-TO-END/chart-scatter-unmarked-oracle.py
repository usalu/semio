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

spec=loads((fixtures/'scatter-unmarked-line.json').read_text())
w=load_workbook(fixtures/'scatter-line-chart.xlsx');chart=w[spec['sheet']]._charts[0];chart.scatterStyle='line';chart.ser[0].marker.symbol='none'
target=fixtures/'scatter-unmarked-line.xlsx';w.save(target)
loaded=load_workbook(target)[spec['sheet']]._charts[0];assert loaded.scatterStyle=='line' and loaded.ser[0].marker.symbol is None
xs=[float(p.v) for p in loaded.ser[0].xVal.numRef.numCache.pt];ys=[float(p.v) for p in loaded.ser[0].yVal.numRef.numCache.pt]
assert xs==spec['chart']['xValues'] and ys==spec['chart']['values']
with ZipFile(target) as package:raw=package.read('xl/charts/chart1.xml')
root=ET.fromstring(raw);ns='{http://schemas.openxmlformats.org/drawingml/2006/chart}'
assert root.find(f'.//{ns}scatterStyle').attrib['val']=='line' and root.find(f'.//{ns}marker/{ns}symbol').attrib['val']=='none'
path=here/'🗑️generated/chart-uncached/scatter-line.bin';path.write_bytes(encode(root))
lines=check_output([here/'🗑️generated/chart-uncached/parser',path],text=True,env={**environ,'CHART_LABEL_SVG':'1'}).splitlines()
assert lines[:2]==[spec['captions']['en'],spec['captions']['de']]
for markup in lines[2:4]:
    svg=ET.fromstring(markup);ns2='{http://www.w3.org/2000/svg}'
    assert svg.findall(f'{ns2}circle')==[]
    polyline=svg.find(f'{ns2}polyline');coords=[tuple(map(float,pair.split(','))) for pair in polyline.attrib['points'].split()]
    expected=[(20+280*(x-min(xs))/(max(xs)-min(xs)),140-120*(y-min(ys))/(max(ys)-min(ys))) for x,y in zip(xs,ys)]
    assert len(coords)==len(expected) and all(abs(a-b)<0.001 for point,wanted in zip(coords,expected) for a,b in zip(point,wanted))
print('openpyxl unmarked scatter and actual-source line geometry agree')
