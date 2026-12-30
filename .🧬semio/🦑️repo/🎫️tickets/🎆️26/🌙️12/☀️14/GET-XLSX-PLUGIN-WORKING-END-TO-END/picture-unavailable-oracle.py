"""Verify unavailable picture relationships against an independently authored workbook."""
from json import loads
from os import environ
from pathlib import Path
from struct import pack
from subprocess import check_output
from zipfile import ZipFile,ZIP_DEFLATED
from xml.etree import ElementTree as ET
from openpyxl import load_workbook
here=Path(__file__).resolve().parent
fixtures=here.parents[6]/'✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🧪️tests/🧫️fixtures'
spec=loads((fixtures/'picture-unavailable.json').read_text());source=fixtures/'picture-two-cell.xlsx';target=fixtures/'picture-unavailable.xlsx'
w=load_workbook(source);assert len(w[spec['sheet']]._images)==1
with ZipFile(source) as source_zip, ZipFile(target,'w',ZIP_DEFLATED) as result:
 for part in source_zip.infolist():
  data=source_zip.read(part.filename)
  if part.filename=='xl/drawings/_rels/drawing1.xml.rels':
   rels=ET.fromstring(data);assert len(rels)==1 and rels[0].attrib['Id']=='rId1';rels.remove(rels[0]);data=ET.tostring(rels)
  result.writestr(part,data)
with ZipFile(target) as package:
 assert not list(ET.fromstring(package.read('xl/drawings/_rels/drawing1.xml.rels')))
 drawing=ET.fromstring(package.read('xl/drawings/drawing1.xml'))
 assert drawing.find('.//{http://schemas.openxmlformats.org/drawingml/2006/spreadsheetDrawing}pic') is not None

def text(s):
 b=s.encode();return pack('<I',len(b))+b
def encode(n):
 attrs=b''.join(text(k.rsplit('}',1)[-1])+text(v) for k,v in n.attrib.items());children=[]
 if n.text:children.append(b'\x01'+text(n.text))
 for child in n:
  children.append(encode(child))
  if child.tail:children.append(b'\x01'+text(child.tail))
 return b'\x00'+text(n.tag.rsplit('}',1)[-1])+pack('<I',len(n.attrib))+attrs+pack('<I',len(children))+b''.join(children)
path=here/'🗑️generated/picture-anchor/unavailable.bin';path.write_bytes(encode(drawing))
for case in spec['cases']:
 lines=check_output([here/'🗑️generated/picture-anchor/probe',path],text=True,env={**environ,'PICTURE_UNAVAILABLE':case}).splitlines()
 assert lines==[spec['captions']['en'],spec['captions']['de']],(case,lines)
print('openpyxl source, OOXML missing relationship, and actual-source localized fallback agree for four cases')
