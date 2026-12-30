"""📊 Verify metadata count pass with an openpyxl workbook and lxml."""
import io
import json
import os
import pathlib
import subprocess
import zipfile
from lxml import etree
from openpyxl import Workbook

base = pathlib.Path(__file__).parent
fixture = json.loads((base / 'metadata-count-fixture.json').read_text())
output = subprocess.check_output([base / '🗑️generated' / 'metadata-count-oracle-probe'], env=dict(os.environ, METADATA_COUNT='1'), text=True).strip()
assert output == '|'.join(str(fixture[key]) for key in ('fields', 'views', 'containers'))
book = Workbook()
book.create_sheet('Existing')
source = io.BytesIO()
book.save(source)
with zipfile.ZipFile(source) as package:
    root = etree.fromstring(package.read('xl/workbook.xml'))
view = next(node for node in root.iter() if node.tag.endswith('}workbookView'))
for event in fixture['events']:
    if event['kind'] in ('activeTab', 'firstSheet'):
        view.set(event['kind'], str(event['value']))
containers = [node for node in root if node.tag.endswith('}bookViews')]
qualifying = [(container, item, name) for container in containers for item in container for name in ('activeTab', 'firstSheet') if item.get(name) is not None and int(item.get(name)) >= fixture['sheetCount']]
assert len(qualifying) == fixture['fields']
assert len({id(item) for _, item, _ in qualifying}) == fixture['views']
assert len({id(container) for container, _, _ in qualifying}) == fixture['containers']
print('openpyxl and lxml metadata count oracle passed')
