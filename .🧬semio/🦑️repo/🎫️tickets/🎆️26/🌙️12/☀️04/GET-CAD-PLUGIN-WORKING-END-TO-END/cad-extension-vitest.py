import hashlib,json,os,subprocess
from pathlib import Path
root=Path.cwd(); product=root/'.cache/b/p/m/browser/prototype/wasm-packages/b88deb63a8471aab27f84be5';entry=product/'semio_session.js';wasm=product/'semio_session_bg.wasm';digest=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
env=os.environ.copy();env['SEMIO_CAD_SPATIAL_SESSION']=json.dumps({'version':1,'entry':str(entry),'wasm':str(wasm),'entryDigest':digest(entry),'wasmDigest':digest(wasm)})
for ext in ['📐️spatial-shape','🏢️aec-building','🏛️aec-building-structure','🔥️aec-building-energy']:
 config=root/'✏️s/🔌️plugins/📐️cad/🧩️extensions'/ext/'🧪️tests/🎚️config/🟦️.ts';subprocess.run([str(root/'node_modules/.bin/vitest'),'run','--config',str(config),'--configLoader','runner','--maxWorkers=1'],env=env,check=True)
