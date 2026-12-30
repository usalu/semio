"""📑 Verify grouped view edits and complete attribute order with lxml and openpyxl."""
import io
import json
import os
import pathlib
import subprocess
import zipfile
from lxml import etree
from openpyxl import Workbook, load_workbook

base = pathlib.Path(__file__).parent
fixture = json.loads((base / 'metadata-view-fixture.json').read_text())
lines = subprocess.check_output([base / '🗑️generated' / 'metadata-view-oracle-probe'], env=dict(os.environ, METADATA_VIEW='1'), text=True).splitlines()
assert lines[0].split('|') == fixture['order']
assert [line.split('|') for line in lines[1:]] == [[row['name'], row['value']] for row in fixture['modified']]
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
            view.attrib.clear()
            for row in fixture['attributes']:
                view.set(row['name'], row['value'])
            for row in fixture['modified']:
                view.set(row['name'], row['value'])
            assert list(view.attrib) == fixture['order']
            data = etree.tostring(root, encoding='utf-8', xml_declaration=True)
        out.writestr(member, data)
dest.seek(0)
view = load_workbook(dest).views[0]
assert (view.activeTab, view.firstSheet, view.visibility) == (3, 8, 'visible')
print('lxml and openpyxl grouped metadata oracle passed')
