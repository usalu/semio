"""Compare retained metadata discovery with independent XML and integer parsing."""
from json import loads
from pathlib import Path
from struct import pack,calcsize
from subprocess import check_output
from xml.dom import minidom, Node
from io import BytesIO
from zipfile import ZipFile
from openpyxl import Workbook
from openpyxl.workbook.defined_name import DefinedName
here=Path(__file__).resolve().parent
fixture=here.parents[6]/'✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/📘️workbook-selection/🧪️tests/append-metadata.json'
def word(n):return pack('<I',n)
def text(s):
 b=s.encode();return word(len(b))+b
def encode(n):
 if n.nodeType!=Node.ELEMENT_NODE:return b'\x01'+text(n.toxml())
 attrs=[n.attributes.item(i) for i in range(n.attributes.length)];children=list(n.childNodes)
 return b'\x00'+text(n.tagName)+word(len(attrs))+b''.join(text(a.name)+text(a.value) for a in attrs)+word(len(children))+b''.join(map(encode,children))
def reference(root,ns,count):
 found=[];maximum=2**(8*calcsize('P'))-1
 for ci,container in enumerate(root.childNodes):
  if container.nodeType!=Node.ELEMENT_NODE or container.namespaceURI!=ns or container.localName not in ('bookViews','definedNames'):continue
  for ii,item in enumerate(container.childNodes):
   if item.nodeType!=Node.ELEMENT_NODE or item.namespaceURI!=ns or (container.localName,item.localName) not in [('bookViews','workbookView'),('definedNames','definedName')]:continue
   for ai in range(item.attributes.length):
    a=item.attributes.item(ai);kind={'localSheetId':'DefinedName'} if container.localName=='definedNames' else {'activeTab':'ActiveTab','firstSheet':'FirstSheet'}
    if a.name not in kind:continue
    raw=a.value;digits=raw[1:] if raw.startswith('+') else raw
    if not digits or not all('0'<=c<='9' for c in digits):return found+['ERROR:invalid workbook sheet index']
    # Strip leading zeros before conversion to avoid Python's unrelated digit-count limit.
    number=int(digits.lstrip('0') or '0')
    if number>maximum:return found+['ERROR:invalid workbook sheet index']
    if kind[a.name]=='DefinedName' and number>=count:return found+['ERROR:defined-name sheet index is outside the workbook']
    found.append(f'{ci},{ii},{ai},{kind[a.name]},{number}')
 return found
def check(xml,ns,count):
 root=minidom.parseString(xml).documentElement;expected=';'.join(reference(root,ns,count));raw=word(count)+text(ns)+encode(root)
 actual=check_output([here/'🗑️generated/append-metadata-probe'],input=raw).decode().splitlines();assert actual==[expected]*4,(actual,expected)
cases=loads(fixture.read_text())
for case in cases:
 root=minidom.parseString(case['xml']).documentElement
 assert reference(root,case['namespace'],case['count'])==case['expected']
 check(case['xml'],case['namespace'],case['count'])
w=Workbook();w.active.title='First';w.create_sheet('Second');w.defined_names.add(DefinedName('Scoped',attr_text='First!$A$1',localSheetId=0));w.views[0].activeTab=1;w.views[0].firstSheet=0
buf=BytesIO();w.save(buf)
with ZipFile(buf) as package: xml=package.read('xl/workbook.xml')
check(xml,'http://schemas.openxmlformats.org/spreadsheetml/2006/main',2)
print(f'actual source agrees with {len(cases)} neutral XML cases and an openpyxl workbook across four grants')
