from pathlib import Path
from xml.dom import minidom
import json
fixture=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🧮️workbook-formulas/🧪️tests/cache-invalidation.json')
for case in json.loads(fixture.read_text())['cases']:
    node=minidom.parseString(case['before']).documentElement
    if case['removeType'] and node.hasAttribute('t'): node.removeAttribute('t')
    for child in list(node.childNodes):
        if child.nodeType==child.ELEMENT_NODE and child.namespaceURI is None and child.localName in ('v','is'): node.removeChild(child)
    expected=minidom.parseString(case['after']).documentElement
    assert node.toxml()==expected.toxml(),case['name']
print('minidom validates five cache invalidation leaves')
