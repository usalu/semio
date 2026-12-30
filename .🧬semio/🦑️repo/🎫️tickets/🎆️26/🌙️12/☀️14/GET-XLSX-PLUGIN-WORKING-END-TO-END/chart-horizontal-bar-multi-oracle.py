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

spec = loads((fixtures / 'horizontal-bar-multi.json').read_text())
for reversed_axis in [False, True]:
    w = load_workbook(fixtures / 'column-categories.xlsx')
    chart = w[spec['sheet']]._charts[0]
    chart.type='bar';chart.grouping='clustered';chart.x_axis.axPos='l';chart.y_axis.axPos='b'
    chart.y_axis.scaling.orientation='maxMin' if reversed_axis else 'minMax'
    target=fixtures/('horizontal-bar-multi-reversed.xlsx' if reversed_axis else 'horizontal-bar-multi.xlsx');w.save(target)
    loaded=load_workbook(target)[spec['sheet']]._charts[0]
    assert loaded.type=='bar' and len(loaded.ser)==2
    assert loaded.y_axis.scaling.orientation==('maxMin' if reversed_axis else 'minMax')
    series_values=[[float(point.v) for point in series.val.numRef.numCache.pt] for series in loaded.ser]
    assert series_values == [spec['chart']['values'], *spec['chart']['additionalSeries']]
    labels=[point.v for point in loaded.ser[0].cat.strRef.strCache.pt]
    assert labels==spec['chart']['categories']
    assert [point.v for point in loaded.ser[1].cat.strRef.strCache.pt]==labels
    with ZipFile(target) as package:
        raw=package.read('xl/charts/chart1.xml')
    path=here/'🗑️generated/bar-multi'/('reverse.bin' if reversed_axis else 'normal.bin');path.write_bytes(encode(ET.fromstring(raw)))
    lines=check_output([here/'🗑️generated/bar-multi/parser',path],text=True,env={**environ,'CHART_LABEL_SVG':'1'}).splitlines()
    expected=spec['reversed'] if reversed_axis else spec
    assert lines[:2]==[expected['captions']['en'],expected['captions']['de']]
    values=[v for series in series_values for v in series];low,high=min(0,*values),max(0,*values)
    project=lambda value:100+200*(value-low)/(high-low)
    project2=lambda value:400-project(value) if reversed_axis else project(value)
    baseline=project2(0);assert abs(baseline-expected['baseline'])<0.001
    step=120/len(labels);group=step*len(series_values)/(len(series_values)+1.5);height=group/len(series_values)
    for markup in lines[2:4]:
        svg=ET.fromstring(markup);ns='{http://www.w3.org/2000/svg}'
        bars=svg.findall(f'{ns}rect')[1:];assert len(bars)==len(values)
        slots=[slot for slot in svg.findall(f'{ns}svg') if slot.attrib.get('width')=='96']
        assert [slot.find(f'{ns}text').text for slot in slots]==labels
        for item,(bar,value,recorded) in enumerate(zip(bars,values,expected['bars'])):
            series,index=divmod(item,len(labels))
            y=140-step*(index+1)+(step-group)/2+height*(len(series_values)-series-1)
            actual={key:float(bar.attrib[key]) for key in ['x','y','width','height']}
            calculated={'x':min(project2(value),baseline),'y':y,'width':abs(project2(value)-baseline),'height':height}
            assert all(abs(actual[key]-calculated[key])<0.001 and abs(actual[key]-recorded[key])<0.001 for key in actual)
            assert bar.attrib['fill']==['#1769aa','#b33a20'][series]
        legend=[slot.find(f'{ns}text').text for slot in svg.findall(f'{ns}svg') if slot.attrib.get('width')!='96']
        assert len(legend)==2
print('openpyxl aligned multi-series caches and actual-source horizontal geometry agree')
