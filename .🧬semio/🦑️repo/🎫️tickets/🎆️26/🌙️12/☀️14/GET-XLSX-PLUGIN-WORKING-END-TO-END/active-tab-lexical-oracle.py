"""Check unsignedInt lexical forms with lxml and a real openpyxl workbook."""
from json import loads
from pathlib import Path
from subprocess import check_output
from zipfile import ZipFile
from xml.etree import ElementTree as ET
from lxml import etree
from openpyxl import Workbook, load_workbook
here=Path(__file__).resolve().parent
root=here.parents[6]
base=root/'✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/💡️inferences/📘️workbook'
spec=loads((base/'active-tab-lexical.json').read_text())
schema=etree.XMLSchema(etree.fromstring(b'<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema"><xs:element name="n" type="xs:unsignedInt"/></xs:schema>'))
for case in spec['cases']:
    node=etree.Element('n');node.text=case['active']
    assert schema.validate(node)==(case['parsed'] is not None),case
lines=check_output([here/'🗑️generated/active-tab-lexical-probe',*[case['active'] for case in spec['cases']]],text=True).splitlines()
assert lines==[f"{case['parsed'] if case['parsed'] is not None else 'invalid'}:{case['expected']}" for case in spec['cases']],lines
w=Workbook();w.remove(w.active)
for i in range(4):
    s=w.create_sheet(f'Sheet {i}');s.sheet_state=('visible' if spec['visible'][i] else 'hidden' if i==0 else 'veryHidden')
w.active=3
initial=here/'🗑️generated/active-tab-lexical-initial.xlsx';w.save(initial)
ns='{http://schemas.openxmlformats.org/spreadsheetml/2006/main}'
for lexical, expected in [('  +3  ',3),('0',0),('2',2)]:
    target=here/'🗑️generated'/f'active-tab-lexical-{expected}.xlsx'
    with ZipFile(initial) as source,ZipFile(target,'w') as destination:
        for item in source.infolist():
            data=source.read(item.filename)
            if item.filename=='xl/workbook.xml':
                document=ET.fromstring(data);document.find(f'{ns}bookViews/{ns}workbookView').set('activeTab',lexical);data=ET.tostring(document,encoding='utf8',xml_declaration=True)
            destination.writestr(item,data)
    book=load_workbook(target)
    assert [s.sheet_state=='visible' for s in book.worksheets]==spec['visible']
    assert book.views[0].activeTab==expected
    if expected==3: assert book.index(book.active)==3
print('lxml unsignedInt, openpyxl workbook and live active-tab helper agree')
