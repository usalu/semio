import json, math
from io import BytesIO
from pathlib import Path
from zipfile import ZipFile
from lxml import etree
from openpyxl import Workbook, load_workbook
from openpyxl.utils.datetime import from_ISO8601, to_excel, WINDOWS_EPOCH, MAC_EPOCH
p=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🗣️vocabulary/📅️iso-date/🧪️tests/cases.json')
cases=[c for c in json.loads(p.read_text())['cases'] if 'kind' in c]
for epoch,key in [(WINDOWS_EPOCH,'serial1900'),(MAC_EPOCH,'serial1904')]:
 book=Workbook();book.iso_dates=True;book.epoch=epoch
 for row,case in enumerate(cases,1):
  value=from_ISO8601(case['text']);assert math.isclose(to_excel(value,epoch),case[key],rel_tol=0,abs_tol=1e-10),case
  book.active.cell(row,1,value)
 stream=BytesIO();book.save(stream)
 with ZipFile(stream) as archive:
  root=etree.fromstring(archive.read('xl/worksheets/sheet1.xml'));ns={'s':'http://schemas.openxmlformats.org/spreadsheetml/2006/main'}
  cells=root.xpath('./s:sheetData/s:row/s:c',namespaces=ns)
  assert len(cells)==len(cases)
  for cell,case in zip(cells,cases):
   assert cell.get('t')=='d',(case,cell.get('t'))
   assert from_ISO8601(cell.xpath('string(s:v)',namespaces=ns))==from_ISO8601(case['text']),case
 stream.seek(0);reopened=load_workbook(stream);assert reopened.epoch==epoch
 for row,case in enumerate(cases,1):assert reopened.active.cell(row,1).value==from_ISO8601(case['text']),case
print('openpyxl and lxml matched ISO authored cells and serials for both epochs')
