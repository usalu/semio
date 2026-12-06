"""🧮 Observe Cargo job caps, toolchain and environment through the public tool owner."""
import hashlib,json,os,re,subprocess,sys,tempfile
from pathlib import Path
T=Path(__file__).resolve().parent;G=T/"🗑️generated";root=next(p for p in T.parents if (p/"Cargo.toml").exists());cli=Path(sys.argv[1]).resolve();marked=len(sys.argv)>2 and sys.argv[2]=="native";actor=G/"capacity-lock-actor";rows=[]
base={k:v for k,v in os.environ.items() if not k.startswith("SEMIO_HOST_CAPACITY_") and k not in ("SEMIO_RUN_DIRECTORY","SEMIO_RUN_ID","SEMIO_SCHEDULED_JOB","SEMIO_TOOL_REPO","SEMIO_REPO_BINARY")};base.update(SEMIO_REPO_PROFILE="1",CARGO_BUILD_JOBS="9")
with tempfile.TemporaryDirectory(prefix="cargo-argv-",dir=G) as d:
 p=Path(d);tool=p/"cargo";tool.write_text("#!"+sys.executable+"\n"+"import json,os,sys\nprint(json.dumps(dict(args=sys.argv[1:],jobs=os.getenv(\"CARGO_BUILD_JOBS\"),toolchain=os.getenv(\"RUSTUP_TOOLCHAIN\"),grant=bool(os.getenv(\"SEMIO_HOST_CAPACITY_GRANT\"))),ensure_ascii=False))\nsys.exit(7)\n");tool.chmod(0o700)
 for i,args in enumerate((["build","-j9"],["build","--jobs=9"],["build","-j","9"],["build"])):
  gate=p/str(i)
  if marked:subprocess.run([actor,"--init",gate],capture_output=True,check=True)
  else:gate.mkdir()
  env=dict(base,SEMIO_HOST_CAPACITY_DIRECTORY=str(gate),SEMIO_TOOL_CARGO=str(tool));cmd=[str(cli),"--repo",str(root),"--lang=en","tools","exec","cargo","--",*args];r=subprocess.run(cmd,cwd=root,env=env,capture_output=True,timeout=60);out=r.stdout.decode(errors="replace");err=r.stderr.decode(errors="replace");row=dict(args=args,status=r.returncode,stdout=out,stderr=err);rows.append(row)
  if not marked:
   assert r.returncode==7,row;item=json.loads(out);assert item["grant"] and item["jobs"] and int(item["jobs"])<=9,row
  else:assert r.returncode!=7 and not out,row
  assert not list((gate/"grants").glob("*.json")),row
receipt=dict(binary=str(cli),sha256=hashlib.sha256(cli.read_bytes()).hexdigest(),marked=marked,cases=rows);(G/("routes/tools-cargo-argv-"+cli.parent.name+"-"+str(marked)+".json")).write_text(json.dumps(receipt,indent=2,ensure_ascii=False));print(json.dumps(receipt,ensure_ascii=False))
