"""🔭 Verify per-view grouping and lookahead with lxml and openpyxl."""
import io
import json
import os
import pathlib
import subprocess
import zipfile
from lxml import etree
from openpyxl import Workbook, load_workbook

base = pathlib.Path(__file__).parent
fixture = json.loads((base / 'metadata-lookahead-fixture.json').read_text())
lines = subprocess.check_output([base / '🗑️generated' / 'metadata-lookahead-oracle-probe'], env=dict(os.environ, METADATA_LOOKAHEAD='1'), text=True).splitlines()
assert lines[0].split('|') == fixture['order']
fields = fixture['firstView']['fields']
assert [line.split('|') for line in lines[1:3]] == [[field['name'], field['value']] for field in fields]
look = fixture['lookahead']
assert lines[3].split('|') == [str(look[key]) for key in ('container', 'item', 'attribute', 'name', 'value')]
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
            views = next(node for node in root if node.tag.endswith('}bookViews'))
            for node in list(views):
                views.remove(node)
            namespace = root.nsmap[None]
            for _ in range(2):
                view = etree.SubElement(views, f'{{{namespace}}}workbookView')
                for name, value in [('activeTab', '2'), ('firstSheet', '7'), ('visibility', 'visible')]:
                    view.set(name, value)
            for field in fields:
                views[0].set(field['name'], field['value'])
            views[look['item']].set(look['name'], look['value'])
            assert list(views[0].attrib) == fixture['order']
            assert views[0].get('activeTab') == '3' and views[1].get('activeTab') == '4'
            data = etree.tostring(root, encoding='utf-8', xml_declaration=True)
        out.writestr(member, data)
dest.seek(0)
views = load_workbook(dest).views
assert (views[0].activeTab, views[0].firstSheet, views[1].activeTab) == (3, 8, 4)
print('lxml and openpyxl metadata lookahead oracle passed')
