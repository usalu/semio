"""🧮 Create an independently authored merged-cell vacancy witness."""
import sys
from pathlib import Path
from xml.etree import ElementTree as ET
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

root = Path(__file__).parent
sys.path.insert(0, str(root / '🗑️generated' / 'openpyxl'))
from openpyxl import load_workbook
from openpyxl.worksheet.formula import ArrayFormula

fixtures = Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🧮️array-creation')
book = load_workbook(fixtures / 'vacant.xlsx')
sheet = book['Sheet1']
sheet.merge_cells('B2:B4')
try:
    sheet['B3'] = ArrayFormula('B3:B4', '=A2:A3*3')
    raise AssertionError('merged follower unexpectedly accepted')
except AttributeError:
    pass
out = root / '🗑️generated' / 'array-create-merged.xlsx'
book.save(out)
with ZipFile(out) as archive:
    parts = [(name, archive.read(name)) for name in sorted(archive.namelist())]
with ZipFile(out, 'w') as archive:
    for name, data in parts:
        info = ZipInfo(name, (1980, 1, 1, 0, 0, 0))
        info.compress_type = ZIP_DEFLATED
        archive.writestr(info, data)
with ZipFile(out) as archive:
    xml = ET.fromstring(archive.read('xl/worksheets/sheet1.xml'))
ns = {'s': 'http://schemas.openxmlformats.org/spreadsheetml/2006/main'}
assert xml.find('s:mergeCells/s:mergeCell', ns).get('ref') == 'B2:B4'
assert not any(c.get('r', '').startswith('B') for c in xml.findall('.//s:c', ns))
print('openpyxl merged follower refused; merged range has no physical cells')
