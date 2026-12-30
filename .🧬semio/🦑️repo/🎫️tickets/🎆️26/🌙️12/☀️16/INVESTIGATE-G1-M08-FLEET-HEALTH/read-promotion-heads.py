from pathlib import Path
import base64,hashlib,json,os,subprocess
root=Path.cwd();ticket=Path(__file__).parent;recovery=root/".cache/f/preserved-held";opened={}
for row in map(json.loads,(root/".cache/f/conflicts/events.jsonl").read_text().splitlines()):
 path=row.get("path")
 if row.get("event")=="conflict-detected":opened[path]=row
 elif row.get("event")=="conflict-resolved" and path in opened and opened[path].get("hlc")==row.get("hlc"):opened.pop(path)
base="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/"
selected={base+x:{} for x in ("📤️promotion/🟦️.ts","🔁️promoter/🟦️.ts","🚦️trampoline/🟦️.ts")}
request=json.dumps({"paths":list(selected)},ensure_ascii=False)
try:
 result=subprocess.run(["repo","fleet","mesh","call","g1-server","read","--json","--input="+request],capture_output=True,text=True,timeout=20,check=True,env={**os.environ,"SEMIO_REPO_SELF_REINSTALL":"off"})
 rows=json.loads(result.stdout)["result"]["rows"];found=[]
 for row in rows:
  data=base64.b64decode(row["base64"]);digest=hashlib.sha256(data).hexdigest()
  if digest!=row["sha256"]:raise ValueError("peer digest mismatch")
  folder=recovery/digest;folder.mkdir(parents=True,exist_ok=True)
  if recovery.is_symlink() or folder.is_symlink():raise ValueError("unsafe recovery")
  target=folder/"payload"
  if target.is_symlink():raise ValueError("unsafe payload")
  try:fd=os.open(target,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600)
  except FileExistsError:
   if hashlib.sha256(target.read_bytes()).hexdigest()!=digest:raise ValueError("existing mismatch")
  else:
   with os.fdopen(fd,"wb") as stream:stream.write(data);stream.flush();os.fsync(stream.fileno())
  if hashlib.sha256(target.read_bytes()).hexdigest()!=digest:raise ValueError("backup mismatch")
  found.append((row["path"],digest,hashlib.sha256((root/row["path"]).read_bytes()).hexdigest()==digest))
 status="rows "+repr(found)+"; unreturned "+repr(sorted(set(selected)-{x[0] for x in found}))
except (OSError,ValueError,KeyError,subprocess.SubprocessError) as error:status="incomplete: "+type(error).__name__
(ticket/"promotion-server-heads.md").write_text("# Selected Server Heads\n\nRead-only point-in-time comparison; returned peer bytes were SHA-verified and preserved locally. Later changes are not covered.\n\n"+status+"\n")
print(status)
