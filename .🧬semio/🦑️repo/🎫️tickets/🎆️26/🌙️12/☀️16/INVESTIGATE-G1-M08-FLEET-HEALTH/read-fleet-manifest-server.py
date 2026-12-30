from pathlib import Path
import base64,hashlib,json,os,subprocess
root=Path.cwd()
info=json.loads((Path(__file__).parent/"🗑️generated/build-mode-extraction.json").read_text()); paths=["🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/⌨️command/📦️packages/🦀️rust/Cargo.toml","🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/⌨️command/🦀️.rs"] ; opened={}
command=["repo","fleet","mesh","call","g1-server","read","--json","--input="+json.dumps({"paths":paths},ensure_ascii=False)]
env={**os.environ,"SEMIO_REPO_SELF_REINSTALL":"off"}
report=Path(__file__).parent/"fleet-manifest-server-head.md"
lines=["# Held Paths at Server","","Read-only, point-in-time gate comparison. It does not establish an atomic fleet head or permit a blind conflict resolution.",""]
try:
 result=subprocess.run(command,capture_output=True,text=True,check=True,timeout=50,env=env)
 answer=json.loads(result.stdout)["result"]
 for row in answer.get("rows",[]):
  path=row.get("path")
  if "base64" not in row:
   lines.append("- %s: %s"%(path,row.get("error")));continue
  data=base64.b64decode(row["base64"]);digest=hashlib.sha256(data).hexdigest()
  if digest!=row.get("sha256"):raise ValueError("server content digest mismatch")
  folder=root/".cache/f/preserved-held"/digest;folder.mkdir(parents=True,exist_ok=True);target=folder/"payload";assert not target.is_symlink()
  try:fd=os.open(target,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600)
  except FileExistsError:assert hashlib.sha256(target.read_bytes()).hexdigest()==digest
  else:
   with os.fdopen(fd,"wb") as stream:stream.write(data);stream.flush();os.fsync(stream.fileno())
  current=root/path;local=hashlib.sha256(current.read_bytes()).hexdigest() if current.is_file() else None
  held=opened.get(path,{})
  lines.append("- %s: server %s; local %s; held incoming %s."%(path,digest,local,held.get("sha256")))
 lines.append("\nUnreturned paths: "+repr(answer.get("rest",[])))
 print("server rows",len(answer.get("rows",[])),"remaining",len(answer.get("rest",[])))
except (OSError,ValueError,KeyError,subprocess.SubprocessError) as error:
 lines.append("Read failed or timed out: "+type(error).__name__)
 detail=getattr(error,"stderr",None)
 if detail:lines.append("Diagnostic tail: "+(detail.decode(errors="replace") if isinstance(detail,bytes) else str(detail))[-1200:])
 print("read failed",type(error).__name__)
report.write_text("\n".join(lines)+"\n")
