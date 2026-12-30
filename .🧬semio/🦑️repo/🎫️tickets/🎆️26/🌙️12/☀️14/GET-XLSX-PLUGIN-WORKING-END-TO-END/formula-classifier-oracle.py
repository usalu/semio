import json
from pathlib import Path
from xml.dom import minidom
p=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🗣️vocabulary/🧪️tests/formula-classifier.json')
for case in json.loads(p.read_text())['cases']:
    doc=minidom.parseString('<worksheet xmlns="'+case['namespace']+'"><sheetData><row>'+case['cell']+'</row></sheetData></worksheet>')
    cell=doc.documentElement.firstChild.firstChild.firstChild
    f=next((x for x in cell.childNodes if x.nodeType==x.ELEMENT_NODE and x.localName=='f' and x.namespaceURI==case['namespace']),None)
    if f is None: kind='Scalar'
    elif f.getAttribute('t') in ('','normal'): kind='Ordinary'
    elif f.getAttribute('t')=='array': kind='Array'
    elif f.getAttribute('t')!='shared': kind='Other'
    elif not f.hasAttribute('si'): kind='SharedUnindexed'
    elif any(x.nodeType in (x.TEXT_NODE,x.CDATA_SECTION_NODE) and x.data for x in f.childNodes): kind='SharedMaster'
    else: kind='SharedFollower'
    assert kind==case['kind'], (case['name'],kind)
print('8 formula classifier cases matched XML namespace-aware oracle')
