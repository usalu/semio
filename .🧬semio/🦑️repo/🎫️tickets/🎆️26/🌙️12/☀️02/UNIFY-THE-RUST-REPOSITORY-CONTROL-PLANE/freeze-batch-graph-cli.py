"""📦️ Freeze and probe the integrated native snapshot and graph subject."""
from pathlib import Path as P
from hashlib import sha256
import subprocess as S,sys,json,shutil
t=P(__file__).parent;g=t/"🗑️generated"
S.run([sys.executable,t/"verify-native.py","batch-graph-integrated","build","--locked","-p","semio-framework-repo-cli","--bin","repo"],check=True)
subject=g/"entry/debug/repo";digest=sha256(subject.read_bytes()).hexdigest();frozen=g/"cs"/("batch-graph-"+digest[:12])/"repo";frozen.parent.mkdir(exist_ok=True)
if not frozen.exists():shutil.copy2(subject,frozen)
assert sha256(frozen.read_bytes()).hexdigest()==digest
probe=S.run([frozen,"--copy-snapshot-files-v1"],input=b"{}",capture_output=True,timeout=15)
assert probe.returncode==2,(probe.returncode,probe.stderr)
(g/"routes/batch-graph-integrated.json").write_text(json.dumps({"path":str(frozen),"sha256":digest}))
print(frozen,flush=True)
