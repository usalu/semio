"""📊 Compare real public Products status with the retained predecessor."""
from pathlib import Path
import hashlib,json,os,subprocess,sys,time
T=Path(__file__).parent; G=T/"🗑️generated"; root=Path.cwd()
old,new=(Path(x).resolve() for x in sys.argv[1:3])
def digest(p): return hashlib.sha256(p.read_bytes()).hexdigest()
subjects={str(p):digest(p) for p in (old,new)}
def run(binary,lang,prefix,suffix):
 argv=[str(binary),"--lang="+lang,*prefix,"cache","status","--tasks","--tool=semio",*suffix]
 env=dict(os.environ,SEMIO_REPO_PROFILE="1"); env.pop("SEMIO_RUN_DIRECTORY",None); env.pop("SEMIO_RUN_ID",None)
 start=time.monotonic(); p=subprocess.run(argv,cwd=root,env=env,capture_output=True,timeout=120)
 return {"argv":argv,"exit":p.returncode,"milliseconds":(time.monotonic()-start)*1000,"stdout":p.stdout.decode(errors="replace"),"stderr":p.stderr.decode(errors="replace")}
rows=[]
try:
 for lang in ("en","de"):
  baseline=run(old,lang,[],[]); rows.append({"kind":"predecessor",**baseline}); assert baseline["exit"]==0,baseline
  expected=json.loads(baseline["stdout"]); assert expected["version"]==1 and expected["tool"]=="semio" and expected["available"] is True
  for name,prefix,suffix in (("plain",[],[]),("prefix-json",["--json"],[]),("suffix-json",[],["--json"])):
   actual=run(new,lang,prefix,suffix); rows.append({"kind":name,**actual}); assert actual["exit"]==0,actual
   assert actual["stdout"]==baseline["stdout"],(name,expected,json.loads(actual["stdout"]))
   assert "cache.tasks.native-ingress" in actual["stderr"] and "cache.tasks.native-served" in actual["stderr"],actual
   assert "door.runtime" not in actual["stderr"],actual
 assert all(digest(Path(p))==h for p,h in subjects.items())
finally:
 (G/"routes/task-status-public-candidate.json").write_text(json.dumps({"subjects":subjects,"rows":rows},ensure_ascii=False,indent=2))
print(json.dumps([{k:r[k] for k in ("kind","exit","milliseconds")} for r in rows]))
