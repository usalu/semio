"""🔬 Check a scratch-only generic query retirement routing against the paired ABI."""
from pathlib import Path
import hashlib,os,subprocess
p=Path(__file__).parent.resolve();ea=p/'🗑️generated/ea';src=ea/'app2';out=ea/'app3';out.mkdir(exist_ok=True)
def sha(q):return hashlib.sha256(q.read_bytes()).hexdigest()
assert sha(src/'s012.rs')=='5a9086edcdb1d64b965975d7a707789edb6bd93eb19070d922446e1d4efc7f84';assert sha(src/'compile.rsp')=='dc04369f107e21cdd000bfb13c6ab2ae984d311315df8d070b67f711d0bf9bca'
for file in src.glob('s*.rs'):
 text=file.read_text().replace(str(src),str(out))
 if file.name=='s012.rs':
  edits=[('matches!(value,Value::Genesis(..))','matches!(value,Value::Genesis(..)|Value::QueryResult(..))'),('matches!(original,Value::Genesis(..))','matches!(original,Value::Genesis(..)|Value::QueryResult(..))'),('Value::Genesis(..)=>return false','Value::Genesis(..)|Value::QueryResult(..)=>return false'),('Value::Genesis(..) => unreachable!("typed genesis uses generic bounded retirement"),','Value::Genesis(..) | Value::QueryResult(..) => unreachable!("typed completion uses generic bounded retirement"),')]
  for a,b in edits:assert text.count(a)==1,(a,text.count(a));text=text.replace(a,b)
 (out/file.name).write_text(text)
response=(src/'compile.rsp').read_text().replace(str(src),str(out));(out/'compile.rsp').write_text(response);manifest=Path.cwd()/'✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust';print('diagnostic completion sha',sha(out/'s012.rs'),flush=True)
subprocess.run(['repo','tools','exec','--light','rustc','--','@'+str(out/'compile.rsp')],check=True,timeout=180,env={**os.environ,'TMPDIR':str(out),'CARGO_MANIFEST_DIR':str(manifest)})
print('diagnostic app metadata',sha(out/'libsemio_s_artifact_draw_drawing_editor.rmeta'),flush=True)
