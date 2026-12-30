import json
from pathlib import Path
from xml.dom import minidom
p = Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🧮️workbook-formulas/🧪️tests/cache-fragments.json')
for case in json.loads(p.read_text())['cases']:
    root = minidom.parseString(case['xml']).documentElement
    cell = root.firstChild.firstChild.firstChild
    children = list(cell.childNodes)
    values = [i for i, child in enumerate(children) if child.nodeType == child.ELEMENT_NODE and child.namespaceURI == case['namespace'] and child.localName == 'v']
    inline = [i for i, child in enumerate(children) if child.nodeType == child.ELEMENT_NODE and child.namespaceURI == case['namespace'] and child.localName == 'is']
    invalid = len(values) > 1 or len(inline) > 1 or bool(values and inline)
    assert invalid == case['invalid'], case['name']
    if not invalid:
        attrs = [cell.attributes.item(i).name for i in range(cell.attributes.length)]
        assert (values or [None])[0] == case['value'], case['name']
        assert (inline or [None])[0] == case['inline'], case['name']
        assert (attrs.index('t') if 't' in attrs else None) == case['typeAttribute'], case['name']
print('minidom validates nine cache-fragment cases')
