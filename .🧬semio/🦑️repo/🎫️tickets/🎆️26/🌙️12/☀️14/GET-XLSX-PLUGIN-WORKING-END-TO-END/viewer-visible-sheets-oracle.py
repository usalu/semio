"""Check physical worksheet visibility and saved tab against openpyxl and the live Rust resolver."""
from json import loads
from pathlib import Path
from subprocess import check_output
from zipfile import ZipFile
from xml.etree import ElementTree as ET
from openpyxl import Workbook, load_workbook
here=Path(__file__).resolve().parent
root=here.parents[6]
base=root/'✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/📌️worksheet-pin'
fixture=loads((base/'🧪️tests/🧫️fixtures/viewer-visible-sheets.json').read_text())
w=Workbook();w.remove(w.active)
for item in fixture['sheets']:
    sheet=w.create_sheet(item['name']);sheet.sheet_state=item['state']
w.active=fixture['activeIndex']
target=here/'🗑️generated/viewer-visible-sheets.xlsx';w.save(target)
read=load_workbook(target)
assert [(s.title,s.sheet_state) for s in read.worksheets]==[(s['name'],s['state']) for s in fixture['sheets']]
assert read.index(read.active)==fixture['activeIndex']
with ZipFile(target) as package: workbook=ET.fromstring(package.read('xl/workbook.xml'))
ns={'m':'http://schemas.openxmlformats.org/spreadsheetml/2006/main','r':'http://schemas.openxmlformats.org/officeDocument/2006/relationships'}
sheets=workbook.findall('m:sheets/m:sheet',ns)
assert [s.attrib['{'+ns['r']+'}id'] for s in sheets]==[s['id'] for s in fixture['sheets']]
assert int(workbook.find('m:bookViews/m:workbookView',ns).attrib['activeTab'])==fixture['activeIndex']
lines=check_output([here/'🗑️generated/viewer-visible-probe'],text=True).splitlines()
visible=[i for i,s in enumerate(read.worksheets) if s.sheet_state=='visible']
assert lines[0]==','.join(map(str,visible))
assert [int(line) for line in lines[1:]]==[case['expected'] for case in fixture['cases']]
print('openpyxl physical sheet visibility and actual-source viewer selection agree')
