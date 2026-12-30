"""📦 Verify the assembled candidate and intact original with openpyxl and lxml."""
import io
import json
import os
import pathlib
import posixpath
import subprocess
import zipfile
from lxml import etree
from openpyxl import Workbook

base = pathlib.Path(__file__).parent
fixture = json.loads((base / 'append-candidate-fixture.json').read_text())
lines = subprocess.check_output([base / '🗑️generated' / 'append-candidate-oracle-probe'], env=dict(os.environ, APPEND_CANDIDATE='1'), text=True).splitlines()
assert lines[0].split('|') == ['part', str(fixture['partIndex']), fixture['worksheetPath'], fixture['contentType']]
assert lines[1].split('|') == ['workbook', fixture['workbookPath']]
worksheet = etree.fromstring(lines[2].encode())
assert worksheet.tag.endswith('}worksheet') and [etree.QName(node).localname for node in worksheet] == ['sheetData']
assert lines[3].split('|') == ['override', str(fixture['overrideIndex']), '/' + fixture['worksheetPath'], fixture['contentType']]
assert lines[4].split('|') == ['relationship', fixture['workbookPath'], str(fixture['relationshipIndex']), fixture['relationshipId'], fixture['relationshipType'], fixture['relationshipTarget']]
assert lines[5].split('|') == ['original', fixture['sheetName'], fixture['worksheetPath']]
assert posixpath.normpath(posixpath.join(posixpath.dirname(fixture['workbookPath']), fixture['relationshipTarget'])) == fixture['worksheetPath']
book = Workbook()
book.create_sheet(fixture['sheetName'])
source = io.BytesIO()
book.save(source)
with zipfile.ZipFile(source) as package:
    types = etree.fromstring(package.read('[Content_Types].xml'))
    worksheet_types = [node.get('ContentType') for node in types if node.get('PartName', '').startswith('/xl/worksheets/')]
    assert fixture['contentType'] in worksheet_types
    rels = etree.fromstring(package.read('xl/_rels/workbook.xml.rels'))
    assert any(node.get('Type') == fixture['relationshipType'] for node in rels)
    actual = etree.fromstring(package.read('xl/worksheets/sheet2.xml'))
    assert etree.QName(actual).localname == etree.QName(worksheet).localname
    assert any(etree.QName(node).localname == 'sheetData' for node in actual)
print('openpyxl and lxml assembled candidate oracle passed')
