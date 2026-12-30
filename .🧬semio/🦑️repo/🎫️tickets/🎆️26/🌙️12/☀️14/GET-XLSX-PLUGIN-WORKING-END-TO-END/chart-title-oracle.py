"""Verify authored openpyxl chart titles against the actual-source preview."""
from json import loads
from os import environ
from pathlib import Path
from struct import pack
from subprocess import check_output
from zipfile import ZipFile
from xml.etree import ElementTree as ET
from openpyxl import load_workbook
from openpyxl.chart.title import Title
from openpyxl.chart.text import Text
from openpyxl.chart.data_source import StrRef, StrData, StrVal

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

spec=loads((fixtures/'chart-title.json').read_text())
for variant in ('rich', 'cached', 'uncached'):
    w=load_workbook(fixtures/'horizontal-bar.xlsx');chart=w[spec['sheet']]._charts[0]
    if variant == 'rich':
        chart.title=spec['title']['text']
    else:
        cache=StrData(ptCount=1,pt=[StrVal(idx=0,v=spec['title']['text'])]) if variant == 'cached' else None
        chart.title=Title(tx=Text(strRef=StrRef(f="'{spec['sheet']}'!$A$1",strCache=cache)))
    target=fixtures/('chart-title.xlsx' if variant == 'rich' else f'chart-title-{variant}.xlsx');w.save(target)
    loaded=load_workbook(target)[spec['sheet']]._charts[0]
    if variant == 'rich': assert loaded.title.tx.rich.p[0].r[0].t==spec['title']['text']
    elif variant == 'cached': assert loaded.title.tx.strRef.strCache.pt[0].v==spec['title']['text']
    else: assert loaded.title.tx.strRef.strCache is None
    with ZipFile(target) as package: raw=package.read('xl/charts/chart1.xml')
    xml=ET.fromstring(raw);ns={'c':'http://schemas.openxmlformats.org/drawingml/2006/chart','a':'http://schemas.openxmlformats.org/drawingml/2006/main'}
    if variant == 'rich': assert xml.find('.//c:title/c:tx/c:rich/a:p/a:r/a:t',ns).text==spec['title']['text']
    elif variant == 'cached': assert xml.find('.//c:title/c:tx/c:strRef/c:strCache/c:pt/c:v',ns).text==spec['title']['text']
    else: assert xml.find('.//c:title/c:tx/c:strRef/c:strCache',ns) is None
    path=here/'🗑️generated/chart-title/chart.bin';path.write_bytes(encode(xml))
    lines=check_output([here/'🗑️generated/chart-title/parser',path],text=True,env={**environ,'CHART_LABEL_SVG':'1'}).splitlines()
    expected=spec['unavailableCaptions'] if variant == 'uncached' else spec['captions']
    assert lines[:2]==[expected['en'],expected['de']], (variant,lines[:2],expected)
    for svg in lines[2:4]:
        parsed=ET.fromstring(svg);assert spec['title']['text'] not in ''.join(parsed.itertext())
print('openpyxl rich, cached, and unresolved titles agree with actual-source localized previews')
