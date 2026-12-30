"""🧪 Parse two exact patched Rust inputs through the governed formatter over stdin."""
from pathlib import Path
import hashlib,re,subprocess,sys
T=Path(__file__).parent
patch=(T/'🗑️generated/native-worker-policy-refusal-1251.patch').read_bytes()
assert hashlib.sha256(patch).hexdigest()=='ffb789fd3d5f30bc1ba878029605f72ce38d96e5410eeeadb15114722d5f5868'
parts=patch.decode().splitlines(keepends=True)
targets=('📐️observation/🦀️.rs','🚦️ready/🩺️workers/🦀️.rs')
rendered=[];i=0
while i<len(parts):
 if not parts[i].startswith('--- a/'):i+=1;continue
 name=parts[i][6:].rstrip('\n'); i+=1;assert parts[i]=='+++ b/'+name+'\n';i+=1
 if not any(name.endswith(t) for t in targets):
  while i<len(parts) and not parts[i].startswith('--- a/'):i+=1
  continue
 raw=Path(name).read_bytes();src=raw.decode().splitlines(keepends=True);pos=0;out=[];hunks=0
 while i<len(parts) and parts[i].startswith('@@ '):
  m=re.match(r'@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@',parts[i]);assert m
  start=int(m.group(1))-1;assert start>=pos;out+=src[pos:start];pos=start;old=new=0;i+=1
  while i<len(parts) and not parts[i].startswith(('@@ ','--- a/')):
   x=parts[i];assert x[0] in ' +-';value=x[1:]
   if x[0] in ' -':assert src[pos]==value;pos+=1;old+=1
   if x[0] in ' +':out.append(value);new+=1
   i+=1
  assert old==int(m.group(2) or 1) and new==int(m.group(4) or 1);hunks+=1
 out+=src[pos:];rendered.append((name,''.join(out).encode(),hashlib.sha256(raw).hexdigest(),hunks))
assert len(rendered)==2 and len({r[0] for r in rendered})==2
for name, data, digest, hunks in rendered:
 print(f'input {name} base={digest} hunks={hunks} patched={hashlib.sha256(data).hexdigest()}',flush=True)
print('format checking through registered rustfmt; no source files written',flush=True)
for name,data,_,_ in rendered:
 run=subprocess.run(['repo','tools','exec','--light','rustfmt','--','--emit','stdout','--edition','2024','--config','skip_children=true'],input=data,stdout=subprocess.DEVNULL,stderr=subprocess.PIPE)
 print(f'{name}: formatter exit {run.returncode}',flush=True)
 if run.returncode:
  print(run.stderr.decode(errors='replace')[-2000:],file=sys.stderr);sys.exit(run.returncode)
print('two Rust inputs parsed; no typecheck or tests executed',flush=True)
