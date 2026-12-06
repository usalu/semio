"""🔬 Observe real registered inherit-mode Python and Node children."""
import hashlib,json,os,subprocess,sys,tempfile
from pathlib import Path
T=Path(__file__).resolve().parent;G=T/"🗑️generated";root=next(p for p in T.parents if (p/"Cargo.toml").exists());cli=Path(sys.argv[1]).resolve();actor=G/"capacity-lock-actor";rows=[]
base={k:v for k,v in os.environ.items() if not k.startswith("SEMIO_HOST_CAPACITY_") and k not in ("SEMIO_RUN_DIRECTORY","SEMIO_RUN_ID","SEMIO_SCHEDULED_JOB","SEMIO_TOOL_REPO","SEMIO_REPO_BINARY")};base["SEMIO_REPO_PROFILE"]="1"
cases=[("python",["-c","import json,os;print(json.dumps(dict(grant=bool(os.getenv(\"SEMIO_HOST_CAPACITY_GRANT\")),job=bool(os.getenv(\"SEMIO_SCHEDULED_JOB\")),pid=os.getpid())))"]),("node",["-e","console.log(JSON.stringify({grant:!!process.env.SEMIO_HOST_CAPACITY_GRANT,job:!!process.env.SEMIO_SCHEDULED_JOB,pid:process.pid}))"])]
with tempfile.TemporaryDirectory(prefix="tool-inherit-",dir=G) as d:
 for language in ("en","de"):
  for tool,args in cases:
   for light in (False,True):
    for marked in (False,True):
     gate=Path(d)/f"{language}-{tool}-{light}-{marked}"
     if marked:subprocess.run([actor,"--init",gate],capture_output=True,check=True)
     else:gate.mkdir()
     env=dict(base,SEMIO_HOST_CAPACITY_DIRECTORY=str(gate));cmd=[str(cli),"--repo",str(root),"--lang="+language,"tools","exec",*(["--light"] if light else []),tool,"--",*args];r=subprocess.run(cmd,cwd=root,env=env,capture_output=True,timeout=40);err=r.stderr.decode(errors="replace");out=r.stdout.decode(errors="replace");row=dict(language=language,tool=tool,light=light,marked=marked,status=r.returncode,stdout=out,stderr=err);rows.append(row)
     if r.returncode==0:
      child=json.loads(out);assert child["grant"]==(not light) and not child["job"] and child["pid"]>0,row
     else:assert marked and not light and not out,row
receipt=dict(binary=str(cli),sha256=hashlib.sha256(cli.read_bytes()).hexdigest(),cases=rows);(G/("routes/tools-inherit-"+cli.parent.name+".json")).write_text(json.dumps(receipt,ensure_ascii=False,indent=2));print(json.dumps(dict(sha256=receipt["sha256"],cases=[{k:v for k,v in r.items() if k not in ("stderr","stdout")} for r in rows])))
