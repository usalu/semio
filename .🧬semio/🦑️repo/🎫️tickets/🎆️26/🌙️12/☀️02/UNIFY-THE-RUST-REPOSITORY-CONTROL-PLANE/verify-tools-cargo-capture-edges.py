"""🧪 Exercise capture probe mismatch and a genuine enclosing capacity grant."""
import hashlib,json,os,subprocess,sys,tempfile,time
from pathlib import Path
T=Path(__file__).resolve().parent;G=T/"🗑️generated";root=next(p for p in T.parents if (p/"Cargo.toml").exists());cli=Path(sys.argv[1]).resolve();marked=sys.argv[2]=="candidate";actor=G/"capacity-lock-actor";rows=[]
base={k:v for k,v in os.environ.items() if not k.startswith("SEMIO_HOST_CAPACITY_") and k not in ("SEMIO_RUN_DIRECTORY","SEMIO_RUN_ID","SEMIO_SCHEDULED_JOB","SEMIO_TOOL_REPO","SEMIO_REPO_BINARY")};base.update(SEMIO_REPO_PROFILE="1",CARGO_BUILD_JOBS="9")
with tempfile.TemporaryDirectory(prefix="cargo-capture-edge-",dir=G) as d:
 scope=Path(d);tool=scope/"cargo";tool.write_text("#!"+sys.executable+"\n"+"import json,os,sys,time\na=sys.argv[1:];row=dict(args=a,grant=os.getenv(\"SEMIO_HOST_CAPACITY_GRANT\"),job=os.getenv(\"SEMIO_SCHEDULED_JOB\"),jobs=os.getenv(\"CARGO_BUILD_JOBS\"));open(os.environ[\"CARGO_PROOF_TRACE\"],\"a\").write(json.dumps(row)+\"\\n\");time.sleep(.12)\nif a==[\"--version\"]:print(\"cargo 1.2.3\");sys.exit(0)\nprint(json.dumps(row));sys.exit(0)\n");tool.chmod(0o700)
 for lang in ("en","de"):
  for nested in (False,True):
   for mismatch in (False,True):
    tag=f"{lang}-{nested}-{mismatch}";gate=scope/tag
    if marked:subprocess.run([actor,"--init",gate],capture_output=True,check=True)
    else:gate.mkdir()
    trace=scope/(tag+".jsonl");env=dict(base,SEMIO_HOST_CAPACITY_DIRECTORY=str(gate),SEMIO_HOST_CAPACITY_CORES="1",SEMIO_SCHEDULER_DIRECTORY=str(scope/(tag+"-scheduler")),SEMIO_TOOL_CARGO=str(tool),CARGO_PROOF_TRACE=str(trace));inner=[str(cli),"--repo",str(root),"--lang="+lang,"tools","exec","--capture-tool-v1","--expect-tool-probe="+("wrong" if mismatch else "cargo 1.2.3"),"cargo","--","build","-j9"];cmd=([str(cli),"--repo",str(root),"--lang="+lang,"capacity","run","--memory=3584","--cpu=1","--"] if nested else [])+inner;proc=subprocess.Popen(cmd,cwd=root,env=env,stdout=subprocess.PIPE,stderr=subprocess.PIPE);maxg=0;until=time.monotonic()+70
    while proc.poll() is None and time.monotonic()<until:maxg=max(maxg,len(list((gate/"grants").glob("*.json"))));time.sleep(.01)
    if proc.poll() is None:proc.kill();proc.communicate();raise TimeoutError(tag)
    out,err=proc.communicate();calls=[json.loads(line) for line in trace.read_text().splitlines()] if trace.exists() else [];row=dict(language=lang,nested=nested,mismatch=mismatch,status=proc.returncode,stdout=out.decode(errors="replace"),stderr=err.decode(errors="replace"),calls=calls,maxGrants=maxg,retired=not list((gate/"grants").glob("*.json")));rows.append(row);assert row["retired"] and maxg==1,row
    assert len(calls)==(1 if mismatch else 2) and len({x["grant"] for x in calls})==1 and all(bool(x["job"])==nested for x in calls),row
    if mismatch:assert proc.returncode!=0 and not out,row
    else:assert proc.returncode==0 and json.loads(out)["status"]==0 and calls[-1]["args"]==["build","-j1"] and calls[-1]["jobs"]=="1",row
receipt=dict(binary=str(cli),sha256=hashlib.sha256(cli.read_bytes()).hexdigest(),marked=marked,cases=rows);(G/("routes/tools-cargo-capture-edges-"+cli.parent.name+"-"+sys.argv[2]+".json")).write_text(json.dumps(receipt,indent=2,ensure_ascii=False));print(json.dumps(dict(sha256=receipt["sha256"],cases=[{k:v for k,v in r.items() if k not in ("stderr","stdout","calls")} for r in rows])))
