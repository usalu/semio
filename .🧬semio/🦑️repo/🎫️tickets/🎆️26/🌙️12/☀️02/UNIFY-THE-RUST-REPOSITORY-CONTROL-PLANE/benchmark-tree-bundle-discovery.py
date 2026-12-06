"""⏱️ Alternate public tree and export on the same owned multi-bundle root."""
from pathlib import Path
import hashlib,json,os,statistics,subprocess,tempfile,time
T=Path(__file__).parent;G=T/"🗑️generated";root=Path.cwd();subjects={"before":G/"cs/snapshot-all-input-8807728766dc/repo","after":G/"cs/query-root-016ed0539edb/repo"};sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest();before={k:sha(p) for k,p in subjects.items()};rows=[]
with tempfile.TemporaryDirectory(prefix="tree-bench-",dir=G) as d:
 b=Path(d)/"selected";b.mkdir();(b/"package.json").write_text("{\"workspaces\":[]}");(b/"📋️project.json").write_text("{}");tech=b/"infinite";tech.mkdir();(tech/"README.md").write_text("---\nname: infinite\nkind: user\n---\n")
 for i in range(32):x=tech/f"b{i:03}";x.mkdir();(x/"leaf.txt").write_text(str(i))
 for i in range(3):
  for command in ("tree","export"):
   for name in (["before","after"] if i%2==0 else ["after","before"]):
    out=Path(d)/f"{command}-{i}-{name}.jsonl";args=["tree","monorepo"] if command=="tree" else ["export",str(out)];t=time.monotonic_ns()
    try:p=subprocess.run([subjects[name],"--repo",str(b),"--json",*args],cwd=root,capture_output=True,timeout=60);rows.append({"i":i,"command":command,"subject":name,"ms":(time.monotonic_ns()-t)/1e6,"exit":p.returncode,"bytes":len(p.stdout),"eventBytes":out.stat().st_size if out.exists() else None});assert p.returncode==0,p.stderr
    except subprocess.TimeoutExpired:rows.append({"i":i,"command":command,"subject":name,"timeout":True});raise
assert before=={k:sha(p) for k,p in subjects.items()};report={"subjects":before,"bundles":32,"rows":rows,"medians":{c:{k:statistics.median(r["ms"] for r in rows if r["subject"]==k and r["command"]==c) for k in subjects} for c in ("tree","export")}};(G/"routes/tree-export-bundle-benchmark.json").write_text(json.dumps(report,indent=2));print(json.dumps(report))
