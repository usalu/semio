import base64,json,re,sys
from pathlib import Path
from hashlib import sha256
def read_rows(path):
 s=Path(path).read_text(errors='replace')
 d=json.JSONDecoder().raw_decode(s[s.index('\n{')+1:])[0]
 assert d['ok'] and d['target']=='g1-m18' and d['verb']=='read'
 return {Path(row['path']):row for row in d['result']['rows'] if 'base64' in row}
def verify(row):
 blob=base64.b64decode(row['base64'],validate=True)
 assert row['bytes']==len(blob)
 assert row['sha256']==sha256(blob).hexdigest()
 return blob
rows=read_rows(sys.argv[1]) | read_rows(sys.argv[2])
root=Path(sys.argv[3])
decl=root/'🦀️.rs'
assert verify(rows[decl])==decl.read_bytes()
assert '#[path = "🔏️replay-probe/🦀️.rs"]\nmod replay_probe;' in decl.read_text()
owner=root/'🔏️replay-probe'
expected={
 owner/'🦀️.rs':'d90932f152f9431940dcd5194ac69820798ed53ef019c67a5bbd8a9926362634',
 owner/'🏭️factory/🦀️.rs':'1277d1d91b369faddac67b65048ee4d32091dcaddbed601af8c71b593768bd20',
}
inputs={}
for p,digest in expected.items():
 blob=verify(rows[p])
 assert sha256(blob).hexdigest()==digest
 if p.exists(): assert p.read_bytes()==blob
 inputs[p]=blob
for p,blob in inputs.items():
 nested=re.findall(r'#\s*\[\s*path\s*=\s*"([^"]+)"\s*\]|include(?:_str|_bytes)?!\s*\(\s*"([^"]+)"',blob.decode())
 print(p.relative_to(root),len(blob),nested)
 assert all(((p.parent/next(a for a in n if a)) in inputs or (p.parent/next(a for a in n if a)).exists()) for n in nested)
for p,blob in inputs.items():
 if p.exists(): assert p.read_bytes()==blob
 else:
  p.parent.mkdir(parents=True,exist_ok=True)
  with p.open('xb') as f:f.write(blob)
