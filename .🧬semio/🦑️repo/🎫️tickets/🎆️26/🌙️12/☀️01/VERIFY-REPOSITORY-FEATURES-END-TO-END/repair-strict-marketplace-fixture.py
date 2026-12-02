"""🛠️ Create and verify a fixture-specific Strict marketplace schema repair."""
from collections import Counter
from decimal import Decimal
from hashlib import sha256
from pathlib import Path
import re
import subprocess
import xml.etree.ElementTree as ET
from zipfile import ZipFile

root = Path(__file__).parent
source = next(Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx').rglob('🔒️reuse-marketplaces-strict.xlsx'))
target = root / '🗑️generated' / 'strict-marketplace-schema-corrected.xlsx'
xsd = root / '🗑️generated' / 'xsd'
assert sha256(source.read_bytes()).hexdigest() == '93af10059ed06dbb960b2c114bb40e9d83fa1d5b7351a78ae17e7a736482a852'
with ZipFile(source) as archive:
    info = archive.infolist()
    original = {item.filename: archive.read(item) for item in info}
parts = dict(original)
style = parts['xl/styles.xml']
old_border = b'<border><left/><right/><top/><bottom/><diagonal/></border>'
new_border = b'<border><start/><end/><top/><bottom/><diagonal/></border>'
assert style.count(old_border) == 1
parts['xl/styles.xml'] = style.replace(old_border, new_border)

counts = Counter()
def convert_tag(match):
    tag, attrs, close = match.groups()
    keys = {'gs': {'pos'}, 'tint': {'val'}, 'shade': {'val'}, 'satMod': {'val'}, 'alpha': {'val'}, 'fillToRect': {'l', 't', 'r', 'b'}}[tag.decode()]
    def convert_attribute(attribute):
        key, value = attribute.groups()
        if key.decode() not in keys:
            return attribute.group()
        percent = Decimal(value.decode()) / 1000
        counts[(tag.decode(), key.decode())] += 1
        return key + b'="' + format(percent, 'f').encode() + b'%"'
    attrs = re.sub(rb'([A-Za-z]+)="(-?[0-9]+)"', convert_attribute, attrs)
    return b'<a:' + tag + attrs + close

theme = parts['xl/theme/theme1.xml']
parts['xl/theme/theme1.xml'] = re.sub(rb'<a:(gs|tint|shade|satMod|alpha|fillToRect)(\s[^>]*?)(/?>)', convert_tag, theme)
assert counts == Counter({('gs', 'pos'): 11, ('tint', 'val'): 6, ('shade', 'val'): 7, ('satMod', 'val'): 12, ('alpha', 'val'): 3, ('fillToRect', 'l'): 2, ('fillToRect', 't'): 2, ('fillToRect', 'r'): 2, ('fillToRect', 'b'): 2}), counts
app = parts['docProps/app.xml']
for before, after in ((b'http://schemas.openxmlformats.org/officeDocument/2006/extended-properties', b'http://purl.oclc.org/ooxml/officeDocument/extendedProperties'), (b'http://schemas.openxmlformats.org/officeDocument/2006/docPropsVTypes', b'http://purl.oclc.org/ooxml/officeDocument/docPropsVTypes')):
    assert app.count(before) == 1
    app = app.replace(before, after)
parts['docProps/app.xml'] = app
assert parts['xl/styles.xml'].replace(new_border, old_border) == original['xl/styles.xml']
reversed_app = app.replace(b'http://purl.oclc.org/ooxml/officeDocument/extendedProperties', b'http://schemas.openxmlformats.org/officeDocument/2006/extended-properties').replace(b'http://purl.oclc.org/ooxml/officeDocument/docPropsVTypes', b'http://schemas.openxmlformats.org/officeDocument/2006/docPropsVTypes')
assert reversed_app == original['docProps/app.xml']
def restore_percentage(match):
    value = Decimal(match.group(1).decode()) * 1000
    assert value == value.to_integral_value()
    return b'="' + str(int(value)).encode() + b'"'
reversed_theme = re.sub(rb'="(-?[0-9]+(?:\.[0-9]+)?)%"', restore_percentage, parts['xl/theme/theme1.xml'])
assert reversed_theme == original['xl/theme/theme1.xml']
changed = {name for name in parts if parts[name] != original[name]}
assert changed == {'xl/styles.xml', 'xl/theme/theme1.xml', 'docProps/app.xml'}
with ZipFile(target, 'w') as archive:
    for item in info:
        archive.writestr(item, parts[item.filename])
with ZipFile(target) as archive:
    assert archive.testzip() is None
    assert {name: archive.read(name) for name in archive.namelist()} == parts

ns = {'s': 'http://purl.oclc.org/ooxml/spreadsheetml/main'}
for name in ('xl/workbook.xml', 'xl/worksheets/sheet1.xml', 'xl/worksheets/sheet2.xml'):
    xml = ET.fromstring(parts[name])
    assert not any(e.get('rightToLeft') in ('1', 'true') or e.get('readingOrder') == '2' for e in xml.iter())
    if 'sheet' in name:
        cells = xml.findall('.//s:c', ns)
        print(name, 'cells', len(cells), 'formulas', sum(c.find('s:f', ns) is not None for c in cells))
print('changed parts', sorted(changed), 'unchanged parts', len(parts) - len(changed))
print('converted theme attributes', sum(counts.values()), sorted(counts.items()))
print('output sha256', sha256(target.read_bytes()).hexdigest())

schemas = {}
for schema in sorted(xsd.glob('*.xsd')):
    uri = ET.parse(schema).getroot().get('targetNamespace')
    assert uri not in schemas
    schemas[uri] = schema
for name, data in parts.items():
    if not name.endswith(('.xml', '.rels')):
        continue
    if name == 'docProps/core.xml':
        print('PENDING', name, '(Dublin Core schema imports)')
        continue
    uri = ET.fromstring(data).tag.split('}')[0][1:]
    assert uri in schemas, (name, uri)
    result = subprocess.run(['xmllint', '--nonet', '--noout', '--schema', str(schemas[uri]), '-'], input=data, capture_output=True)
    assert result.returncode == 0, (name, result.stderr.decode())
    print('VALID', name, schemas[uri].name)
