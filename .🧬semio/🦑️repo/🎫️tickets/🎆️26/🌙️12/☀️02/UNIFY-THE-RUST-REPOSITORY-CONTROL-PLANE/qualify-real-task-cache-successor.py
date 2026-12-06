"""🔬 Check frozen native public task status against the physical Products store."""
from pathlib import Path
import hashlib,json,os,subprocess,sys,time
T=Path(__file__).parent;G=T/"🗑️generated";root=Path.cwd();binary=Path(sys.argv[1]).resolve();expected=sys.argv[2];sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest();assert sha(binary)==expected
store=root/".cache/b/p/m/semio/actions";oracle=root/".cache/s/5aaddb279f60/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🐙️semio/🧪️tests/task-status-oracle.py"; env=dict(os.environ,SEMIO_REPO_PROFILE="1");env.pop("SEMIO_RUN_DIRECTORY",None);env.pop("SEMIO_RUN_ID",None)
def count(): return json.loads(subprocess.run([sys.executable,"-I",str(oracle),str(store)],capture_output=True,text=True,check=True,timeout=30).stdout)
rows=[];before=sha(oracle)
try:
 for lang in ("en","de"):
  for extra in ([],["--json"]):
   a=count(); argv=[str(binary),"--lang="+lang,*extra,"cache","status","--tasks","--tool=semio"]; start=time.monotonic(); p=subprocess.run(argv,cwd=root,env=env,capture_output=True,timeout=120); b=count(); row={"argv":argv,"exit":p.returncode,"ms":(time.monotonic()-start)*1000,"before":a,"after":b,"stdout":p.stdout.decode(errors="replace"),"stderr":p.stderr.decode(errors="replace")};rows.append(row);assert p.returncode==0,row; actual=json.loads(p.stdout);assert actual["version"]==1 and actual["tool"]=="semio" and actual["available"] is True and Path(actual["directory"])==store,row;assert a==b=={k:actual[k] for k in ("entries","bytes")},row;assert "cache.tasks.native-ingress" in row["stderr"] and "cache.tasks.native-served" in row["stderr"] and "door.runtime" not in row["stderr"],row
 assert sha(binary)==expected and sha(oracle)==before
finally:
 s=store.stat();(G/"routes/query-cache-successor-real-store.json").write_text(json.dumps({"binary":str(binary),"sha256":expected,"oracle":str(oracle),"oracleSha256":before,"store":str(store),"storeDevice":s.st_dev,"storeInode":s.st_ino,"rows":rows},ensure_ascii=False,indent=2))
print(json.dumps([{"exit":r["exit"],"ms":r["ms"],"physical":r["before"]} for r in rows]))
