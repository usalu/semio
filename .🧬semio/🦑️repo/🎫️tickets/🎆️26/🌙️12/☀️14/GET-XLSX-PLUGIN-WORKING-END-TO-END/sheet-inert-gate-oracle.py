import json
from pathlib import Path
from xml.dom import minidom
p=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/📘️workbook-selection/🧪️tests/sheet-inert-gate.json')
for case in json.loads(p.read_text())['cases']:
    root=minidom.parseString(case['xml']).documentElement; ns=root.namespaceURI
    direct=lambda node,local:[c for c in node.childNodes if c.nodeType==c.ELEMENT_NODE and c.namespaceURI==ns and c.localName==local]
    eligible=not direct(root,'tableParts')
    for data in direct(root,'sheetData'):
        for row in direct(data,'row'):
            for cell in direct(row,'c'):
                if direct(cell,'f'):eligible=False
    assert eligible==case['eligible'],case['name']
print('minidom validates 16 sheet eligibility cases')
