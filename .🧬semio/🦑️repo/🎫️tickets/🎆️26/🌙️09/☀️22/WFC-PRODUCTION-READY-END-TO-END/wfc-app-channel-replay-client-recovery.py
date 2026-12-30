import base64,json,re,sys
from hashlib import sha256
from pathlib import Path
root=Path(sys.argv[1])
rows={}
for fn in sys.argv[2:]:
 source=Path(fn).read_text(errors='replace')
 reply=json.JSONDecoder().raw_decode(source[source.index('\n{')+1:])[0]
 assert reply['ok'] and reply['target']=='g1-m18' and reply['verb']=='read'
 rows.update((Path(r['path']),r) for r in reply['result']['rows'] if 'base64' in r)
def checked(path,digest):
 row=rows[path]
 data=base64.b64decode(row['base64'],validate=True)
 assert row['bytes']==len(data) and row['sha256']==sha256(data).hexdigest()==digest
 return data
parent=root/'🟦️.ts'
assert checked(parent,'39f98022099fca32111d58b561c1ae361cfee1cd0ce4e1b0844cf376b8488195')==parent.read_bytes()
assert "from './🧮️replay-coverage/client.ts'" in parent.read_text()
expected={
 '🧮️replay-coverage/client.ts':'c1088c7b2d4aed279995b40e93318fb18e582eb0bdbb645734f7da34dbb1c6c6',
 '🧮️replay-coverage/🟦️.ts':'78aa8400152c5d58304637d579b895d446f3d01d456000bfaaba9426f8512911',
 '🧮️replay-coverage/🔣️.json':'27b3d34071c97aa0a22ebcd2d0a731ce95e0779d73b550ac0fb83c8e56adc843',
 '📜️replay-coverage-wire/🟦️.ts':'db3151fa871a32e66c440af833d04cd419d1f0544167d54a1027bbebb5d44a3e',
 '📜️replay-coverage-wire/📐️policy.json':'d3d6150c1b78b3f39f8df606a92d2f7b7162dec7c303c3ce47166694309c0b31',
}
files={root/name:checked(root/name,digest) for name,digest in expected.items()}
planned={p.resolve() for p in files}
for p,data in files.items():
 if p.exists(): assert p.read_bytes()==data
 if p.suffix=='.ts':
  nested=re.findall(r"(?:from|import)\s*['\"](\.[^'\"]+)['\"]",data.decode())
  assert all((p.parent/s).resolve() in planned or (p.parent/s).resolve().is_file() for s in nested),(p,nested)
 else: json.loads(data)
for p,data in files.items():
 if p.exists(): assert p.read_bytes()==data
 else:
  p.parent.mkdir(parents=True,exist_ok=True)
  with p.open('xb') as f:f.write(data)
 print(p.relative_to(root),len(data),sha256(data).hexdigest())
