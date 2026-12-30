import io, json, zipfile
from xml.etree import ElementTree as ET
from openpyxl import Workbook, load_workbook
from pathlib import Path

case=json.loads(Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/📕️native-document/opaque-part.json').read_text())
book=Workbook(); book.active['A1']='ready'; raw=io.BytesIO(); book.save(raw)
out=io.BytesIO(); ns='http://schemas.openxmlformats.org/package/2006/content-types'
with zipfile.ZipFile(raw) as before, zipfile.ZipFile(out,'w') as after:
    for item in before.infolist():
        data=before.read(item.filename)
        if item.filename=='[Content_Types].xml':
            root=ET.fromstring(data); ET.SubElement(root, f'{{{ns}}}Override', {'PartName':'/'+case['path'], 'ContentType':case['contentType']}); data=ET.tostring(root, encoding='utf-8', xml_declaration=True)
        after.writestr(item,data)
    after.writestr(case['path'], bytes.fromhex(case['hex']))
out.seek(0); assert load_workbook(out).active['A1'].value=='ready'
with zipfile.ZipFile(io.BytesIO(out.getvalue())) as archive:
    assert archive.read(case['path']) == bytes.fromhex(case['hex'])
    root=ET.fromstring(archive.read('[Content_Types].xml'))
    assert any(node.attrib.get('PartName')=='/'+case['path'] and node.attrib.get('ContentType')==case['contentType'] for node in root)
print('openpyxl reads the workbook; zipfile preserves the explicitly binary part: pass')
