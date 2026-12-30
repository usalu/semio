"""Check real source output from independently authored chart XML."""
from json import loads
from math import isclose
from os import environ
from pathlib import Path
from struct import pack
from subprocess import check_output
from zipfile import ZipFile
from xml.etree import ElementTree as ET
here=Path(__file__).resolve().parent
root=here.parents[6]
fixtures=root/'✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🧪️tests/🧫️fixtures'
spec=loads((fixtures/'series-legend.json').read_text())
def string(value):
    value=value.encode(); return pack('<I',len(value))+value
def local(value): return value.rsplit('}',1)[-1]
def encode(element):
    attrs=b''.join(string(local(k))+string(v) for k,v in element.attrib.items()); children=[]
    if element.text: children.append(b'\x01'+string(element.text))
    for child in element:
        children.append(encode(child))
        if child.tail: children.append(b'\x01'+string(child.tail))
    return b'\x00'+string(local(element.tag))+pack('<I',len(element.attrib))+attrs+pack('<I',len(children))+b''.join(children)
paths=[]
for kind in ['line','column']:
    with ZipFile(fixtures/f'{kind}-series-legend.xlsx') as package: raw=package.read('xl/charts/chart1.xml')
    path=here/'🗑️generated/series-legend-check'/f'{kind}.bin'; path.write_bytes(encode(ET.fromstring(raw))); paths.append(str(path))
lines=check_output([here/'🗑️generated/series-legend-check/parser',*paths],text=True,env={**environ,'CHART_LABEL_SVG':'1'}).splitlines()
svg='{http://www.w3.org/2000/svg}'
for kind,offset in [('line',0),('column',4)]:
    assert lines[offset:offset+2]==[spec['captions'][kind]['en'],spec['captions'][kind]['de']]
    for locale,expected in [('en',['1: Sales','2: <&>','3: Net','Series 4']),('de',['1: Sales','2: <&>','3: Net','Reihe 4'])]:
        root=ET.fromstring(lines[offset+(2 if locale=='en' else 3)])
        slots=[node for node in root.findall(f'{svg}svg') if node.attrib.get('y')=='0']; assert len(slots)==4
        assert [node.find(f'{svg}text').text for node in slots]==expected
        assert '&lt;&amp;&gt;' in lines[offset+(2 if locale=='en' else 3)]
        previous=-1
        for i,slot in enumerate(slots):
            left=float(slot.attrib['x']);width=float(slot.attrib['width']); assert left>=previous and slot.attrib['overflow']=='hidden'
            assert isclose(left, 2+80*i, abs_tol=.001) and float(slot.attrib['height'])<=16
            swatch=slot.find(f'{svg}path' if kind=='line' else f'{svg}rect'); assert swatch is not None
            assert swatch.attrib['stroke' if kind=='line' else 'fill']==['#1769aa','#b33a20','#39783b','#8248a5'][i]
            if kind=='line': assert swatch.attrib.get('stroke-dasharray','')==['','5 3','2 2','8 3 2 3'][i]
            previous=left+width
        assert len([node for node in root.findall(f'{svg}svg') if node.attrib.get('y')=='143'])==3
    (here/'🗑️generated/series-legend-check'/f'{kind}.svg').write_text(lines[offset+2])
print('Python XML verified localized actual-source legend labels, swatches, escaping and nonoverlap')
