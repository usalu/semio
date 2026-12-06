"""⏱️ Alternate public nonmatching tree searches against identical physical checkout."""
from pathlib import Path
import atexit,hashlib,json,os,statistics,subprocess,time,tempfile,shutil
T=Path(__file__).parent;G=T/"🗑️generated";root=Path.cwd();subjects={"before":G/"cs/scoped-trees-c5d5c05a9aad/repo","after":Path(os.environ.get("SEMIO_TREE_BENCH_CANDIDATE",str(G/"cs/tree-fuzzy-72347262fd8d/repo")))};sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest();before={k:sha(p) for k,p in subjects.items()};rows=[];owned=Path(tempfile.mkdtemp(prefix="fuzzy-public-",dir=G));atexit.register(shutil.rmtree,owned,ignore_errors=True);fixture=owned/"workspace";fixture.mkdir();(fixture/"package.json").write_text("{\"workspaces\":[]}");(fixture/"📋️project.json").write_text("{}");tech=fixture/"infinite";tech.mkdir();(tech/"README.md").write_text("---\nname: infinite\nkind: user\n---\n")
for i in range(64):
 folder=tech/f"bundle{i:03}";folder.mkdir()
 for j in range(8):(folder/f"definition{j:02}.txt").write_text(f"physical source fixture {i} {j}\n")
for i in range(3):
 for term in ("qzxv","qzxvjkqp"):
  for name in (["before","after"] if i%2==0 else ["after","before"]):
   t=time.monotonic_ns();p=subprocess.run([subjects[name],"--repo",str(fixture),"--lang=en","--json","tree","monorepo",term],cwd=fixture,capture_output=True,timeout=60);rows.append({"i":i,"term":term,"subject":name,"ms":(time.monotonic_ns()-t)/1e6,"exit":p.returncode,"output":hashlib.sha256(p.stdout).hexdigest(),"stderr":hashlib.sha256(p.stderr).hexdigest()});assert p.returncode==0,(name,p.stderr[-1000:])
assert before=={k:sha(p) for k,p in subjects.items()};report={"subjects":before,"rows":rows,"medians":{q:{n:statistics.median(r["ms"] for r in rows if r["term"]==q and r["subject"]==n) for n in subjects} for q in ("qzxv","qzxvjkqp")},"outputsEqual":all(len({r["output"] for r in rows if r["term"]==q})==1 for q in ("qzxv","qzxvjkqp"))};(G/("routes/tree-fuzzy-public-"+os.environ.get("SEMIO_TREE_BENCH_LABEL","benchmark")+".json")).write_text(json.dumps(report,indent=2));print(json.dumps(report))
