from pathlib import Path
import runpy,hashlib,json,subprocess
T=Path(__file__).parent
runpy.run_path(str(T/"ifc-bcf-controlled-stage.py"))
g=T/"🗑️generated"
source=g/"ifc-bcf-controlled-draft.patch";target=g/"ifc-bcf-ordinary-release.patch"
target.write_bytes(source.read_bytes())
predicted=g/"frame-issues-predicted.bcf"
fixture=Path("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🚪️bcf/🏢️frame/issues.bcf")
repo="/Users/ueli/.local/share/semio/repo/g/041257a54b552c535ff4ad99c98b293f92044f934b98504f0267af57dd6f696c/repo"
result=subprocess.run([repo,"tools","exec","--light","git","--","-c","core.quotePath=false","diff","--no-index","--binary","--",str(fixture),str(predicted)],stdout=subprocess.PIPE,stderr=subprocess.PIPE,timeout=45)
if result.returncode!=1 or not result.stdout.startswith(b"diff --git ") or b"GIT binary patch" not in result.stdout: raise RuntimeError("could not generate binary fixture patch")
lines=result.stdout.splitlines(keepends=True)
lines[0]=f"diff --git a/{fixture} b/{fixture}\n".encode()
with target.open("ab") as out:out.write(b"".join(lines))
sha=lambda p: hashlib.sha256(p.read_bytes()).hexdigest()
manifest={"patchSha256":sha(target),"fixture":{"path":str(fixture),"preSha256":sha(fixture),"predictedSha256":sha(predicted),"candidate":str(predicted)},"sourceHashes":"ifc-bcf-controlled-hashes.json","status":"syntax-checked; candidate fixture and Rust execution unverified"}
(g/"ifc-bcf-ordinary-release-manifest.json").write_text(json.dumps(manifest,indent=2,ensure_ascii=False)+"\n")
print(json.dumps(manifest,ensure_ascii=False))
