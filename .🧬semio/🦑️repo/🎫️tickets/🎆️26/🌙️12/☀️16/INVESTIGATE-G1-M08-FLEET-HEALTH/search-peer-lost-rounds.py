from pathlib import Path
import base64,hashlib,json,os,subprocess,sys,time
root=Path.cwd();ticket=Path(__file__).parent;recovery=root/".cache/f/preserved-held";peer=sys.argv[1]
assert peer in {"g1-server","g1-m02","g1-m03","g1-m07","g1-m10","g1-m11","g1-m13","g1-m14","g1-m17","g1-m01","g1-m06","g1-m08","g1-m12","g1-m15","g1-m16","g1-m18","g1-m20","g1-m21","g1-m22"}
rows=[json.loads(line) for line in (root/".cache/f/unpublished-edits.jsonl").read_text().splitlines() if line.strip()];wanted={r.get("local",{}).get("sha256") for r in rows};wanted.update(("b7d526371a1eef9785c24ca66df358248a60896918e91fec0e4ef69376feda0c","0a56408187a1cc60f54dfbc162b5336d1b1ad1c304e31e8d89e741b1666a8862"));wanted={h for h in wanted if isinstance(h,str) and len(h)==64 and all(c in "0123456789abcdef" for c in h) and not (recovery/h/"payload").exists()}
checkpoint=ticket/"🗑️generated"/("lost-rounds-"+peer+".json");prior=json.loads(checkpoint.read_text()) if checkpoint.exists() else {};cursor=prior.get("next") or "";count=prior.get("count",0);matches=prior.get("matches",{});complete=False;error=None;pages=0
try:
 while pages<5 and wanted:
  request={"op":"list","after":cursor,"limit":200};cmd=["repo","fleet","mesh","call",peer,"lost","--json","--input="+json.dumps(request)];r=subprocess.run(cmd,capture_output=True,text=True,check=True,timeout=25,env={**os.environ,"SEMIO_REPO_SELF_REINSTALL":"off"});result=json.loads(r.stdout)["result"]
  if result.get("error"):raise ValueError("list "+str(result["error"]))
  page=result.get("rows",[]);found=[row for row in page if row.get("sha256") in wanted and row.get("error") is None]
  if found:
   request={"op":"read","rounds":[row["round"] for row in found]};cmd=["repo","fleet","mesh","call",peer,"lost","--json","--input="+json.dumps(request)];r=subprocess.run(cmd,capture_output=True,text=True,check=True,timeout=25,env={**os.environ,"SEMIO_REPO_SELF_REINSTALL":"off"});answer=json.loads(r.stdout)["result"]
   if answer.get("rest"):raise ValueError("read incomplete")
   for row in answer.get("rows",[]):
    if row.get("verified") is not True:raise ValueError("unverified round")
    data=base64.b64decode(row["base64"],validate=True);digest=hashlib.sha256(data).hexdigest()
    if digest!=row.get("sha256") or digest not in wanted:raise ValueError("digest mismatch")
    folder=recovery/digest;folder.mkdir(parents=True,exist_ok=True);target=folder/"payload"
    if recovery.is_symlink() or folder.is_symlink() or target.is_symlink():raise ValueError("unsafe recovery")
    try:fd=os.open(target,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600)
    except FileExistsError:
     if hashlib.sha256(target.read_bytes()).hexdigest()!=digest:raise ValueError("saved mismatch")
    else:
     with os.fdopen(fd,"wb") as stream:stream.write(data);stream.flush();os.fsync(stream.fileno())
    matches[digest]=row["round"];wanted.remove(digest)
   if len(answer.get("rows",[]))!=len(found):raise ValueError("read missing rows")
  count+=len(page);pages+=1;next_cursor=result.get("next")
  if next_cursor is None:complete=True;break
  if not isinstance(next_cursor,str) or next_cursor<=cursor:raise ValueError("invalid cursor")
  cursor=next_cursor
except (OSError,ValueError,KeyError,subprocess.SubprocessError) as exc:error=type(exc).__name__+": "+str(exc)[:200]
state={"next":cursor,"count":count,"matches":matches,"complete":complete,"error":error};checkpoint.write_text(json.dumps(state,indent=2)+"\n")
(ticket/("peer-lost-rounds-"+peer+".md")).write_text("# Peer Retained Rounds: "+peer+"\n\nRead-only paged retained-round manifests; exact matches are read, verified and preserved. Legacy retained folders, other peers, later changes, refused files and incomplete pages are not covered.\n\n"+repr(state)+"\n")
print(peer,"rows",count,"pages",pages,"complete",complete,"matches",len(matches),"error",error)
