import json, os, re, sqlite3
from collections import defaultdict
from pathlib import Path
root=Path('.🧬semio/🦑️repo/⚡️cache/implementation')
pat=re.compile(r'^[0-9a-f]{64}$')
protected=set(); reasons=defaultdict(set)
def visit(obj,reason):
 if isinstance(obj,dict):
  for x in obj.values(): visit(x,reason)
 elif isinstance(obj,list):
  for x in obj: visit(x,reason)
 elif isinstance(obj,str) and pat.fullmatch(obj): protected.add(obj);reasons[obj].add(reason)
wal=root/'partition.sqlite-wal'; before=wal.stat().st_size if wal.exists() else 0
con=sqlite3.connect('file:'+str(root/'partition.sqlite')+'?mode=ro&immutable=1',uri=True)
for current,previous in con.execute('select current,previous from groups'):
 for text in (current,previous): visit(json.loads(text),'group')
for value, in con.execute('select value from pins'): visit(json.loads(value),'pin')
con.close()
for directory in root.iterdir():
 if not directory.is_dir() or not re.fullmatch(r'[0-9a-f]{16}',directory.name):continue
 for path in directory.iterdir():
  if path.name=='current.json' or path.name.endswith('.stage.json'):
   try: visit(json.loads(path.read_text()),'pointer' if path.name=='current.json' else 'stage')
   except (OSError,ValueError): print('UNREADABLE protection',path)
counts=defaultdict(lambda:[0,0,0]);seen=set()
for directory in root.iterdir():
 if not directory.is_dir() or not re.fullmatch(r'[0-9a-f]{16}',directory.name):continue
 for p in directory.iterdir():
  m=re.fullmatch(r'([0-9a-f]{64})\.(seal\.)?json',p.name)
  if not m:continue
  try:s=p.stat()
  except OSError:continue
  key='protected' if m[1] in protected else 'unprotected'
  if s.st_nlink!=1:key+='-linked'
  k=(s.st_dev,s.st_ino)
  if k in seen:continue
  seen.add(k);counts[key][0]+=1;counts[key][1]+=s.st_size;counts[key][2]+=s.st_blocks*512
for k,v in sorted(counts.items()):print(k,'files',v[0],'logical',v[1],'allocated',v[2])
print('protected digests',len(protected),'WAL before/after',before,wal.stat().st_size if wal.exists() else 0)
