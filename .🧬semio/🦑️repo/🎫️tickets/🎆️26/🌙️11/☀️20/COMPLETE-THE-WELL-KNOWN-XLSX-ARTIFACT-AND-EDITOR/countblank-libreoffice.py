import json
import subprocess
import tempfile
import zipfile
from pathlib import Path
from xml.etree import ElementTree as ET
from xml.sax.saxutils import escape

root = Path(__file__).resolve().parents[7]
fixture = root / '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🧮️formula-recalculation/📊️countblank.json'
case = json.loads(fixture.read_text())['cases'][0]
out = Path(__file__).parent / '🗑️generated' / 'countblank-oracle'
out.mkdir(parents=True, exist_ok=True)
source = out / 'source.xlsx'
result = out / 'result'
result.mkdir(exist_ok=True)
rows = {}
for address, value in case['sheets'][0]['cells'].items():
    row = int(''.join(c for c in address if c.isdigit()))
    if isinstance(value, bool): body = f'<c r="{address}" t="b"><v>{int(value)}</v></c>'
    elif isinstance(value, (int, float)): body = f'<c r="{address}"><v>{value}</v></c>'
    elif value.startswith('='): body = f'<c r="{address}"><f>{escape(value[1:])}</f></c>'
    else: body = f'<c r="{address}" t="inlineStr"><is><t>{escape(value)}</t></is></c>'
    rows.setdefault(row, []).append(body)
worksheet = '<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData>' + ''.join(f'<row r="{r}">{"".join(cells)}</row>' for r, cells in sorted(rows.items())) + '</sheetData></worksheet>'
files = {
    '[Content_Types].xml': '<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/></Types>',
    '_rels/.rels': '<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/></Relationships>',
    'xl/workbook.xml': '<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="S" sheetId="1" r:id="rId1"/></sheets><calcPr calcMode="auto" fullCalcOnLoad="1"/></workbook>',
    'xl/_rels/workbook.xml.rels': '<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/></Relationships>',
    'xl/worksheets/sheet1.xml': worksheet,
}
with zipfile.ZipFile(source, 'w', zipfile.ZIP_DEFLATED) as archive:
    for name, content in files.items(): archive.writestr(name, content)
with tempfile.TemporaryDirectory(dir=out) as profile:
    subprocess.run(['soffice', '-env:UserInstallation=' + Path(profile).as_uri(), '--headless', '--convert-to', 'xlsx', '--outdir', str(result), str(source)], check=True)
with zipfile.ZipFile(result / source.name) as archive:
    xml = ET.fromstring(archive.read('xl/worksheets/sheet1.xml'))
    ns = {'x': 'http://schemas.openxmlformats.org/spreadsheetml/2006/main'}
    actual = {cell.attrib['r']: float(cell.find('x:v', ns).text) for cell in xml.findall('.//x:c', ns) if cell.attrib['r'] in ('B1', 'B2', 'B3')}
expected = {key.split('!')[1]: value for key, value in case['expected'].items()}
assert actual == expected, (actual, expected)
print(actual)
