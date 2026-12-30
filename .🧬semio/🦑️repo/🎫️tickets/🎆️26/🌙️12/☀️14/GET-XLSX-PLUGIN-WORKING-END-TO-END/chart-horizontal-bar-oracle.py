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

spec = loads((fixtures / 'horizontal-bar.json').read_text())
for reversed_axis in [False, True]:
    w = load_workbook(fixtures / 'column-categories.xlsx')
    chart = w[spec['sheet']]._charts[0]
    chart.ser = chart.ser[:1]
    chart.type = 'bar'
    chart.grouping = 'clustered'
    chart.x_axis.axPos = 'l'
    chart.y_axis.axPos = 'b'
    chart.y_axis.scaling.orientation = 'maxMin' if reversed_axis else 'minMax'
    target = fixtures / ('horizontal-bar-reversed.xlsx' if reversed_axis else 'horizontal-bar.xlsx')
    w.save(target)
    loaded = load_workbook(target)[spec['sheet']]._charts[0]
    assert loaded.type == 'bar' and loaded.grouping == 'clustered' and len(loaded.ser) == 1
    assert loaded.y_axis.scaling.orientation == ('maxMin' if reversed_axis else 'minMax')
    series = loaded.ser[0]
    values = [float(point.v) for point in series.val.numRef.numCache.pt]
    labels = [point.v for point in series.cat.strRef.strCache.pt]
    assert values == spec['chart']['values'] and labels == spec['chart']['categories']
    with ZipFile(target) as package:
        raw = package.read('xl/charts/chart1.xml')
    root = ET.fromstring(raw);ns='{http://schemas.openxmlformats.org/drawingml/2006/chart}'
    assert root.find(f'.//{ns}barDir').attrib['val'] == 'bar'
    path = here/'🗑️generated/bar'/('reverse.bin' if reversed_axis else 'normal.bin');path.write_bytes(encode(root))
    lines=check_output([here/'🗑️generated/bar/parser',path],text=True,env={**environ,'CHART_LABEL_SVG':'1'}).splitlines()
    expected=spec['reversed'] if reversed_axis else spec
    assert lines[:2] == [expected['captions']['en'],expected['captions']['de']]
    low,high=min(0,*values),max(0,*values)
    project=lambda value: 100+200*(value-low)/(high-low)
    project2=lambda value: 400-project(value) if reversed_axis else project(value)
    baseline=project2(0);assert abs(baseline-expected['baseline']) < 0.001
    for markup in lines[2:4]:
        svg=ET.fromstring(markup);ns2='{http://www.w3.org/2000/svg}'
        bars=svg.findall(f'{ns2}rect')[1:];assert len(bars)==len(values)
        slots=svg.findall(f'{ns2}svg');assert [slot.find(f'{ns2}text').text for slot in slots]==labels
        for index,(bar,value,recorded,slot) in enumerate(zip(bars,values,expected['bars'],slots)):
            y=140-120*(index+1)/len(values)+36/len(values)
            actual={key:float(bar.attrib[key]) for key in ['x','y','width','height']}
            calculated={'x':min(project2(value),baseline),'y':y,'width':abs(project2(value)-baseline),'height':48/len(values)}
            assert all(abs(actual[key]-calculated[key])<0.001 and abs(actual[key]-recorded[key])<0.001 for key in actual)
            assert abs(float(slot.attrib['y'])-(140-120*(index+1)/len(values)))<0.001
print('openpyxl bar categories and actual-source horizontal geometry agree')
