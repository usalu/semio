"""Author and independently reload exact two-cell picture anchors."""
from io import BytesIO
from json import loads
from struct import pack
from subprocess import check_output
from pathlib import Path
from openpyxl import Workbook, load_workbook
from openpyxl.drawing.image import Image
from openpyxl.drawing.geometry import Transform2D
import os
from zipfile import ZipFile
from xml.etree import ElementTree as ET

root = Path(__file__).resolve().parents[7]
base = root / '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🧪️tests/🧫️fixtures'
spec = loads((base / 'picture-transform.json').read_text())
w=load_workbook(base/'picture-two-cell.xlsx'); sheet=w['Data']; image=sheet._images[0]
image.anchor.pic.spPr.xfrm=Transform2D(rot=spec['rotation'],flipH=spec['flipH'])
target=Path(__file__).parent/'🗑️generated/picture-anchor/transform.xlsx';w.save(target)
a=load_workbook(target)['Data']._images[0].anchor.pic.spPr.xfrm
assert (a.rot,a.flipH)==(spec['rotation'],spec['flipH'])
with ZipFile(target) as package: raw=package.read('xl/drawings/drawing1.xml')
drawing=ET.fromstring(raw); main='{http://schemas.openxmlformats.org/drawingml/2006/main}'
assert drawing.find(f'.//{main}xfrm').attrib['rot']==str(spec['rotation'])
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
path=here/'🗑️generated/picture-anchor/transform-drawing.bin';path.write_bytes(encode(drawing))
lines=check_output([here/'🗑️generated/picture-anchor/probe',path],text=True,env={**os.environ,'PICTURE_TRANSFORM':'1'}).splitlines()
assert lines == [spec['captions']['en'],spec['captions']['de']], lines
print('openpyxl rotated and flipped picture and actual-source localized disclosures agree')
