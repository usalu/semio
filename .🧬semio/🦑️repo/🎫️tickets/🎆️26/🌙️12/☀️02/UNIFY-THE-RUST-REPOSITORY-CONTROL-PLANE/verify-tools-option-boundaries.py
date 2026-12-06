"""🧭 Observe public light/capture routing without modifying tool policy."""
import hashlib,json,os,subprocess,sys,tempfile
from pathlib import Path
T=Path(__file__).resolve().parent;G=T/"🗑️generated";root=next(p for p in T.parents if (p/"Cargo.toml").exists());cli=Path(sys.argv[1]).resolve();actor=G/"capacity-lock-actor";rows=[]
base={k:v for k,v in os.environ.items() if not k.startswith("SEMIO_HOST_CAPACITY_") and k not in ("SEMIO_RUN_DIRECTORY","SEMIO_RUN_ID","SEMIO_SCHEDULED_JOB","SEMIO_TOOL_REPO","SEMIO_REPO_BINARY")};base["SEMIO_REPO_PROFILE"]="1"
with tempfile.TemporaryDirectory(prefix="tool-options-",dir=G) as d:
 for language in ("en","de"):
  for option in ("--light","--capture-tool-v1"):
   for marked in (False,True):
    gate=Path(d)/f"{language}-{option}-{marked}"
    if marked:subprocess.run([actor,"--init",gate],capture_output=True,check=True)
    else:gate.mkdir()
    env=dict(base,SEMIO_HOST_CAPACITY_DIRECTORY=str(gate));cmd=[str(cli),"--repo",str(root),"--lang="+language,"tools","exec",option,"go","--","version"];r=subprocess.run(cmd,cwd=root,env=env,capture_output=True,timeout=40);err=r.stderr.decode(errors="replace");out=r.stdout.decode(errors="replace");rows.append(dict(language=language,option=option,marked=marked,status=r.returncode,stdout=out,stderr=err))
    if not marked:
     assert r.returncode==0 and "door.runtime" in err,(r.returncode,err)
     if option=="--capture-tool-v1":assert json.loads(out)["stdout"].startswith("go version go")
     else:assert out.startswith("go version go")
    else:assert r.returncode!=0 and not out and "physical writer" in err,(r.returncode,out,err)
receipt=dict(binary=str(cli),sha256=hashlib.sha256(cli.read_bytes()).hexdigest(),cases=rows);(G/("routes/tools-option-boundaries-"+cli.parent.name+".json")).write_text(json.dumps(receipt,ensure_ascii=False,indent=2));print(json.dumps(dict(sha256=receipt["sha256"],cases=[{k:v for k,v in r.items() if k not in ("stderr","stdout")} for r in rows])))
