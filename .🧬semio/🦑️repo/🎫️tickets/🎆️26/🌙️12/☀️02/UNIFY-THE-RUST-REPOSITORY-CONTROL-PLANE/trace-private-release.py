"""🔍️ Trace calls creating the unpublished private receiver, restoring the original source after the observation."""
from pathlib import Path
import subprocess,sys,hashlib
t=Path(__file__).resolve().parent
q=Path('/Volumes/semio-exec-proof/q');r=q/'.cache/b/r'
observed={str(p.relative_to(r)) for p in r.rglob('*')}
assert observed in (set(),{'m','m/u','m/u/k'})
for name in ['m/u/k','m/u','m']:
 if (r/name).exists():(r/name).rmdir()
p=next(q.glob('🧰*/🛍*/🦑*/🔨*/📚*library/⚡*caching/🦀*cargo/🗃*unit-cache/🔒*lock/🟦️.ts'))
original=p.read_bytes()
needle=b' mkdirSync(directory,{recursive:true});'
assert original.count(needle)>=2
new=original.replace(needle,b' if(directory.endsWith("/q/.cache/b/r/m/u/k"))console.error("PRIVATE-CLAIM",name,new Error().stack);'+needle)
def replace(data):
 import tempfile,os
 mode=p.stat().st_mode & 0o777
 with tempfile.NamedTemporaryFile(dir=p.parent,delete=False) as f:f.write(data);tmp=Path(f.name)
 tmp.chmod(mode);os.replace(tmp,p)
replace(new)
try: subprocess.run([sys.executable,t/'registered-private.py','release_claim_diagnostic','run','repo-mcp:build:release'],timeout=550)
finally:
 assert p.read_bytes()==new
 replace(original)
 assert p.read_bytes()==original
