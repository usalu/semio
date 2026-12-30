"""Feed authored workbook chart trees into the isolated actual-source parser."""
from json import loads
from pathlib import Path
from struct import pack
from subprocess import check_output
from zipfile import ZipFile
from xml.etree import ElementTree as ET

here = Path(__file__).resolve().parent
root = here.parents[6]
fixtures = root / '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🧪️tests/🧫️fixtures'
spec = loads((fixtures / 'chart-categories.json').read_text())
def string(value):
    value = value.encode('utf8'); return pack('<I', len(value)) + value
def local(value): return value.rsplit('}', 1)[-1]
def encode(element):
    attrs = b''.join(string(local(k)) + string(v) for k,v in element.attrib.items())
    children = []
    if element.text: children.append(b'\x01' + string(element.text))
    for child in element:
        children.append(encode(child))
        if child.tail: children.append(b'\x01' + string(child.tail))
    return b'\x00' + string(local(element.tag)) + pack('<I', len(element.attrib)) + attrs + pack('<I', len(children)) + b''.join(children)
paths=[]
for kind in ['line', 'column', 'numeric']:
    with ZipFile(fixtures / f'{kind}-categories.xlsx') as package: raw = package.read('xl/charts/chart1.xml')
    path=here/'🗑️generated/category-check'/f'{kind}.bin'; path.write_bytes(encode(ET.fromstring(raw))); paths.append(str(path))
lines=check_output([here/'🗑️generated/category-check/parser', *paths], text=True).splitlines()
assert lines[:4] == [spec['captions']['line']['en'], spec['captions']['line']['de'], spec['captions']['column']['en'], spec['captions']['column']['de']]
assert '"1.5" = -2' in lines[4] and '"1,5" = -2' in lines[5]
print('actual chart-cache source accepted openpyxl XML and matched all localized captions')
