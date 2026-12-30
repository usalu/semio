from pathlib import Path
import hashlib,json,os

root=Path.cwd()
recovery=root/".cache/f/preserved-held"
store=Path("/Volumes/semio-store/v1/blobs")
rows=[json.loads(line) for line in (root/".cache/f/conflicts/events.jsonl").read_text().splitlines() if line.strip()]
opened={}
for row in rows:
 path=row.get("path")
 if row.get("event")=="conflict-detected":opened[path]=row
 elif row.get("event")=="conflict-resolved" and path in opened and opened[path].get("hlc")==row.get("hlc"):opened.pop(path)
saved=[];skipped=[]
for path,row in opened.items():
 if row.get("held") is not True:continue
 for role,key in (("incoming","sha256"),("base","base")):
  digest=row.get(key)
  if not isinstance(digest,str) or len(digest)!=64 or any(c not in "0123456789abcdef" for c in digest):
   if role=="incoming":skipped.append((path,role,"invalid digest"))
   continue
  try:
   if recovery.is_symlink():raise ValueError("recovery is a symlink")
   cached=recovery/digest/"payload"
   if cached.is_file() and not cached.is_symlink():
    if hashlib.sha256(cached.read_bytes()).hexdigest()!=digest:raise ValueError("existing backup mismatch")
    saved.append((path,role,digest,str(cached.relative_to(root))));continue
   source=store/digest[:2]/digest
   data=source.read_bytes()
   if hashlib.sha256(data).hexdigest()!=digest:raise ValueError("source digest mismatch")
   folder=recovery/digest;folder.mkdir(parents=True,exist_ok=True)
   if folder.is_symlink():raise ValueError("backup folder is a symlink")
   target=folder/"payload"
   if target.is_symlink():raise ValueError("backup payload is a symlink")
   try:fd=os.open(target,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600)
   except FileExistsError:
    if hashlib.sha256(target.read_bytes()).hexdigest()!=digest:raise ValueError("existing backup does not match")
   else:
    with os.fdopen(fd,"wb") as stream:
     stream.write(data);stream.flush();os.fsync(stream.fileno())
   if hashlib.sha256(target.read_bytes()).hexdigest()!=digest:raise ValueError("backup verification failed")
   saved.append((path,role,digest,str(target.relative_to(root))))
  except (OSError,ValueError,TypeError) as error:skipped.append((path,role,str(error)))
report=Path(__file__).parent/"held-remote-preservation.md"
report.write_text((report.read_text()+"\n" if report.exists() else "")+"# Held Incoming and Base Recovery Copies\n\nDurable copies are local-only under .cache/f/preserved-held; existing matching copies are reused and missing copies are read from the shared content-addressed store. Each source and saved payload was verified against its digest; no existing payload was replaced. Missing bases are not invented. No conflict was resolved.\n\n"+"".join("- %s (%s): %s at %s\n"%(path,role,digest,target) for path,role,digest,target in saved)+"\nSkipped: "+repr(skipped)+"\n")
print("copies verified",len(saved),"skipped",len(skipped))
