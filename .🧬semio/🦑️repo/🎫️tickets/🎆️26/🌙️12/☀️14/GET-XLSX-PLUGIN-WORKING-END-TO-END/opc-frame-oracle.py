"""📦 Compare actual-source OPC frame fields to an openpyxl-authored package."""
import io
import json
import os
import pathlib
import posixpath
import subprocess
import zipfile
from xml.etree import ElementTree
from openpyxl import Workbook

base = pathlib.Path(__file__).parent
fixture = json.loads((base / 'opc-frame-fixture.json').read_text())
output = subprocess.check_output([base / '🗑️generated' / 'opc-frame-oracle-probe'], env=dict(os.environ, OPC_FRAME='1'), text=True).strip().split('|')
keys = ['overrideIndex', 'name', 'contentType', 'owner', 'relationshipIndex', 'id', 'type', 'target', 'xmlInsertions']
assert output == [str(fixture[k]) for k in keys]
book = Workbook()
book.create_sheet('New')
body = io.BytesIO()
book.save(body)
with zipfile.ZipFile(body) as package:
    content_types = ElementTree.fromstring(package.read('[Content_Types].xml'))
    overrides = {node.attrib['PartName']: node.attrib['ContentType'] for node in content_types if 'PartName' in node.attrib}
    assert overrides[fixture['name']] == fixture['contentType']
    rels = ElementTree.fromstring(package.read('xl/_rels/workbook.xml.rels'))
    rel = next(node for node in rels if node.attrib['Id'] == fixture['id'])
    assert rel.attrib['Type'] == fixture['type']
    authored_target = rel.attrib['Target']
    authored_path = authored_target.lstrip('/') if authored_target.startswith('/') else posixpath.normpath(posixpath.join(posixpath.dirname(fixture['owner']), authored_target))
    expected_path = posixpath.normpath(posixpath.join(posixpath.dirname(fixture['owner']), fixture['target']))
    assert authored_path == expected_path == fixture['name'].lstrip('/')
print('openpyxl OPC frame oracle passed')
