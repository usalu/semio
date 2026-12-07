"""🟢 Qualify installed Node through a specified current native frontend."""
from pathlib import Path
import hashlib,json,os,subprocess,sys
ticket=Path(__file__).resolve().parent
root=next(p for p in ticket.parents if (p/"Cargo.toml").is_file())
actor=(ticket/"🗑️generated/packaged-versions/repo").resolve(strict=True)
receipt=ticket/"🗑️generated/routes/node-installed-public.json"
results=[]
for locale in ("en","de"):
 env=dict(os.environ,SEMIO_REPO_PROFILE="1",SEMIO_LANGUAGE=locale)
 run=subprocess.run([actor,"--repo",root,"--lang="+locale,"tools","verify","node"],cwd=root,env=env,capture_output=True,timeout=90)
 results.append({"locale":locale,"exit":run.returncode,"stdout":run.stdout.decode(errors="replace"),"stderr":run.stderr.decode(errors="replace")})
receipt.write_text(json.dumps({"actor":str(actor),"sha256":hashlib.sha256(actor.read_bytes()).hexdigest(),"results":results},ensure_ascii=False,indent=2))
for row in results:
 assert row["exit"]==0 and "tools.verify.native-version.served" in row["stderr"] and "tools.verify.native-version.probe" in row["stderr"] and "door.runtime" not in row["stderr"],row
print(json.dumps({"receipt":str(receipt),"locales":len(results)}))
