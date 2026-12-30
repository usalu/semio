"""🔑 Verify independently copied lane keys against Python and openpyxl."""
import io
import json
import os
import pathlib
import subprocess
import zipfile
from lxml import etree
from openpyxl import Workbook

base = pathlib.Path(__file__).parent
fixture = json.loads((base / 'append-lane-keys-fixture.json').read_text())
lines = subprocess.check_output([base / '🗑️generated' / 'lane-keys-oracle-probe'], env=dict(os.environ, LANE_KEYS='1'), text=True).splitlines()
assert lines == [fixture['workbookPath'], fixture['workbookPath'], fixture['contentType']]
assert bytes(lines[0], 'utf-8').decode('utf-8') == fixture['workbookPath']
book = Workbook()
data = io.BytesIO()
book.save(data)
with zipfile.ZipFile(data) as package:
    types = etree.fromstring(package.read('[Content_Types].xml'))
    worksheet_types = [node.get('ContentType') for node in types if node.get('PartName', '').startswith('/xl/worksheets/')]
    assert worksheet_types == [fixture['contentType']]
print('Python UTF-8 and openpyxl lane-key oracle passed')
