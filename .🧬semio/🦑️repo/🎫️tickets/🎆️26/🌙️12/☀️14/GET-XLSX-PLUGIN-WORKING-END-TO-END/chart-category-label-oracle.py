"""Validate actual chart output with Python's XML parser and independent slot geometry."""
from json import loads
from math import isclose
from os import environ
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
for kind in ['line', 'column', 'numeric', 'unsafe', 'dense', 'long']:
    with ZipFile(fixtures / f'{kind}-categories.xlsx') as package: raw = package.read('xl/charts/chart1.xml')
    path=here/'🗑️generated/category-label-check'/f'{kind}.bin'; path.write_bytes(encode(ET.fromstring(raw))); paths.append(str(path))
lines=check_output([here/'🗑️generated/category-label-check/parser', *paths], text=True, env={**environ, 'CHART_LABEL_SVG':'1'}).splitlines()
assert lines[0:2] == [spec['captions']['line']['en'], spec['captions']['line']['de']]
assert lines[4:6] == [spec['captions']['column']['en'], spec['captions']['column']['de']]
svg='{http://www.w3.org/2000/svg}'
for offset, expected, center in [(2, spec['categories'], [20,160,300]), (6, spec['categories'], [20+280/6,160,300-280/6]), (10, ['1.5','2.5','4'], [20+280/6,160,300-280/6]), (14, spec['unsafeCategories'], [20+280/6,160,300-280/6])]:
    root = ET.fromstring(lines[offset]); slots = [node for node in root.findall(f'{svg}svg') if node.attrib.get('y') == '143']; assert len(slots) == 3
    assert [slot.find(f'{svg}text').text for slot in slots] == expected
    previous_end = -1
    for slot, expected_center in zip(slots, center):
        left=float(slot.attrib['x']); width=float(slot.attrib['width']); text=slot.find(f'{svg}text')
        assert left >= previous_end and slot.attrib['overflow'] == 'hidden'
        assert isclose(left + float(text.attrib['x']), expected_center, abs_tol=.001)
        assert float(slot.attrib['y']) >= 140 and float(slot.attrib['y']) + float(slot.attrib['height']) <= 160
        previous_end=left+width
    assert len([node for node in root.findall(f'{svg}svg') if node.attrib.get('y') == '143']) == 3
numeric_de=ET.fromstring(lines[11]); assert [x.text for x in [node.find(f'{svg}text') for node in numeric_de.findall(f'{svg}svg') if node.attrib.get('y') == '143']] == ['1,5','2,5','4']
assert '&lt;&amp;&gt;' in lines[14] and '&quot;&apos;' in lines[14]
dense=ET.fromstring(lines[18]); slots=dense.findall(f'{svg}svg'); assert len(slots) == 16
previous=-1
for index, slot in enumerate(slots):
    left=float(slot.attrib['x']); width=float(slot.attrib['width']); text=slot.find(f'{svg}text')
    assert left >= previous and isclose(left + float(text.attrib['x']), 20+280*index/15, abs_tol=.001)
    assert text.text == spec['denseCategories'][index]
    previous=left+width
long=ET.fromstring(lines[22]); texts=[x.text for x in [node.find(f'{svg}text') for node in long.findall(f'{svg}svg') if node.attrib.get('y') == '143']]
assert len(texts) == 3 and all(text.endswith('…') for text in texts)
assert all(label in lines[20] for label in spec['longCategories'])
for kind, offset in [('line',2),('column',6),('numeric',10),('unsafe',14),('dense',18),('long',22)]:
    (here/'🗑️generated/category-label-check'/f'{kind}.svg').write_text(lines[offset])
print('Python XML verified actual localized labels, safe escaping and aligned disjoint slots')
