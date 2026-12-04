"""📸️ Pin a captured source while the authentic compiler child consumes it."""
from pathlib import Path
import json,subprocess,sys
ticket=Path(__file__).resolve().parent
proof=json.loads((ticket/'🗑️generated'/sys.argv[1]/'current-source-capture.json').read_text())
cut=Path(proof['root']); stage=Path('/Volumes/semio-input-proof/n/rp-2q83bvls'); module=stage/proof['sourceModule']
assert module.read_bytes()==(cut/proof['sourceModule']).read_bytes()
ps=subprocess.check_output(['ps','-axo','pid=,command='],text=True)
pids=[s.split(maxsplit=1)[0] for s in ps.splitlines() if str(cut) in s and '/bin/cargo build --offline --locked --release --jobs 3' in s and s.split(maxsplit=1)[1].startswith('/Users/ueli/.rustup/toolchains/')]
assert len(pids)==1,pids
bun=next((Path.home()/'Library/Caches/semio/runtimes/bun').glob('*/bun'))
subprocess.run([bun,'-e','const[m,origin,id,pid]=process.argv.slice(1);const api=await import(m);await api.holdCheckoutSnapshotV1(origin,id,undefined,Number(pid));',str(module),proof['origin'],cut.name,pids[0]],cwd=stage,timeout=10,check=True)
print('held',cut.name,pids[0])
