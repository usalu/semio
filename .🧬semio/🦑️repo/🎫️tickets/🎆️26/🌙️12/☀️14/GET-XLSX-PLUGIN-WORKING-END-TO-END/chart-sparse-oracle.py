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

spec=loads((fixtures/'chart-sparse-cache.json').read_text())
for kind in spec['cases']:
    w=load_workbook(fixtures/'horizontal-bar.xlsx');sheet=w[spec['sheet']];series=sheet._charts[0].ser[0]
    cache=series.val.numRef.numCache if kind=='numeric' else series.cat.strRef.strCache
    cache.pt=[point for point in cache.pt if point.idx in spec['retainedIndices']]
    target=fixtures/f'chart-sparse-{kind}.xlsx';w.save(target)
    loaded=load_workbook(target)[spec['sheet']]._charts[0].ser[0]
    cache=loaded.val.numRef.numCache if kind=='numeric' else loaded.cat.strRef.strCache
    assert cache.ptCount==spec['pointCount'] and [point.idx for point in cache.pt]==spec['retainedIndices']
    with ZipFile(target) as package:raw=package.read('xl/charts/chart1.xml')
    root=ET.fromstring(raw);ns='{http://schemas.openxmlformats.org/drawingml/2006/chart}'
    selected=root.find(f'.//{ns}val/{ns}numRef/{ns}numCache') if kind=='numeric' else root.find(f'.//{ns}cat/{ns}strRef/{ns}strCache')
    assert selected.find(f'{ns}ptCount').attrib['val']==str(spec['pointCount'])
    assert [int(node.attrib['idx']) for node in selected.findall(f'{ns}pt')]==spec['retainedIndices']
    path=here/'🗑️generated/chart-sparse'/f'{kind}.bin';path.write_bytes(encode(root))
    lines=check_output([here/'🗑️generated/chart-sparse/parser',path],text=True,env={**environ,'CHART_EXPECT_UNCACHED':'1'}).splitlines()
    assert lines[:2]==[spec['captions']['en'],spec['captions']['de']]
print('openpyxl sparse numeric and category caches produce actual-source localized notices')
