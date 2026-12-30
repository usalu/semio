"""Verify a single cached series name using openpyxl and the live preview source."""
from json import loads, dumps
from os import environ
from pathlib import Path
from struct import pack
from subprocess import check_output
from zipfile import ZipFile
from xml.etree import ElementTree as ET
from openpyxl import load_workbook
from openpyxl.chart.series import SeriesLabel
from openpyxl.chart.data_source import StrRef, StrData, StrVal

here=Path(__file__).resolve().parent
fixtures=here.parents[6]/'✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🧪️tests/🧫️fixtures'
spec=loads((fixtures/'chart-single-series.json').read_text())
def string(value):
    value=value.encode();return pack('<I',len(value))+value
def encode(element):
    attrs=b''.join(string(k.rsplit('}',1)[-1])+string(v) for k,v in element.attrib.items())
    children=([b'\x01'+string(element.text)] if element.text else [])
    for child in element:
        children.append(encode(child))
        if child.tail: children.append(b'\x01'+string(child.tail))
    return b'\x00'+string(element.tag.rsplit('}',1)[-1])+pack('<I',len(element.attrib))+attrs+pack('<I',len(children))+b''.join(children)
w=load_workbook(fixtures/'horizontal-bar.xlsx'); series=w['Categories']._charts[0].series[0]
series.tx=SeriesLabel(strRef=StrRef(f="'Categories'!$A$1",strCache=StrData(ptCount=1,pt=[StrVal(idx=0,v=spec['name'])])))
target=fixtures/'chart-single-series.xlsx';w.save(target)
assert load_workbook(target)['Categories']._charts[0].series[0].tx.strRef.strCache.pt[0].v==spec['name']
with ZipFile(target) as package: root=ET.fromstring(package.read('xl/charts/chart1.xml'))
ns={'c':'http://schemas.openxmlformats.org/drawingml/2006/chart'}
assert root.find('.//c:ser/c:tx/c:strRef/c:strCache/c:pt/c:v',ns).text==spec['name']
path=here/'🗑️generated/chart-title/single.bin';path.write_bytes(encode(root))
lines=check_output([here/'🗑️generated/chart-title/parser',path],text=True,env={**environ,'CHART_LABEL_SVG':'1'}).splitlines()
assert lines[:2]==[spec['captions']['en'],spec['captions']['de']],lines[:2]
for svg in lines[2:4]:
    parsed=ET.fromstring(svg);assert spec['name'] not in ''.join(parsed.itertext())
print('openpyxl single series cached title and actual localized preview agree')
