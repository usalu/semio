import json, zipfile
from io import BytesIO
from pathlib import Path
import openpyxl
p=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/📘️workbook-selection/🧪️tests/worksheet-cells.json')
f=json.loads(p.read_text()); initial=BytesIO();openpyxl.Workbook().save(initial); output=BytesIO()
with zipfile.ZipFile(initial) as source,zipfile.ZipFile(output,'w') as dest:
 for item in source.infolist():dest.writestr(item,f['worksheet'].encode() if item.filename=='xl/worksheets/sheet1.xml' else source.read(item.filename))
book=openpyxl.load_workbook(output,data_only=True);sheet=book.active
assert [(cell.coordinate,cell.value) for row in sheet for cell in row if cell.value is not None]==[(c['address'],c['value']) for c in f['cells']]
print('openpyxl matched all three authored cell coordinates and values')
