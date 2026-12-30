"""📚 Check workbook metadata group nesting with lxml and an openpyxl workbook."""
import io
import json
import os
import pathlib
import subprocess
import zipfile
from lxml import etree
from openpyxl import Workbook, load_workbook

base = pathlib.Path(__file__).parent
fixture = json.loads((base / 'metadata-groups-fixture.json').read_text())
lines = iter(subprocess.check_output([base / '🗑️generated' / 'metadata-groups-oracle-probe'], env=dict(os.environ, METADATA_GROUPS='1'), text=True).splitlines())
groups = []
for expected in fixture['containers']:
    header = next(lines).split('|')
    container, items = int(header[0]), [int(value) for value in header[1].split(',')]
    assert (container, items) == (expected['index'], expected['items'])
    edits = [dict(pair.split('=') for pair in next(lines).split(',')) for _ in items]
    groups.append((container, items, edits))
assert list(lines) == []
root = etree.fromstring(b'<workbook><bookViews><workbookView/><workbookView/><workbookView/></bookViews><other/><other/><bookViews><workbookView/><workbookView/></bookViews></workbook>')
for container, items, edits in groups:
    for index, values in zip(items, edits):
        for name, value in values.items():
            root[container][index].set(name, value)
assert [root[0][i].get('activeTab') for i in range(3)] == ['3', None, '3']
assert [root[3][i].get('firstSheet') for i in range(2)] == [None, '8']
book = Workbook()
book.create_sheet('Existing')
source = io.BytesIO()
book.save(source)
dest = io.BytesIO()
with zipfile.ZipFile(source) as inp, zipfile.ZipFile(dest, 'w') as out:
    for member in inp.infolist():
        data = inp.read(member.filename)
        if member.filename == 'xl/workbook.xml':
            workbook = etree.fromstring(data)
            views = next(node for node in workbook if node.tag.endswith('}bookViews'))
            for child in list(views):
                views.remove(child)
            namespace = workbook.nsmap[None]
            for source_view in root[0]:
                view = etree.SubElement(views, f'{{{namespace}}}workbookView')
                for name, value in source_view.attrib.items():
                    view.set(name, value)
            data = etree.tostring(workbook, encoding='utf-8', xml_declaration=True)
        out.writestr(member, data)
dest.seek(0)
views = load_workbook(dest).views
assert (views[0].activeTab, views[0].firstSheet) == (3, 8)
assert (views[2].activeTab, views[2].firstSheet) == (3, 8)
print('lxml and openpyxl workbook metadata groups oracle passed')
