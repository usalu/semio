"""📌 Compare the real tools inventory Cargo pin with Python tomllib."""
import hashlib,json,os,subprocess,sys,tempfile,tomllib
from pathlib import Path
T=Path(__file__).resolve().parent;G=T/"🗑️generated";root=next(p for p in T.parents if (p/"Cargo.toml").exists());candidate=Path(sys.argv[1]).resolve();predecessor=Path(sys.argv[2]).resolve();rows=[]
cases=[("normal","[toolchain]\nchannel = \"nightly-2026-07-20\"\n"),("commented-quoted","[other]\nchannel=\"beta\"\n[toolchain] # pinned\n\"channel\" = \"stable\" # comment\n"),("dotted","toolchain.channel=\"1.90.0\"\n"),("unicode-escape","toolchain.channel=\"1.9\\u0030.0\"\n"),("unrelated","[other]\nchannel=\"beta\"\n[toolchain]\nprofile=\"minimal\"\n"),("top-level","channel=\"nightly\"\n"),("duplicate","[toolchain]\nchannel=\"stable\"\nchannel=\"beta\"\n"),("boolean","toolchain.channel=true\n")]
base={k:v for k,v in os.environ.items() if not k.startswith("SEMIO_") and k!="REPO_ROOT"};base["SEMIO_REPO_PROFILE"]="1"
with tempfile.TemporaryDirectory(prefix="pin-list-",dir=G) as d:
 p=Path(d);(p/"🧰️framework").symlink_to(root/"🧰️framework",target_is_directory=True);(p/"package.json").write_text(json.dumps({"workspaces":[]}));(p/"📋️project.json").write_text("{}")
 for i,(name,source) in enumerate(cases):
  (p/"rust-toolchain.toml").write_text(source)
  try:value=tomllib.loads(source).get("toolchain",{}).get("channel");expected=value if isinstance(value,str) else None
  except (tomllib.TOMLDecodeError,AttributeError):expected=None
  for label,cli in (("predecessor",predecessor),("candidate",candidate)):
   env=dict(base,SEMIO_WORKSPACE_ROOT=str(p),REPO_ROOT=str(p));cmd=[str(cli),"--repo",str(p),"--lang="+("de" if i%2 else "en"),"tools","list","--json"];r=subprocess.run(cmd,cwd=p,env=env,capture_output=True,timeout=20);assert r.returncode==0,(name,label,r.stderr);inventory=json.loads(r.stdout);entry=next(x for x in inventory if x["id"]=="cargo");actual=entry["pin"]["version"];row=dict(case=name,subject=label,expected=expected,actual=actual,stderr=r.stderr.decode(errors="replace"));rows.append(row)
   if label=="candidate":assert actual==expected,row
receipt=dict(candidateSha256=hashlib.sha256(candidate.read_bytes()).hexdigest(),predecessorSha256=hashlib.sha256(predecessor.read_bytes()).hexdigest(),cases=rows);(G/"routes"/("tools-list-cargo-pin-"+receipt["candidateSha256"][:12]+".json")).write_text(json.dumps(receipt,indent=2,ensure_ascii=False));print(json.dumps(dict(candidate=receipt["candidateSha256"],predecessor=receipt["predecessorSha256"],rows=[{k:v for k,v in r.items() if k!="stderr"} for r in rows]),ensure_ascii=False))
