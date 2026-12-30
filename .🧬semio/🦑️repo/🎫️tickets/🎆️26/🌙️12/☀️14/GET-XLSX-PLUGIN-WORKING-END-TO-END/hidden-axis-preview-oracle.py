from io import BytesIO
from zipfile import ZipFile
from lxml import etree
from openpyxl import Workbook,load_workbook
b=Workbook();s=b.active;s['A1']='visible';s['A2']='hidden row';s['B1']='hidden column';s.row_dimensions[2].hidden=True;s.column_dimensions['B'].hidden=True
out=BytesIO();b.save(out);out.seek(0)
with ZipFile(out) as z:
 root=etree.fromstring(z.read('xl/worksheets/sheet1.xml'));ns={'s':'http://schemas.openxmlformats.org/spreadsheetml/2006/main'}
 assert root.xpath('s:sheetData/s:row[@r="2"]/@hidden',namespaces=ns)==['1']
 assert root.xpath('s:cols/s:col[@min="2"]/@hidden',namespaces=ns)==['1']
out.seek(0);r=load_workbook(out).active
assert r.row_dimensions[2].hidden and r.column_dimensions['B'].hidden
assert (r['A2'].value,r['B1'].value)==('hidden row','hidden column')
print('hidden row and column retained with contents')

import json
from pathlib import Path
fixture=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/💡️inferences/📘️workbook/hidden-axis-fixtures.json')
for case in json.loads(fixture.read_text()):
 mask=bytearray([case['defaultHidden']])*case['extent']
 for start,end,hidden in case['intervals']:mask[start:end]=bytes([hidden])*(end-start)
 visible=[i for i,hidden in enumerate(mask) if not hidden]
 assert visible==case['visible'],case['id']
 print(case['id'])
