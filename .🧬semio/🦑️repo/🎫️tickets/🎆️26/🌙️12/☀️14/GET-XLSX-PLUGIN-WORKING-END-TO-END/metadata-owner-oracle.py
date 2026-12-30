"""🧵 Verify composed metadata-frame output with lxml and openpyxl."""
import io
import json
import os
import pathlib
import subprocess
import zipfile
from lxml import etree
from openpyxl import Workbook, load_workbook

base = pathlib.Path(__file__).parent
fixture = json.loads((base / 'metadata-owner-fixture.json').read_text())
lines = subprocess.check_output([base / '🗑️generated' / 'metadata-owner-oracle-probe'], env=dict(os.environ, METADATA_OWNER='1'), text=True).splitlines()
assert lines[0].split('|') == ['sheet', str(fixture['sheetChild']), str(fixture['sheetInsertion'])]
for line, view in zip(lines[1:], fixture['views'], strict=True):
    kind, container, item, fields = line.split('|')
    assert (kind, int(container), int(item)) == ('view', view['container'], view['item'])
    assert dict(pair.split('=') for pair in fields.split(',')) == view['fields']
root = etree.fromstring(b'<workbook><bookViews><workbookView/><workbookView/></bookViews><sheets><sheet name="Old"/></sheets><other/><bookViews><workbookView/><workbookView/></bookViews></workbook>')
root[fixture['sheetChild']].insert(fixture['sheetInsertion'], etree.Element('sheet', name='New'))
for view in fixture['views']:
    for name, value in view['fields'].items():
        root[view['container']][view['item']].set(name, value)
assert [sheet.get('name') for sheet in root[1]] == ['Old', 'New']
assert root[0][0].get('firstSheet') == '8' and root[0][1].get('activeTab') == '4' and root[3][1].get('activeTab') == '5'
book = Workbook()
book.create_sheet('New')
source = io.BytesIO()
book.save(source)
dest = io.BytesIO()
with zipfile.ZipFile(source) as inp, zipfile.ZipFile(dest, 'w') as out:
    for member in inp.infolist():
        data = inp.read(member.filename)
        if member.filename == 'xl/workbook.xml':
            workbook = etree.fromstring(data)
            views = next(node for node in workbook if node.tag.endswith('}bookViews'))
            for node in list(views):
                views.remove(node)
            for item in root[0]:
                view = etree.SubElement(views, f'{{{workbook.nsmap[None]}}}workbookView')
                for name, value in item.attrib.items():
                    view.set(name, value)
            data = etree.tostring(workbook, encoding='utf-8', xml_declaration=True)
        out.writestr(member, data)
dest.seek(0)
result = load_workbook(dest)
assert result.sheetnames == ['Sheet', 'New']
assert (result.views[0].activeTab, result.views[0].firstSheet, result.views[1].activeTab) == (3, 8, 4)
print('lxml and openpyxl composed metadata oracle passed')
