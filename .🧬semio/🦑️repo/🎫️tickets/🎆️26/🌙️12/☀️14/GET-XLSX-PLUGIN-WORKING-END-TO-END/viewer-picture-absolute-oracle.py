"""Independently author and reload a drawing with an absolute image anchor."""
from io import BytesIO
from json import loads
from struct import pack
from subprocess import check_output
from pathlib import Path
from zipfile import ZipFile
from xml.etree import ElementTree as ET
import os
from openpyxl import Workbook, load_workbook
from openpyxl.drawing.image import Image
from openpyxl.drawing.spreadsheet_drawing import AbsoluteAnchor, XDRPoint2D, XDRPositiveSize2D
root=Path(__file__).resolve().parents[7]
base=root/'✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🧪️tests/🧫️fixtures'
spec=loads((base/'picture-absolute.json').read_text())
w=Workbook();s=w.active;s.title=spec['sheet'];image=Image(BytesIO((base/'picture-jpeg.jpg').read_bytes()))
image.anchor=AbsoluteAnchor(pos=XDRPoint2D(x=spec['xEmu'],y=spec['yEmu']),ext=XDRPositiveSize2D(cx=spec['widthEmu'],cy=spec['heightEmu']))
s.add_image(image);target=Path(__file__).parent/'🗑️generated/picture-anchor/absolute.xlsx';w.save(target)
a=load_workbook(target)[spec['sheet']]._images[0].anchor
assert (a.pos.x,a.pos.y,a.ext.cx,a.ext.cy)==tuple(spec[k] for k in ('xEmu','yEmu','widthEmu','heightEmu'))
with ZipFile(target) as package: drawing=ET.fromstring(package.read('xl/drawings/drawing1.xml'))
def string(value):
 value=value.encode();return pack('<I',len(value))+value
def local(value): return value.rsplit('}',1)[-1]
def encode(element):
 attrs=b''.join(string(local(k))+string(v) for k,v in element.attrib.items()); children=[]
 if element.text: children.append(b'\x01'+string(element.text))
 for child in element:
  children.append(encode(child))
  if child.tail: children.append(b'\x01'+string(child.tail))
 return b'\x00'+string(local(element.tag))+pack('<I',len(element.attrib))+attrs+pack('<I',len(children))+b''.join(children)
here=Path(__file__).parent; binary=here/'🗑️generated/picture-anchor/absolute.bin';binary.write_bytes(encode(drawing))
lines=check_output([here/'🗑️generated/picture-anchor/probe',binary],text=True,env={**os.environ,'PICTURE_ABSOLUTE':'1'}).splitlines()
assert lines==[spec['captions']['en'],spec['captions']['de']],lines
print('openpyxl absolute image anchor and localized actual-source previews agree')
