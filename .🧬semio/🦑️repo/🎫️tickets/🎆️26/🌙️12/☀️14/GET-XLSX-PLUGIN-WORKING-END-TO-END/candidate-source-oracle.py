"""🔗 Compare admitted-candidate fixture values with openpyxl and lxml."""
import io
import json
import os
import pathlib
import subprocess
import zipfile
from lxml import etree
from openpyxl import Workbook

base = pathlib.Path(__file__).parent
fixture = json.loads((base / 'candidate-source-fixture.json').read_text())
lines = subprocess.check_output([base / '🗑️generated' / 'candidate-source-oracle-probe'], env=dict(os.environ, CANDIDATE_SOURCE='1'), text=True).splitlines()
assert lines[0].split('|') == [fixture['sheetName'], fixture['workbookPath'], fixture['worksheetPath'], str(fixture['stableSource']).lower()]
assert lines[1].split('|') == fixture['retirementOrder']
book = Workbook()
book.create_sheet(fixture['sheetName'])
source = io.BytesIO()
book.save(source)
with zipfile.ZipFile(source) as package:
    workbook = etree.fromstring(package.read(fixture['workbookPath']))
    assert fixture['sheetName'] in [node.get('name') for node in workbook.iter() if etree.QName(node).localname == 'sheet']
    assert etree.QName(etree.fromstring(package.read('xl/worksheets/sheet2.xml'))).localname == 'worksheet'
print('openpyxl and lxml candidate source oracle passed')
