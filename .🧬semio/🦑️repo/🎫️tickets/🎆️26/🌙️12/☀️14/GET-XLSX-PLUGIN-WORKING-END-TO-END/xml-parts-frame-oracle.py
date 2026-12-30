"""📚 Compare the emitted XML-part lane with an openpyxl workbook package."""
import io
import json
import os
import pathlib
import subprocess
import zipfile
from xml.etree import ElementTree
from openpyxl import Workbook

base = pathlib.Path(__file__).parent
fixture = json.loads((base / 'xml-parts-frame-fixture.json').read_text())
output = subprocess.check_output([base / '🗑️generated' / 'xml-parts-oracle-probe'], env=dict(os.environ, XML_PARTS_FRAME='1'), text=True).strip().split('|')
assert output == list(map(str, [fixture['partIndex'], fixture['partPath'], fixture['contentType'], fixture['workbookPath'], fixture['inserted'], fixture['modified']]))
book = Workbook()
book.create_sheet('New')
body = io.BytesIO()
book.save(body)
with zipfile.ZipFile(body) as package:
    assert fixture['partPath'] in package.namelist()
    assert fixture['workbookPath'] in package.namelist()
    content_types = ElementTree.fromstring(package.read('[Content_Types].xml'))
    overrides = {node.attrib['PartName']: node.attrib['ContentType'] for node in content_types if 'PartName' in node.attrib}
    assert overrides['/' + fixture['partPath']] == fixture['contentType']
    worksheet = ElementTree.fromstring(package.read(fixture['partPath']))
    assert worksheet.tag.endswith('}worksheet')
    assert any(node.tag.endswith('}sheetData') for node in worksheet)
print('openpyxl XML-part oracle passed')
