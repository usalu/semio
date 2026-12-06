import hashlib,json,os,statistics,subprocess,sys,time
from pathlib import Path
T=Path(__file__).parent;G=T/"🗑️generated";root=Path.cwd();subject={"installed":Path.home()/".local/bin/repo","successor":Path(json.loads((G/"routes/batch-graph-integrated.json").read_text())["path"])}
cmds={"mcp-dry":["--lang=en","mcp","--dry-run"],"tools-list":["--lang=en","tools","list","--json"],"cache-rust":["--lang=en","cache","status","--area=rust","--json"]};sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest();before={k:sha(v) for k,v in subject.items()};rows=[];env=dict(os.environ);env.pop("SEMIO_REPO_PROFILE",None)
for i in range(5):
 for name,args in cmds.items():
  for key in (["installed","successor"] if i%2==0 else ["successor","installed"]):
   t=time.monotonic_ns()
   try:
    p=subprocess.run([subject[key],*args],cwd=root,env=env,capture_output=True,timeout=20);rows.append(dict(iteration=i,command=name,subject=key,ms=(time.monotonic_ns()-t)/1e6,code=p.returncode,out=hashlib.sha256(p.stdout).hexdigest(),err=hashlib.sha256(p.stderr).hexdigest()))
   except subprocess.TimeoutExpired:rows.append(dict(iteration=i,command=name,subject=key,timeout=True))
assert before=={k:sha(v) for k,v in subject.items()}
report=dict(subjects={k:{"path":str(v),"sha256":before[k]} for k,v in subject.items()},rows=rows,medians={n:{k:statistics.median([r["ms"] for r in rows if r["command"]==n and r["subject"]==k and "ms" in r]) for k in subject} for n in cmds});(G/"routes/agent-operations-current.json").write_text(json.dumps(report,indent=2));print(json.dumps(report["medians"]));print("exits",[(r["command"],r["subject"],r.get("code"),r.get("timeout")) for r in rows if r.get("code")!=0])
