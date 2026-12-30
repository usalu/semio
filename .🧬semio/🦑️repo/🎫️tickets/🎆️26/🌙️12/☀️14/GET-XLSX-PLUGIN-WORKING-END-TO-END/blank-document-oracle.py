"""Check actual-source blank documents against independent XML parsing and openpyxl."""
from io import BytesIO
from json import loads
from pathlib import Path
from subprocess import check_output
from zipfile import ZipFile
from xml.etree import ElementTree as ET
from openpyxl import Workbook
here=Path(__file__).resolve().parent
fixture=here.parents[6]/'✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/📚️worksheet-name/🧪️tests/blank-document.json'
cases=loads(fixture.read_text());lines=check_output([here/'🗑️generated/blank-document-probe'],text=True).splitlines()
assert len(lines)==len(cases)
for case,xml in zip(cases,lines):
 root=ET.fromstring(xml);assert root.tag=='{'+case['namespace']+'}'+case['root'];assert len(root)==1;assert root[0].tag=='{'+case['namespace']+'}'+case['child'];assert len(root[0])==0;assert not root.attrib and not root[0].attrib
w=Workbook();buff=BytesIO();w.save(buff)
with ZipFile(buff) as package:root=ET.fromstring(package.read('xl/worksheets/sheet1.xml'))
ns=cases[0]['namespace'];assert root.tag=='{'+ns+'}worksheet';data=root.find('{'+ns+'}sheetData');assert data is not None and len(data)==0
print('actual-source blank worksheet matches independent XML structure and openpyxl blank sheet')
