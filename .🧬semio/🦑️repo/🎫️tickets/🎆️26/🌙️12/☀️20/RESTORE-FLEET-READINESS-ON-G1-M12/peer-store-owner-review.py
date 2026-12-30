"""🧪 Verify exact peer owner patch contexts and manifest syntax without a checkout."""
from pathlib import Path
import base64,hashlib,json,re,subprocess,tomllib
root=Path(__file__).parent
p=root/'🗑️generated/peer-store-owner-1330.patch';data=p.read_bytes();assert hashlib.sha256(data).hexdigest()=='8d2c5a5f7cb05a67d9e17f8b4dd5139c12bb00c407f4a9576a86e3f36b6d0f9b'
pins={'🦀️.rs':'7b57f29fa761252922cc3b19f06306b8dc9590b7','Cargo.toml':'7595a97df5febe244dcc12097d44132ffa6eec8f','Cargo.lock':'120552d8913b2e90f79076c68a828be3811c07f5'}
lines=data.decode().splitlines(keepends=True);i=0;files={}
while i<len(lines):
 assert lines[i].startswith('--- a/');name=lines[i][6:].rstrip('\n');i+=1;assert lines[i]=='+++ b/'+name+'\n';i+=1
 oid=pins[Path(name).name];r=subprocess.run(['repo','tools','exec','--light','gh','--','api',f'repos/usalu/semio/git/blobs/{oid}','--jq','{sha,size,encoding,content}'],capture_output=True,check=True,timeout=15);v=json.loads(r.stdout);b=base64.b64decode(v['content']);assert v['sha']==oid and v['size']==len(b) and hashlib.sha1(f'blob {len(b)}\0'.encode()+b).hexdigest()==oid
 src=b.decode().splitlines(keepends=True);pos=0;out=[]
 while i<len(lines) and lines[i].startswith('@@ '):
  m=re.match(r'@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@',lines[i]);assert m;start=int(m.group(1))-1;assert start>=pos;out+=src[pos:start];pos=start;old=new=0;i+=1
  while i<len(lines) and not lines[i].startswith(('@@ ','--- a/')):
   x=lines[i];assert x[0] in ' +-';content=x[1:]
   if x[0] in ' -':assert src[pos]==content;pos+=1;old+=1
   if x[0] in ' +':out.append(content);new+=1
   i+=1
  assert old==int(m.group(2) or 1) and new==int(m.group(4) or 1)
 out+=src[pos:];files[Path(name).name]=''.join(out)
assert len(files)==3
manifest=tomllib.loads(files['Cargo.toml']);assert manifest['dependencies']['semio-framework-hash']=={'workspace':True}
lock=tomllib.loads(files['Cargo.lock']);entry=next(x for x in lock['package'] if x['name']=='semio-framework-store-gate');assert 'semio-framework-hash' in entry['dependencies'];assert any(x['name']=='semio-framework-hash' for x in lock['package'])
rust=files['🦀️.rs'];assert 'serde_json::from_str(SCHEMA_BYTES)' in rust and 'sha256_hex(SCHEMA_BYTES.as_bytes())' in rust and 'Instant::now().checked_add(duration)' in rust
print(json.dumps({'pinnedFiles':len(files),'patchContexts':'exact','manifestAndLock':'parsed','sameOwnerBytes':True,'rustCompiled':False}))
