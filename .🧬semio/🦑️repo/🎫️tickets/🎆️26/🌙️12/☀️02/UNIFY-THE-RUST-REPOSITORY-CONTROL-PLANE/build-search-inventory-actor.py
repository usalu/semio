from pathlib import Path
import hashlib,json,shutil,subprocess,sys
ticket=Path(sys.argv[1]).resolve(); stage=sys.argv[2]; generated=ticket/"🗑️generated"
workspace=next(parent for parent in ticket.parents if (parent/"Cargo.toml").exists())
inputs=[p for p in (workspace/"🧰️framework/🛍️products/🦑️repo/🔨️modules").rglob("*.rs") if any(s in p.parts for s in ("🏠️workspace","🗂️codebase","🗄️fs-context","🎫️tickets"))]
digest=lambda p: hashlib.file_digest(p.open("rb"),"sha256").hexdigest()
prior={str(p.relative_to(workspace)):digest(p) for p in inputs}
subprocess.run([sys.executable,ticket/"verify-native.py",stage+"-build","build","--locked","-p","semio-framework-repo-cli","--bin","repo"],check=True)
after={str(p.relative_to(workspace)):digest(p) for p in inputs}
assert after==prior,"Search sources changed during build"
subject=generated/"entry/debug/repo"; sha=digest(subject)
folder=generated/"cs"/(stage+"-"+sha[:12]); folder.mkdir(exist_ok=True)
target=folder/"repo"
if not target.exists(): shutil.copy2(subject,target)
assert digest(target)==sha
receipt={"binary":str(target),"sha256":sha,"inputs":prior}
(generated/"routes"/(stage+"-subject.json")).write_text(json.dumps(receipt,indent=2))
print(str(target))
