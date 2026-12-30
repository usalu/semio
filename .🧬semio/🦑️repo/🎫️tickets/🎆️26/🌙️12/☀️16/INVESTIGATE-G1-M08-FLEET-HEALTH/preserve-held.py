from pathlib import Path
import hashlib,json,os

root=Path.cwd()
recovery=root/".cache/f/preserved-held"
ticket=Path(__file__).parent
rows=[json.loads(line) for line in (root/".cache/f/conflicts/events.jsonl").read_text().splitlines() if line.strip()]
opened={}
for row in rows:
 path=row.get("path")
 if row.get("event")=="conflict-detected":opened[path]=row
 elif row.get("event")=="conflict-resolved" and path in opened and opened[path].get("hlc")==row.get("hlc"):opened.pop(path)
saved=[];skipped=[]
for path,row in opened.items():
 if row.get("held") is not True:continue
 source=root/path
 try:
  relative=Path(path)
  if relative.is_absolute() or any(part in (".","..") for part in relative.parts):raise ValueError("unsafe path")
  if recovery.is_symlink():raise ValueError("recovery is a symlink")
  before=source.stat()
  if not source.is_file() or source.is_symlink():raise ValueError("not a regular file")
  data=source.read_bytes()
  after=source.stat()
  if (before.st_dev,before.st_ino,before.st_size,before.st_mtime_ns)!=(after.st_dev,after.st_ino,after.st_size,after.st_mtime_ns):raise ValueError("source changed")
  digest=hashlib.sha256(data).hexdigest()
  if digest!=row.get("local"):raise ValueError("source differs from held digest")
  folder=recovery/digest
  folder.mkdir(parents=True,exist_ok=True)
  if folder.is_symlink():raise ValueError("backup folder is a symlink")
  target=folder/"payload"
  if target.is_symlink():raise ValueError("backup payload is a symlink")
  try:
   fd=os.open(target,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600)
  except FileExistsError:
   if hashlib.sha256(target.read_bytes()).hexdigest()!=digest:raise ValueError("existing backup does not match")
  else:
   with os.fdopen(fd,"wb") as stream:
    stream.write(data);stream.flush();os.fsync(stream.fileno())
  if hashlib.sha256(target.read_bytes()).hexdigest()!=digest:raise ValueError("backup verification failed")
  info={"version":1,"path":path,"localSha256":digest,"incomingSha256":row.get("sha256"),"baseSha256":row.get("base"),"incomingHlc":row.get("hlc"),"bytes":len(data)}
  record=folder/"record.json"
  try:
   fd=os.open(record,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600)
  except FileExistsError:
   existing=json.loads(record.read_text())
   if existing.get("localSha256")!=digest:raise ValueError("existing record does not match")
  else:
   with os.fdopen(fd,"w",encoding="utf-8") as stream:
    json.dump(info,stream,ensure_ascii=False,sort_keys=True);stream.write("\n");stream.flush();os.fsync(stream.fileno())
  saved.append((path,digest,str(target.relative_to(root))))
 except (OSError,ValueError,TypeError) as error:skipped.append((path,str(error)))
report=ticket/"held-preservation.md"
report.write_text((report.read_text()+"\n" if report.exists() else "")+"# Held Local Recovery Copies\n\nDurable local-only copies under .cache/f/preserved-held, outside the ticket and ignored by the replica. Each was read stably, matched the held digest, written without replacing an existing file, fsynced and reread by SHA-256. These copies preserve local bytes only; each incoming digest is recorded and its availability must be checked separately. No conflict was resolved.\n\n"+"".join("- %s: %s at %s\n"%(path,digest,target) for path,digest,target in saved)+"\nSkipped: "+repr(skipped)+"\n")
print("held",len(saved)+len(skipped),"preserved",len(saved),"skipped",len(skipped))
