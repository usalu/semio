"""🧪 Compile and run staged direct routes against the real Draw model and original effects."""
from pathlib import Path
import hashlib,os,subprocess,zipfile
root=Path.cwd();ticket=Path(__file__).resolve().parent;g=ticket/'🗑️generated';out=g/'credited-route-proof';out.mkdir(parents=True,exist_ok=True)
archive=g/'draw-credited-routes-dec12.zip'
with zipfile.ZipFile(archive) as z:
 for n in z.namelist():
  if '/🧭️raster-scope/' in n: dst=out/'🧭️raster-scope'/n.rsplit('/',1)[1]
  elif n.endswith('/🖼️visible-raster-roots.rs'): dst=out/'selector.rs'
  else:continue
  dst.parent.mkdir(parents=True,exist_ok=True);dst.write_bytes(z.read(n))
fixture=root/'✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🎬️vector/🔣️.json'
test=(ticket/'test-draw-credited-routes-dec12.rs').read_text().replace('FIXTURE',str(fixture));graph=out/'🧭️raster-scope/🗺️graph.rs';graph.write_text(graph.read_text()+'\n'+test)
setup=(ticket/'check-draw-trace-selector-dec12.py').read_text();adapter=setup.split("adapter=r'''",1)[1].split("'''.replace",1)[0].replace('SELECTOR',str(out/'selector.rs'))
rsp=g/'trace-selector-check/deps.rsp';lines=rsp.read_text().splitlines();args=[]
for i,line in enumerate(lines):
 if line=='-L':args+=['-L',lines[i+1]]
 elif line=='--extern':
  entry=lines[i+1];args+=['--extern',entry,'--extern',entry.replace('.rmeta','.rlib')]
dep=root/'.cache/b/r/m/u/l/p43afb/debug/build/serde_json/f02f1cc8e28e2438/out/libserde_json-f02f1cc8e28e2438.rmeta';args+=['--extern','serde_json='+str(dep),'--extern','serde_json='+str(dep.with_suffix('.rlib'))]
(out/'deps.rsp').write_text('\n'.join(args)+'\n')
rust=root/'.cache/b/t/m/r/9171f2f44c79a380/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc';binary=out/'proof'
subprocess.run([str(rust),'--edition=2024','--test','-A','warnings','-C','debuginfo=0','-o',str(binary),'@'+str(out/'deps.rsp'),'-'],input=adapter,text=True,check=True,env={**os.environ,'TMPDIR':str(out)})
print('test source sha256',hashlib.sha256(test.encode()).hexdigest(),flush=True);subprocess.run([str(binary),'--nocapture'],check=True)
