"""📚 Derive small and wide shared-string workbooks from the accepted budget fixture."""
from pathlib import Path
from xml.etree import ElementTree as ET
from zipfile import ZIP_DEFLATED, ZipFile

import openpyxl

out = Path(__file__).parent / '🗑️generated' / 'wide-strings'
out.mkdir(parents=True, exist_ok=True)
template = out / 'accepted-budget.xlsx'
main = 'http://schemas.openxmlformats.org/spreadsheetml/2006/main'
with ZipFile(template) as z: original = {name: z.read(name) for name in z.namelist()}
for count, filename in [(16, 'small-strings.xlsx'), (16384, 'wide-strings.xlsx')]:
 parts = original.copy()
 shared = parts['xl/sharedStrings.xml'].decode()
 original_values = [e.find(f'{{{main}}}t').text for e in ET.fromstring(shared)]
 assert len(original_values) == 7
 extra = ''.join(f'<si><t>wide-{i:05d}</t></si>' for i in range(7, count))
 shared = shared.replace('uniqueCount="7"', f'uniqueCount="{count}"').replace('</sst>', extra + '</sst>')
 parts['xl/sharedStrings.xml'] = shared.encode()
 sheet = parts['xl/worksheets/sheet1.xml'].decode()
 before = '<c r="A1" s="1" t="s"><v>0</v></c>'
 assert sheet.count(before) == 1
 parts['xl/worksheets/sheet1.xml'] = sheet.replace(before, f'<c r="A1" s="1" t="s"><v>{count - 1}</v></c>').encode()
 parts['xl/workbook.xml'] = parts['xl/workbook.xml'].replace(b'name="Data"', b'name="Wide"')
 path = out / filename
 with ZipFile(path, 'w', compression=ZIP_DEFLATED) as z:
  for name, value in parts.items(): z.writestr(name, value)
 with ZipFile(path) as z:
  values = [e.find(f'{{{main}}}t').text for e in ET.fromstring(z.read('xl/sharedStrings.xml'))]
  assert len(values) == len(set(values)) == count
 book = openpyxl.load_workbook(path, read_only=True)
 assert book.sheetnames == ['Wide', 'Notes'] and book['Wide']['A1'].value == f'wide-{count - 1:05d}'
 book.close()
 print(f'openpyxl {openpyxl.__version__}: {count} unique strings, Wide!A1=wide-{count - 1:05d}; {path}')
