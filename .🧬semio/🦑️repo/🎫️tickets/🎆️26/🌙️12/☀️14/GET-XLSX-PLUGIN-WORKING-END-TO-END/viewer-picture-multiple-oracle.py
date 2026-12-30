"""Author and independently check a bounded five-picture drawing."""
from io import BytesIO
from json import loads
from pathlib import Path
from struct import pack
from subprocess import check_output
from zipfile import ZipFile
from xml.etree import ElementTree as ET
from os import environ
from openpyxl import Workbook, load_workbook
from openpyxl.drawing.image import Image

root=Path(__file__).resolve().parents[7]
base=root/'✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🧪️tests/🧫️fixtures'
here=Path(__file__).resolve().parent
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
spec=loads((base/'picture-multiple.json').read_text());payload=(base/'picture-jpeg.jpg').read_bytes()
w=Workbook();sheet=w.active;sheet.title=spec['sheet']
for address in ['B2','D4','F6','H8','J10']:sheet.add_image(Image(BytesIO(payload)),address)
target=base/'picture-multiple.xlsx';w.save(target)
images=load_workbook(target)[spec['sheet']]._images;assert len(images)==5
actual=[{'row':image.anchor._from.row+1,'column':image.anchor._from.col} for image in images]
assert actual[:4]==spec['items'] and actual[4]=={'row':10,'column':9}
with ZipFile(target) as package:
    raw=package.read('xl/drawings/drawing1.xml')
    assert all(package.read(f'xl/media/image{i}.jpeg')==payload for i in range(1,6))
drawing=ET.fromstring(raw);ns={'x':'http://schemas.openxmlformats.org/drawingml/2006/spreadsheetDrawing'}
assert len(drawing.findall('x:oneCellAnchor',ns))==5
path=here/'🗑️generated/picture-multiple/drawing.bin';path.write_bytes(encode(drawing))
lines=check_output([here/'🗑️generated/picture-multiple/parser',path],text=True,env={**environ,'PICTURE_EXPECT_MULTIPLE':'1'}).splitlines()
assert lines==[f"{item['row']}|{item['column']}" for item in spec['items']]
print('openpyxl five-picture workbook and actual-source bounded order agree')
