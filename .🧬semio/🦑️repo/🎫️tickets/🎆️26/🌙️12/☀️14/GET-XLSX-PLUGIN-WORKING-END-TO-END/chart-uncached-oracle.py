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
from openpyxl import Workbook
from openpyxl.chart import BarChart, Reference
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

spec=loads((fixtures/'chart-uncached.json').read_text())
w=Workbook();sheet=w.active;sheet.title=spec['sheet']
for i,value in enumerate(spec['values'],1):sheet.cell(i,1,value)
chart=BarChart(type='col',grouping='clustered');chart.add_data(Reference(sheet,min_col=1,min_row=1,max_row=3));sheet.add_chart(chart,'E3')
target=fixtures/'chart-uncached.xlsx';w.save(target)
loaded=load_workbook(target)[spec['sheet']];assert [loaded.cell(i,1).value for i in range(1,4)]==spec['values']
series=loaded._charts[0].ser[0];assert series.val.numRef.f and series.val.numRef.numCache is None
with ZipFile(target) as package:raw=package.read('xl/charts/chart1.xml')
root=ET.fromstring(raw);ns='{http://schemas.openxmlformats.org/drawingml/2006/chart}'
assert root.find(f'.//{ns}numRef/{ns}f') is not None and root.find(f'.//{ns}numRef/{ns}numCache') is None
path=here/'🗑️generated/chart-uncached/chart.bin';path.write_bytes(encode(root))
lines=check_output([here/'🗑️generated/chart-uncached/parser',path],text=True,env={**environ,'CHART_EXPECT_UNCACHED':'1'}).splitlines()
assert lines[:2]==[spec['captions']['en'],spec['captions']['de']]
print('openpyxl uncached chart and actual-source localized notice agree')
