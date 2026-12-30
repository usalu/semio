"""📑 Verify produced append field values using an openpyxl-authored workbook."""
import io
import json
import os
import pathlib
import subprocess
import zipfile
from xml.etree import ElementTree
from openpyxl import Workbook, load_workbook

base = pathlib.Path(__file__).parent
fixture = json.loads((base / 'metadata-field-fixture.json').read_text())
lines = subprocess.check_output([base / '🗑️generated' / 'metadata-field-oracle-probe'], env=dict(os.environ, METADATA_FIELD='1'), text=True).splitlines()
assert lines == ['|'.join(str(row[k]) for k in ('container','item','attribute','name','after')) for row in fixture['fields']]
book = Workbook()
book.create_sheet('Existing')
view = book.views[0]
for field in fixture['fields']:
    setattr(view, field['name'], field['before'])
source = io.BytesIO()
book.save(source)
dest = io.BytesIO()
with zipfile.ZipFile(source) as inp, zipfile.ZipFile(dest, 'w') as out:
    for item in inp.infolist():
        data = inp.read(item.filename)
        if item.filename == 'xl/workbook.xml':
            root = ElementTree.fromstring(data)
            view_node = next(node for node in root.iter() if node.tag.endswith('}workbookView'))
            for field in fixture['fields']:
                view_node.set(field['name'], str(field['before']))
                assert field['before'] >= fixture['sheetCount']
                view_node.set(field['name'], str(field['after']))
            data = ElementTree.tostring(root, encoding='utf-8', xml_declaration=True)
        out.writestr(item, data)
dest.seek(0)
result = load_workbook(dest)
for field in fixture['fields']:
    assert getattr(result.views[0], field['name']) == field['after']
print('openpyxl metadata field oracle passed')
