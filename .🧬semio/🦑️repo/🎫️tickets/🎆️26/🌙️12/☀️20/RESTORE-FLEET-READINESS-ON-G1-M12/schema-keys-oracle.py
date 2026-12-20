from pathlib import Path
import json,sys
base=Path('🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧾️store-receipt/🧪️tests')
fixture=json.loads((base/'schema-keys.json').read_text())
failed=False
for rel in fixture['schemas']:
    duplicates=[]
    def pairs(items):
        seen=set()
        for k,_ in items:
            if k in seen:duplicates.append(k)
            seen.add(k)
        return dict(items)
    json.loads((base/rel).read_text(),object_pairs_hook=pairs)
    print(rel,duplicates)
    failed |= bool(duplicates)
for row in fixture['cases']:
    duplicates=[]
    def pairs(items):
        seen=set()
        for k,_ in items:
            if k in seen:duplicates.append(k)
            seen.add(k)
        return dict(items)
    json.loads(row['text'],object_pairs_hook=pairs)
    if duplicates!=row['duplicates']:
        print(row['name'],duplicates,'expected',row['duplicates'])
        failed=True
print('fixture cases:',len(fixture['cases']))
sys.exit(int(failed))
