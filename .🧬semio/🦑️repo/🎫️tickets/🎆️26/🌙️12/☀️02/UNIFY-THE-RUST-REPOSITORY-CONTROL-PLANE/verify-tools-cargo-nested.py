"""🪆 Compare real nested Cargo authority on private physical gates."""
import hashlib,json,os,subprocess,sys,tempfile,time
from pathlib import Path
T=Path(__file__).resolve().parent;G=T/"🗑️generated";root=next(p for p in T.parents if (p/"Cargo.toml").exists());cli=Path(sys.argv[1]).resolve();marked=sys.argv[2] in ("native","candidate");actor=G/"capacity-lock-actor";rows=[]
base={k:v for k,v in os.environ.items() if not k.startswith("SEMIO_HOST_CAPACITY_") and k not in ("SEMIO_RUN_DIRECTORY","SEMIO_RUN_ID","SEMIO_SCHEDULED_JOB","SEMIO_TOOL_REPO","SEMIO_REPO_BINARY","SEMIO_TOOL_CARGO")};base.update(SEMIO_REPO_PROFILE="1",CARGO_NET_OFFLINE="true")
with tempfile.TemporaryDirectory(prefix="cargo-nested-",dir=os.environ.get("SEMIO_PROOF_SHORT_BASE",str(G))) as d:
 p=Path(d);(p/"src").mkdir();(p/"src/main.rs").write_text("fn main(){println!(\"owned-cargo-proof\");}\n");(p/"Cargo.toml").write_text("[package]\nname = \"owned-cargo-proof\"\nversion = \"0.1.0\"\nedition = \"2021\"\n[workspace]\n");(p/"rust-toolchain.toml").write_text("[toolchain]\nchannel = \"nightly-2026-07-20\"\n");tool=p/"cargo-override";tool.write_text("#!"+sys.executable+"\n"+"import json,os,sys\nprint(json.dumps(dict(args=sys.argv[1:],jobs=os.getenv(\"CARGO_BUILD_JOBS\"),toolchain=os.getenv(\"RUSTUP_TOOLCHAIN\"),grant=bool(os.getenv(\"SEMIO_HOST_CAPACITY_GRANT\")),job=bool(os.getenv(\"SEMIO_SCHEDULED_JOB\"))),ensure_ascii=False))\nsys.exit(7)\n");tool.chmod(0o700)
 for lang in ("en","de"):
  for case in ("actual","override","rustup"):
   gate=p/(lang+case);
   if marked:subprocess.run([actor,"--init",gate],capture_output=True,check=True)
   else:gate.mkdir()
   env=dict(base,SEMIO_HOST_CAPACITY_DIRECTORY=str(gate),SEMIO_SCHEDULER_DIRECTORY=str(p/("scheduler-"+lang+case)),CARGO_TARGET_DIR=str(p/("target-"+lang+case)));
   if case=="override":env["SEMIO_TOOL_CARGO"]=str(tool)
   words=["rustup","--","run","nightly-2026-07-20","cargo","build","--offline","-j9"] if case=="rustup" else ["cargo","--","build","--offline","-j9"]
   cmd=[str(cli),"--repo",str(root),"--lang="+lang,"capacity","run","--memory=3584","--cpu=1","--",str(cli),"--repo",str(root),"--lang="+lang,"tools","exec","--cwd",str(p),*words];process=subprocess.Popen(cmd,cwd=root,env=env,stdout=subprocess.PIPE,stderr=subprocess.PIPE);max_grants=0;until=time.monotonic()+90
   while process.poll() is None and time.monotonic()<until:
    max_grants=max(max_grants,len(list((gate/"grants").glob("*.json"))));time.sleep(.01)
   if process.poll() is None:process.kill();process.communicate();raise TimeoutError(case)
   out,err=process.communicate();r=subprocess.CompletedProcess(cmd,process.returncode,out,err);executable=p/("target-"+lang+case)/"debug/owned-cargo-proof";actual=subprocess.run([executable],capture_output=True,timeout=10) if case in ("actual","rustup") and executable.exists() else None;row=dict(language=lang,case=case,status=r.returncode,stdout=r.stdout.decode(errors="replace"),stderr=r.stderr.decode(errors="replace"),actualExit=actual.returncode if actual else None,actualOutput=actual.stdout.decode() if actual else None,grants=[f.name for f in (gate/"grants").glob("*.json")],maxGrants=max_grants);rows.append(row);assert not row["grants"] and max_grants==1,row
   if sys.argv[2]=="candidate":
    assert row["stderr"].count("capacity.native.scheduler")==1 and "cli.native.served" in row["stderr"] and "door.runtime" not in row["stderr"],row
    if case=="override":
     assert r.returncode==7,row;item=json.loads(row["stdout"]);assert item["args"]==["build","--offline","-j1"] and item["jobs"]=="1" and item["toolchain"]=="nightly-2026-07-20-aarch64-apple-darwin" and item["grant"] and item["job"],item
    else:assert r.returncode==0 and actual and actual.returncode==0 and actual.stdout==b"owned-cargo-proof\n",row
receipt=dict(binary=str(cli),sha256=hashlib.sha256(cli.read_bytes()).hexdigest(),marked=marked,cases=rows);(G/("routes/tools-cargo-nested-"+cli.parent.name+"-"+sys.argv[2]+".json")).write_text(json.dumps(receipt,indent=2,ensure_ascii=False));print(json.dumps(receipt,ensure_ascii=False))
