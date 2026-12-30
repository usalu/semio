from pathlib import Path
import base64,hashlib,json,re,sys
log=Path(sys.argv[1]).read_text(errors='replace')
data=json.JSONDecoder().raw_decode(log[log.index('\n{')+1:])[0]
assert data['ok'] and data['target']=='g1-m18' and data['verb']=='read'
root=Path('🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔗️backbone')
expected={
'replay-large-source.rs': 'aad8bb21c22e893e18cdd926a81380da2ae80770825aa113197c155dd7961bc3',
'replay-source.rs': 'e04cf53da7b087493c87079439ba43e5d66be44b8551b044f834f1ac3482f055',
'replay-large-source.json': '09e348d3d4c739ae5af7045e69eaae9956faded5038693769382034bb96cf95e',
'replay-source.json': '36242410b41275802ca8307c63f2c55930e1a2f971548929f355af781e743575',
}
rows={}
for row in data['result']['rows']:
 p=Path(row['path'])
 assert p.parent==root and p.name in expected and p.name not in rows
 blob=base64.b64decode(row['base64'],validate=True)
 assert row['bytes']==len(blob)
 assert row['sha256']==hashlib.sha256(blob).hexdigest()==expected[p.name]
 if p.exists(): assert p.read_bytes()==blob,(p,'different live bytes')
 rows[p.name]=blob
assert set(rows)==set(expected)
owner=(root/'🦀️.rs').read_text()
assert '#[path = "replay-large-source.rs"]\npub mod replay_large_source;' in owner
assert '#[path = "replay-source.rs"]\npub mod replay_source;' in owner
for f,blob in rows.items():
 if f.endswith('.rs'):
  s=blob.decode()
  print(f,len(blob),expected[f],re.findall(r'include(?:_str|_bytes)?!\s*\(\s*"([^"]+)"',s))
 else:
  obj=json.loads(blob); print(f,len(blob),expected[f],len(obj))
if sys.argv[2]=='apply':
 for f,blob in rows.items():
  p=root/f
  if p.exists():
   assert p.read_bytes()==blob
  else:
   with p.open('xb') as out:out.write(blob)
