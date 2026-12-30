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
rows=read_rows(sys.argv[1]) | read_rows(sys.argv[2]) | read_rows(sys.argv[3])
root=Path(sys.argv[4])
archive=root/'🧵️channel/📦️archive'
history=root/'📜️history'
vectors=Path(sys.argv[5])/'🗃️vectors.json'
for p,child in ((archive,'📜️replay-coverage-wire/🦀️.rs'),(history,'🔏️coverage/🧪️tests/🦀️.rs')):
 decl=p/'🦀️.rs'
 assert verify(rows[decl])==decl.read_bytes()
 assert f'#[path = "{child}"]' in decl.read_text()
wire=archive/'📜️replay-coverage-wire'
history_tests=history/'🔏️coverage/🧪️tests'
expected={
 wire/'🦀️.rs':'0959b229bee9ea1727cc24fe1f899008afc471f00a39f55221abeb9b0a0e29ca',
 wire/'🧪️tests/🦀️.rs':'881d34569ac5f22a732e9adf93ca6756af369a9f7b2120d4badaefa8038ac19e',
 history_tests/'🦀️.rs':'4e2b34ade585da7947fcf406944269f16cd8f3375563c233af3029e801c85bac',
 history_tests/'cases.json':'afc06e50a7a5ad9b00929fda061fd5630307d22e21e55e6505e9963bf130ed8d',
 vectors:'4024338181a89be232e4b085780be5d4d076df957989f286e3afe37e2f8ea955',
}
inputs={}
for p,digest in expected.items():
 blob=verify(rows[p])
 assert sha256(blob).hexdigest()==digest
 if p.exists(): assert p.read_bytes()==blob
 inputs[p]=blob
paths={p.resolve() for p in inputs}
for p,blob in inputs.items():
 if p.suffix=='.rs':
  nested=re.findall(r'#\s*\[\s*path\s*=\s*"([^"]+)"\s*\]|include(?:_str|_bytes)?!\s*\(\s*"([^"]+)"',blob.decode())
  assert all(((p.parent/next(a for a in n if a)).resolve() in paths or (p.parent/next(a for a in n if a)).exists()) for n in nested),(p,nested)
 else: json.loads(blob)
 print(p,len(blob))
for p,blob in inputs.items():
 if p.exists(): assert p.read_bytes()==blob
 else:
  p.parent.mkdir(parents=True,exist_ok=True)
  with p.open('xb') as f:f.write(blob)
