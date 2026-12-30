"""📚 Check the source-to-container collection handoff against openpyxl and lxml."""
import io
import json
import os
import pathlib
import subprocess
import zipfile
from lxml import etree
from openpyxl import Workbook, load_workbook

base = pathlib.Path(__file__).parent
fixture = json.loads((base / 'metadata-collector-fixture.json').read_text())
line = subprocess.check_output([base / '🗑️generated' / 'metadata-collector-oracle-probe'], env=dict(os.environ, METADATA_COLLECTOR='1'), text=True).strip()
container, item, text = line.split('|')
fields = dict(pair.split('=') for pair in text.split(','))
assert int(container) == fixture['containers'][0]['index']
assert int(item) == fixture['containers'][0]['items'][0]
assert fields == {row['name']: row['value'] for row in fixture['viewEdits']}
book = Workbook()
book.create_sheet('Existing')
source = io.BytesIO()
book.save(source)
dest = io.BytesIO()
with zipfile.ZipFile(source) as inp, zipfile.ZipFile(dest, 'w') as out:
    for member in inp.infolist():
        data = inp.read(member.filename)
        if member.filename == 'xl/workbook.xml':
            root = etree.fromstring(data)
            view = next(node for node in root.iter() if node.tag.endswith('}workbookView'))
            for name, value in fields.items():
                view.set(name, value)
            data = etree.tostring(root, encoding='utf-8', xml_declaration=True)
        out.writestr(member, data)
dest.seek(0)
view = load_workbook(dest).views[0]
assert (view.activeTab, view.firstSheet) == (3, 8)
print('openpyxl and lxml metadata collector oracle passed')
