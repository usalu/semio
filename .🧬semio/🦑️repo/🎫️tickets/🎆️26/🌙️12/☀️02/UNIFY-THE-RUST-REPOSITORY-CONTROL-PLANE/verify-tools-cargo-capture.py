"""📷 Compare retained/native structured Cargo capture and probe custody."""
import hashlib,json,os,subprocess,sys,tempfile,time
from pathlib import Path
T=Path(__file__).resolve().parent;G=T/"🗑️generated";root=next(p for p in T.parents if (p/"Cargo.toml").exists());cli=Path(sys.argv[1]).resolve();marked=sys.argv[2] in ("native","candidate");candidate=sys.argv[2]=="candidate";actor=G/"capacity-lock-actor";rows=[]
base={k:v for k,v in os.environ.items() if not k.startswith("SEMIO_HOST_CAPACITY_") and k not in ("SEMIO_RUN_DIRECTORY","SEMIO_RUN_ID","SEMIO_SCHEDULED_JOB","SEMIO_TOOL_REPO","SEMIO_REPO_BINARY")};base.update(SEMIO_REPO_PROFILE="1",CARGO_BUILD_JOBS="9")
with tempfile.TemporaryDirectory(prefix="cargo-capture-",dir=G) as d:
 scope=Path(d)
 for tool in ("cargo","rustup"):
  p=scope/tool;p.write_text("#!"+sys.executable+"\n"+"import json,os,sys,time\nfrom pathlib import Path\na=sys.argv[1:];row=dict(args=a,jobs=os.getenv(\"CARGO_BUILD_JOBS\"),toolchain=os.getenv(\"RUSTUP_TOOLCHAIN\"),grant=os.getenv(\"SEMIO_HOST_CAPACITY_GRANT\"),job=os.getenv(\"SEMIO_SCHEDULED_JOB\"));open(os.environ[\"CARGO_PROOF_TRACE\"],\"a\").write(json.dumps(row)+\"\\n\");time.sleep(float(os.getenv(\"CARGO_PROOF_SLEEP\",\".12\")))\nif a==[\"--version\"]:print(Path(sys.argv[0]).name+\" 1.2.3\");sys.exit(0)\nprint(json.dumps(row));print(\"bounded-child-stderr\",file=sys.stderr);sys.exit(7 if \"fail\" in a else 0)\n");p.chmod(0o700)
 for lang in ("en","de"):
  for delegated in (False,True):
   for probe in (False,True):
    for fail in (False,True):
     if os.environ.get("SEMIO_CAPTURE_SLOW")=="1" and (lang!="en" or delegated or probe):continue
     tag=f"{lang}-{delegated}-{probe}-{fail}";gate=scope/tag
     if marked:subprocess.run([actor,"--init",gate],capture_output=True,check=True)
     else:gate.mkdir()
     trace=scope/(tag+".jsonl");env=dict(base,SEMIO_HOST_CAPACITY_DIRECTORY=str(gate),SEMIO_HOST_CAPACITY_CORES="1",SEMIO_TOOL_CARGO=str(scope/"cargo"),SEMIO_TOOL_RUSTUP=str(scope/"rustup"),CARGO_PROOF_TRACE=str(trace));
     if os.environ.get("SEMIO_CAPTURE_SLOW")=="1":env["CARGO_PROOF_SLEEP"]="2.5"
     tool="rustup" if delegated else "cargo";tail=(["run","nightly-2026-07-20","cargo"] if delegated else [])+["build","-j9"]+(["fail"] if fail else []);flags=["--capture-tool-v1"]+(["--expect-tool-probe="+tool+" 1.2.3"] if probe else []);cmd=[str(cli),"--repo",str(root),"--lang="+lang,"tools","exec",*flags,tool,"--",*tail];proc=subprocess.Popen(cmd,cwd=root,env=env,stdout=subprocess.PIPE,stderr=subprocess.PIPE);max_grants=0;until=time.monotonic()+45
     while proc.poll() is None and time.monotonic()<until:
      max_grants=max(max_grants,len(list((gate/"grants").glob("*.json"))));time.sleep(.01)
     if proc.poll() is None:proc.kill();proc.communicate();raise TimeoutError(tag)
     out,err=proc.communicate();calls=[json.loads(line) for line in trace.read_text().splitlines()] if trace.exists() else [];row=dict(language=lang,delegated=delegated,probe=probe,fail=fail,status=proc.returncode,stdout=out.decode(errors="replace"),stderr=err.decode(errors="replace"),calls=calls,maxGrants=max_grants,retired=not list((gate/"grants").glob("*.json")),estimateExists=(gate/"estimates.json").exists());rows.append(row);assert row["retired"]
     if not marked or candidate:
      assert proc.returncode==0 and len(calls)==(2 if probe else 1) and max_grants==1,row;result=json.loads(out);assert result["status"]==(7 if fail else 0) and result["signal"] is None and "bounded-child-stderr" in result["stderr"],row
      ids={x["grant"] for x in calls};assert len(ids)==1 and None not in ids and all(x["job"] is None for x in calls),row
      body=calls[-1];assert body["jobs"]=="1" and "-j1" in body["args"] and body["toolchain"].startswith("nightly-2026-07-20"),row
     else:assert proc.returncode!=0 and not calls,row
receipt=dict(binary=str(cli),sha256=hashlib.sha256(cli.read_bytes()).hexdigest(),marked=marked,cases=rows);(G/("routes/tools-cargo-capture-"+cli.parent.name+"-"+sys.argv[2]+("-slow" if os.environ.get("SEMIO_CAPTURE_SLOW")=="1" else "")+".json")).write_text(json.dumps(receipt,indent=2,ensure_ascii=False));print(json.dumps(dict(sha256=receipt["sha256"],cases=[{k:v for k,v in r.items() if k not in ("stderr","stdout","calls")} for r in rows]),ensure_ascii=False))
