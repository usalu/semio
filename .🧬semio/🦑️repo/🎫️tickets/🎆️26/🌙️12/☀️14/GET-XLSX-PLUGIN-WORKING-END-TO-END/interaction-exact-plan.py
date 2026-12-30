import json
from pathlib import Path
import sys
import jsonschema
root=Path(sys.argv[1])
rows=json.loads((root / '🔣️.json').read_text())
jsonschema.validate(rows,json.loads((root / '🧬️schema.json').read_text()))
def parse(value):
    if not value.startswith('table-cell:'): return None
    parts=value[len('table-cell:'):].split(':',4)
    if len(parts)!=5: return None
    nums=parts[:4]
    if any(not x.isascii() or not x.isdigit() or len(x)>10 or (len(x)>1 and x[0]=='0') or int(x)>4294967295 for x in nums): return None
    body=parts[4].encode('utf-8'); n,m=int(nums[2]),int(nums[3])
    try: window=body[:n].decode('utf-8'); table=body[n:n+m].decode('utf-8'); scope=body[n+m:].decode('utf-8')
    except UnicodeDecodeError: return None
    return (window,table,scope) if window and table and scope else None
for row in rows:
    targets=row['targets']; shape=False
    if row['writes']==1 and len(targets)==1:
        pick=parse(targets[0]); shape=bool(targets[0]) and (not targets[0].startswith('table-cell:') or (pick is not None and pick[0]==row['window']))
    elif row['writes']==1 and len(targets)==2 and not row['mixedGranularity']:
        pick=parse(targets[1]); shape=not targets[0].startswith('table-cell:') and bool(targets[0]) and pick is not None and pick[0]==row['window'] and pick[2]==targets[0]
    selection=shape and ((len(row['validated'])==1 and row['validated'][0] in targets) if row['mode']=='single' else row['validated']==targets)
    assert (shape,selection)==(row['shapeAccepted'],row['selectionAccepted']),row['name']
    valid=row['fresh'] and shape and selection
    result=('unchanged' if row['stored']==row['validated'] else 'applied') if valid else 'refused'
    assert (result,row['validated'] if valid else row['stored'])==(row['result'],row['storedAfter']),row['name']
print(f"{len(rows)} exact planning cases passed")
