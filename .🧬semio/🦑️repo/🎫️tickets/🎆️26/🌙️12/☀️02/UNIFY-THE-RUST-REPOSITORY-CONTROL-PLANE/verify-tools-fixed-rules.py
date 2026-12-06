"""🧪 Compare real public registry rule selection using owned override children."""
import hashlib,json,os,subprocess,sys,tempfile
from pathlib import Path
T=Path(__file__).resolve().parent;G=T/"🗑️generated";root=next(p for p in T.parents if (p/"Cargo.toml").exists());cli=Path(sys.argv[1]).resolve();actor=G/"capacity-lock-actor"
cases=[("cargo",["--version"],"tool-query"),("rustc",["-vV"],"tool-query"),("rustdoc",["--version"],"tool-query"),("rustfmt",["--version"],"tool-format"),("go",["fmt","./fixture"],"tool-format"),("gofmt",["-h"],"tool-format"),("uv",["--version"],"tool-query"),("uv",["python","list"],"tool-query"),("go",["build","--help"],"command"),("bazel",["version"],"command"),("uv",["sync","--help"],"dependencies"),("docker",["version"],"command"),("cargo",["build","--help"],"cargo")]
light=os.environ.get("SEMIO_RULE_LIGHT")=="1"
if light: cases=[("go",["version"],"tool-query"),("cargo",["metadata","--locked","--offline"],"tool-query"),("cargo",["metadata","--frozen"],"tool-query"),("cargo",["metadata","--locked"],"cargo"),("cargo",["test","--frozen"],"cargo"),("uv",["--version"],"tool-query"),("uv",["sync","--help"],"dependencies")]
else: cases=cases[8:] if os.environ.get("SEMIO_RULE_DEFAULTS")=="1" else cases[:8]
base={k:v for k,v in os.environ.items() if not k.startswith("SEMIO_HOST_CAPACITY_") and k not in ("SEMIO_RUN_DIRECTORY","SEMIO_RUN_ID","SEMIO_SCHEDULED_JOB","SEMIO_TOOL_REPO","SEMIO_REPO_BINARY")};base["SEMIO_REPO_PROFILE"]="1"
rows=[]
with tempfile.TemporaryDirectory(prefix="tool-rules-",dir=G) as d:
 scope=Path(d)
 for name in ("cargo","rustc","rustdoc","rustfmt","go","gofmt","uv","bazel","docker"):
  p=scope/name;p.write_text("#!"+sys.executable+"\n"+"import json,os,sys\nprint(json.dumps(dict(program=os.path.basename(sys.argv[0]),args=sys.argv[1:],grant=bool(os.getenv(\"SEMIO_HOST_CAPACITY_GRANT\"))),ensure_ascii=False))\nsys.exit(7)\n");p.chmod(0o700)
 for lang in ("en","de"):
  for index,(tool,args,operation) in enumerate(cases):
   for marked in (False,True):
    gate=scope/f"g-{lang}-{index}-{marked}"
    if marked:subprocess.run([actor,"--init",gate],capture_output=True,check=True)
    else:gate.mkdir()
    env=dict(base,SEMIO_HOST_CAPACITY_DIRECTORY=str(gate),SEMIO_TOOL_CARGO=str(scope/"cargo"),SEMIO_TOOL_GO=str(scope/"go"),SEMIO_TOOL_UV=str(scope/"uv"),SEMIO_TOOL_BAZEL=str(scope/"bazel"),SEMIO_TOOL_DOCKER=str(scope/"docker"));cmd=[str(cli),"--repo",str(root),"--lang="+lang,"tools","exec",*(["--light"] if light else []),tool,"--",*args];r=subprocess.run(cmd,cwd=root,env=env,capture_output=True,timeout=45);err=r.stderr.decode(errors="replace");out=r.stdout.decode(errors="replace");
    row=dict(language=lang,tool=tool,args=args,operation=operation,marked=marked,status=r.returncode,stdout=out,stderr=err);rows.append(row)
    if not marked:
     assert operation in err and (r.returncode==7 and json.loads(out)["grant"] or tool in ("rustc","rustdoc","rustfmt","gofmt") and r.returncode in (0,2)),row
    elif "tools.exec.native-admitted" in err:
     assert row["status"]==rows[-2]["status"] and row["stdout"]==rows[-2]["stdout"] and operation in err and (r.returncode==7 and json.loads(out)["grant"] or tool in ("rustc","rustdoc","rustfmt","gofmt") and r.returncode in (0,2)),row
    else: assert not out,row
  
receipt=dict(binary=str(cli),sha256=hashlib.sha256(cli.read_bytes()).hexdigest(),cases=rows);(G/("routes/tools-fixed-rules-"+cli.parent.name+("-light" if light else "-defaults" if os.environ.get("SEMIO_RULE_DEFAULTS")=="1" else "")+".json")).write_text(json.dumps(receipt,ensure_ascii=False,indent=2));print(json.dumps(dict(sha256=receipt["sha256"],cases=[{k:v for k,v in r.items() if k not in ("stderr","stdout")} for r in rows]),ensure_ascii=False))
