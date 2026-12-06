"""📐 Inspect actual public tool grants on an explicitly declared small host."""
import hashlib,json,os,subprocess,sys,tempfile,time
from pathlib import Path
T=Path(__file__).resolve().parent;G=T/"🗑️generated";root=next(p for p in T.parents if (p/"Cargo.toml").exists());cli=Path(sys.argv[1]).resolve();marked=sys.argv[2]=="native";actor=G/"capacity-lock-actor";rows=[]
base={k:v for k,v in os.environ.items() if not k.startswith("SEMIO_HOST_CAPACITY_") and k not in ("SEMIO_RUN_DIRECTORY","SEMIO_RUN_ID","SEMIO_SCHEDULED_JOB","SEMIO_TOOL_REPO","SEMIO_REPO_BINARY")};base["SEMIO_REPO_PROFILE"]="1"
with tempfile.TemporaryDirectory(prefix="small-tool-",dir=G) as d:
 scope=Path(d);tool=scope/"go";tool.write_text("#!"+sys.executable+"\n"+"import json,os,pathlib,time\np=pathlib.Path(os.environ[\"GO_PROOF_CONTROL\"]);p.joinpath(\"ready\").write_text(json.dumps({\"pid\":os.getpid(),\"grant\":os.getenv(\"SEMIO_HOST_CAPACITY_GRANT\"),\"job\":os.getenv(\"SEMIO_SCHEDULED_JOB\")}))\nwhile not p.joinpath(\"release\").exists():time.sleep(.02)\nprint(\"owned-small-host-child\")\n");tool.chmod(0o700)
 for lang in ("en","de"):
  for args,total,expected in (([(["version"],2048,256)] if os.environ.get("SEMIO_PROOF_TOTAL")=="2048" else [(["version"],4096,512),(["build","--help"],4096,1280)])):
   control=scope/(lang+str(total)+args[0]);control.mkdir();gate=control/"gate"
   if marked:subprocess.run([actor,"--init",gate],capture_output=True,check=True)
   else:gate.mkdir()
   env=dict(base,SEMIO_HOST_CAPACITY_DIRECTORY=str(gate),SEMIO_HOST_CAPACITY_TOTAL_MEGABYTES=str(total),SEMIO_HOST_CAPACITY_CORES="2",SEMIO_TOOL_GO=str(tool),GO_PROOF_CONTROL=str(control));
   if os.environ.get("SEMIO_PROOF_INTERACTIVE")=="1":env["SEMIO_HOST_CAPACITY_PRIORITY"]="interactive"
   cmd=[str(cli),"--repo",str(root),"--lang="+lang,"tools","exec","go","--",*args];child=subprocess.Popen(cmd,cwd=root,env=env,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
   try:
    deadline=time.monotonic()+8
    while not (control/"ready").exists() and child.poll() is None and time.monotonic()<deadline:time.sleep(.02)
    if not (control/"ready").exists():
     pending=[json.loads(f.read_text()) for f in (gate/"queue").glob("*.json")];child.terminate();out,err=child.communicate(timeout=10);rows.append(dict(language=lang,args=args,total=total,expected=expected,queued=pending,stderr=err.decode(errors="replace"),retired=not list((gate/"grants").glob("*.json"))));continue
    info=json.loads((control/"ready").read_text()); files=list((gate/"grants").glob("*.json"));observed=[json.loads(f.read_text()) for f in files];matches=[v for v in observed if v.get("id")==info["grant"]];assert len(matches)==1 and info["job"] is None,(info,observed)
    (control/"release").touch();out,err=child.communicate(timeout=15);assert child.returncode==0 and out==b"owned-small-host-child\n",(child.returncode,out,err)
    assert not list((gate/"grants").glob("*.json"));rows.append(dict(language=lang,args=args,total=total,expected=expected,grant=matches[0],stderr=err.decode(errors="replace"),retired=True))
   finally:
    if child.poll() is None:child.kill();child.communicate()
receipt=dict(binary=str(cli),sha256=hashlib.sha256(cli.read_bytes()).hexdigest(),marked=marked,cases=rows);(G/("routes/tools-small-host-"+cli.parent.name+"-"+sys.argv[2]+("-interactive" if os.environ.get("SEMIO_PROOF_INTERACTIVE")=="1" else "")+("-2048" if os.environ.get("SEMIO_PROOF_TOTAL")=="2048" else "")+".json")).write_text(json.dumps(receipt,indent=2,ensure_ascii=False));print(json.dumps(receipt,ensure_ascii=False))
