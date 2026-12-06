"""⏱️ Compare public mixed tree search on one owned physical workspace."""
from pathlib import Path
import atexit,hashlib,json,os,statistics,subprocess,sys,tempfile,shutil,time
T=Path(__file__).parent; G=T/"🗑️generated"; subjects={"baseline":G/"cs/tree-assembly-023e70a2495f/repo"};
if len(sys.argv)>1:subjects["candidate"]=Path(sys.argv[1]).resolve()
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest(); hashes={k:sha(v) for k,v in subjects.items()}; owned=Path(tempfile.mkdtemp(prefix="search-mixed-",dir=Path("/Volumes/semio-input-proof/n")));  atexit.register(shutil.rmtree,owned,ignore_errors=True); root=owned/"workspace"; root.mkdir(); (root/"package.json").write_text("{\"workspaces\":[]}"); (root/"📋️project.json").write_text("{}"); tech=root/"infinite";tech.mkdir();(tech/"README.md").write_text("---\nname: infinite\nkind: user\n---\n")
for i in range(64):
 folder=tech/f"{('répétition' if i%7==0 else 'alpha' if i%5==0 else 'document')}{i:03}";folder.mkdir()
 for j in range(8):
  name=("répétition" if (i+j)%7==0 else "alpha" if (i+j)%5==0 else "document")+f"{j:02}.txt"
  (folder/name).write_text(f"shared physical document {i} {j} repeated corpus\n")
terms=("alpha","alphx000","répétition","répétitixn000","qzxvjkqp","🐙界🐙界🐙");rows=[]
try:
 for iteration in range(3):
  for term in terms:
   for name in (list(subjects) if iteration%2==0 else list(reversed(subjects))):
    start=time.monotonic_ns(); p=subprocess.run([subjects[name],"--repo",str(root),"--lang=en","--json","tree","monorepo",term],cwd=root,capture_output=True,timeout=60); row={"iteration":iteration,"term":term,"subject":name,"ms":(time.monotonic_ns()-start)/1e6,"exit":p.returncode,"stdoutSha256":hashlib.sha256(p.stdout).hexdigest(),"stdoutBytes":len(p.stdout),"stderrSha256":hashlib.sha256(p.stderr).hexdigest()};rows.append(row); row["stdout"]=p.stdout.decode(errors="replace"); assert p.returncode==0,(row,p.stderr[-1000:]);json.loads(p.stdout)
 assert hashes=={k:sha(p) for k,p in subjects.items()}
 assert all(r["stdoutBytes"]>174 for r in rows if r["term"] in ("alpha","alphx000","répétition","répétitixn000")), "positive corpus was empty"
 for term in terms:assert len({r["stdoutSha256"] for r in rows if r["term"]==term})==1,term
finally:
 report={"subjects":hashes,"rows":rows,"medians":{q:{n:statistics.median(r["ms"] for r in rows if r["term"]==q and r["subject"]==n) for n in subjects if any(r["term"]==q and r["subject"]==n for r in rows)} for q in terms}}; (G/"routes/search-pruning-public.json").write_text(json.dumps(report,ensure_ascii=False,indent=2)); print(json.dumps(report["medians"],ensure_ascii=False))
