"""Author and independently reload exact two-cell picture anchors."""
from io import BytesIO
from json import loads
from struct import pack
from subprocess import check_output
from pathlib import Path
from openpyxl import Workbook, load_workbook
from openpyxl.drawing.image import Image
from openpyxl.drawing.spreadsheet_drawing import AnchorMarker, TwoCellAnchor
from zipfile import ZipFile
from xml.etree import ElementTree as ET

root = Path(__file__).resolve().parents[7]
base = root / '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🧪️tests/🧫️fixtures'
spec = loads((base / 'picture-two-cell.json').read_text())
w=Workbook(); sheet=w.active;sheet.title=spec['sheet'];sheet.freeze_panes=spec['frozen']
image=Image(BytesIO((base / 'picture-jpeg.jpg').read_bytes()))
def marker(value):
    return AnchorMarker(col=value['column'], colOff=value['columnOffsetEmu'], row=value['row']-1, rowOff=value['rowOffsetEmu'])
image.anchor=TwoCellAnchor(_from=marker(spec['start']), to=marker(spec['end']))
sheet.add_image(image);target=Path(__file__).parent/'🗑️generated/picture-anchor/two-cell.xlsx';w.save(target)
loaded=load_workbook(target)[spec['sheet']];anchor=loaded._images[0].anchor
for actual, expected in [(anchor._from,spec['start']),(anchor.to,spec['end'])]:
    assert (actual.row+1,actual.col,actual.colOff,actual.rowOff)==(expected['row'],expected['column'],expected['columnOffsetEmu'],expected['rowOffsetEmu'])
assert loaded.freeze_panes==spec['frozen']
with ZipFile(target) as package:
    raw=package.read('xl/drawings/drawing1.xml')
ns={'x':'http://schemas.openxmlformats.org/drawingml/2006/spreadsheetDrawing'}
drawing=ET.fromstring(raw);assert drawing.find('.//x:twoCellAnchor/x:to/x:col',ns).text=='6'
def string(value):
    value=value.encode('utf8');return pack('<I',len(value))+value
def local(value):
    return value.rsplit('}',1)[-1]
def encode(element):
    attrs=b''.join(string(local(k))+string(v) for k,v in element.attrib.items())
    children=[]
    if element.text: children.append(b'\x01'+string(element.text))
    for child in element:
        children.append(encode(child))
        if child.tail: children.append(b'\x01'+string(child.tail))
    return b'\x00'+string(local(element.tag))+pack('<I',len(element.attrib))+attrs+pack('<I',len(children))+b''.join(children)
here=Path(__file__).resolve().parent
path=here/'🗑️generated/picture-anchor/drawing.bin';path.write_bytes(encode(drawing))
lines=check_output([here/'🗑️generated/picture-anchor/probe',path],text=True).splitlines()
assert lines == [spec['captions']['en'],spec['captions']['de']], lines
print('openpyxl and actual-source localized frozen-sheet picture anchors agree')
