import json
from pathlib import Path
from lxml import etree
p=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🗣️vocabulary/🧪️tests/formula-classifier.json')
for case in json.loads(p.read_text())['cases']:
    ns=case['namespace']
    root=etree.fromstring(('<worksheet xmlns="'+ns+'"><sheetData><row>'+case['cell']+'</row></sheetData></worksheet>').encode())
    found=root.xpath('./s:sheetData/s:row/s:c/s:f',namespaces={'s':ns})
    if not found: kind='Scalar'
    else:
        f=found[0]; typ=f.get('t','normal')
        if typ=='normal': kind='Ordinary'
        elif typ=='array': kind='Array'
        elif typ!='shared': kind='Other'
        elif f.get('si') is None: kind='SharedUnindexed'
        elif (f.text or ''): kind='SharedMaster'
        else: kind='SharedFollower'
    assert kind==case['kind'], (case['name'],kind)
print('8 formula classifier cases matched lxml XPath oracle')
