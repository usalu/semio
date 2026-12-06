"""📊 Capture registered Semio task-status predecessor in both languages and global JSON."""
from pathlib import Path
import hashlib,json,os,subprocess,sys,time
T=Path(__file__).parent;G=T/"🗑️generated";root=Path.cwd();binary=Path(sys.argv[1]).resolve();digest=lambda:hashlib.sha256(binary.read_bytes()).hexdigest();before=digest();rows=[]
for lang in ("en","de"):
 for extra in ([],["--json"]):
  argv=[binary,"--lang="+lang,*extra,"cache","status","--tasks","--tool=semio"];start=time.monotonic();p=subprocess.run(argv,cwd=root,env=dict(os.environ,SEMIO_REPO_PROFILE="1"),capture_output=True,timeout=90);rows.append({"language":lang,"globalJson":bool(extra),"exit":p.returncode,"milliseconds":(time.monotonic()-start)*1000,"stdout":p.stdout.decode(errors="replace"),"stderrTail":p.stderr.decode(errors="replace")[-4500:]})
assert digest()==before
for row in rows:
 if not row["globalJson"]:
  assert row["exit"]==0,row
  d=json.loads(row["stdout"]);assert d["version"]==1 and d["tool"]=="semio" and d["available"] is True and d["entries"]>=0 and d["bytes"]>=0,row
report={"binary":str(binary),"sha256":before,"rows":rows};(G/"routes/task-status-public-predecessor.json").write_text(json.dumps(report,ensure_ascii=False,indent=2));print(json.dumps([{k:r[k] for k in ("language","globalJson","exit","milliseconds")} for r in rows]))
