from pathlib import Path
import ast,base64,hashlib,json,os,subprocess,sys
root=Path.cwd();recovery=root/".cache/f/preserved-held"; peer=sys.argv[1]
assert peer in {"g1-server","g1-m02","g1-m03","g1-m07","g1-m10","g1-m11","g1-m13","g1-m14","g1-m17","g1-m12","g1-m16","g1-m06","g1-m20"}
rows=[json.loads(line) for line in (root/".cache/f/unpublished-edits.jsonl").read_text().splitlines() if line.strip()];paths={}
for row in rows:
 value=row.get("local",{}).get("sha256");path=row.get("path")
 if isinstance(path,str) and isinstance(value,str) and len(value)==64 and all(c in "0123456789abcdef" for c in value) and not (recovery/value/"payload").exists():paths.setdefault(path,set()).add(value)
offset=int(sys.argv[2]); report=(Path(__file__).parent/("notice-peer-"+peer+".md")).read_text(); rest=ast.literal_eval(report.split("unreturned: ",1)[1].split("; recovered:",1)[0]); paths={path:paths[path] for path in rest[offset:offset+7] if path in paths}
command=["repo","fleet","mesh","call",peer,"read","--json","--input="+json.dumps({"paths":list(paths)},ensure_ascii=False)];saved=[];lines=["# Notice Peer Search: "+peer,"","Read-only point-in-time current files only. Missing does not prove a version is lost.",""]
try:
 result=subprocess.run(command,capture_output=True,text=True,check=True,timeout=30,env={**os.environ,"SEMIO_REPO_SELF_REINSTALL":"off"});answer=json.loads(result.stdout)["result"]
 for row in answer.get("rows",[]):
  path=row.get("path")
  if "base64" not in row: lines.append("- "+str(path)+": "+str(row.get("error")));continue
  data=base64.b64decode(row["base64"],validate=True);digest=hashlib.sha256(data).hexdigest()
  if digest!=row.get("sha256"):raise ValueError("peer digest mismatch")
  if digest not in paths.get(path,set()):continue
  folder=recovery/digest;folder.mkdir(parents=True,exist_ok=True)
  if recovery.is_symlink() or folder.is_symlink():raise ValueError("unsafe recovery")
  target=folder/"payload"
  if target.is_symlink():raise ValueError("unsafe target")
  try:fd=os.open(target,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600)
  except FileExistsError:
   if hashlib.sha256(target.read_bytes()).hexdigest()!=digest:raise ValueError("existing mismatch")
  else:
   with os.fdopen(fd,"wb") as stream:stream.write(data);stream.flush();os.fsync(stream.fileno())
  if hashlib.sha256(target.read_bytes()).hexdigest()!=digest:raise ValueError("backup mismatch")
  saved.append((path,digest))
 lines.append("Rows: "+str(len(answer.get("rows",[])))+"; unreturned: "+repr(answer.get("rest",[]))+"; recovered: "+repr(saved));print(peer,"rows",len(answer.get("rows",[])),"recovered",len(saved),"remaining",len(answer.get("rest",[])))
except (OSError,ValueError,KeyError,subprocess.SubprocessError) as error:lines.append("Failed: "+type(error).__name__);print(peer,"failed",type(error).__name__)
(Path(__file__).parent/("notice-peer-"+peer+"-page-"+str(offset)+".md")).write_text("\n".join(lines)+"\n")
