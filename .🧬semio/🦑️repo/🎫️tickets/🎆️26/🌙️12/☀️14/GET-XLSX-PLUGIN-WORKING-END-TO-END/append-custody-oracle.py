"""🧳 Check stable append custody and package fields with openpyxl and lxml."""
import io
import json
import os
import pathlib
import subprocess
import zipfile
from lxml import etree
from openpyxl import Workbook

base = pathlib.Path(__file__).parent
fixture = json.loads((base / 'append-custody-fixture.json').read_text())
lines = subprocess.check_output([base / '🗑️generated' / 'append-custody-oracle-probe'], env=dict(os.environ, APPEND_CUSTODY='1'), text=True).splitlines()
assert lines[0].split('|') == [fixture['sheetName'], str(fixture['workbookPart']), fixture['partPath'], fixture['workbookPath'], str(fixture['stableAcrossOwnerMove']).lower()]
assert lines[1].split('|') == fixture['retirementOrder']
book = Workbook()
book.create_sheet(fixture['sheetName'])
source = io.BytesIO()
book.save(source)
with zipfile.ZipFile(source) as package:
    workbook = etree.fromstring(package.read(fixture['workbookPath']))
    names = [node.get('name') for node in workbook.iter() if etree.QName(node).localname == 'sheet']
    assert fixture['sheetName'] in names
    sheet = etree.fromstring(package.read('xl/worksheets/sheet2.xml'))
    assert etree.QName(sheet).localname == 'worksheet'
print('openpyxl and lxml stable custody oracle passed')
