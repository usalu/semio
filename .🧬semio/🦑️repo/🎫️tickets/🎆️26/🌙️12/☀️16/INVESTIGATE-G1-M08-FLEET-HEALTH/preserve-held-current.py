from pathlib import Path
import hashlib,json,os
root=Path.cwd().resolve()
recovery=root/".cache/f/preserved-held"
rows=[json.loads(line) for line in (root/".cache/f/conflicts/events.jsonl").read_text().splitlines() if line.strip()]
opened={}
for row in rows:
 path=row.get("path")
 if row.get("event")=="conflict-detected":opened[path]=row
 elif row.get("event")=="conflict-resolved" and path in opened and opened[path].get("hlc")==row.get("hlc"):opened.pop(path)
rows=[row for row in opened.values() if row.get("held") is True]
paths=sorted({row.get("path") for row in rows if isinstance(row.get("path"),str)})
saved=[];skipped=[]
for path in paths:
 try:
  relative=Path(path)
  if relative.is_absolute() or any(part in (".","..") for part in relative.parts):raise ValueError("unsafe path")
  source=root/relative
  if source.is_symlink() or not source.resolve().is_relative_to(root):raise ValueError("unsafe source")
  before=source.stat()
  if not source.is_file() or before.st_size>32*1024*1024:raise ValueError("not a bounded regular file")
  data=source.read_bytes();after=source.stat()
  if (before.st_dev,before.st_ino,before.st_size,before.st_mtime_ns)!=(after.st_dev,after.st_ino,after.st_size,after.st_mtime_ns):raise ValueError("source changed")
  digest=hashlib.sha256(data).hexdigest()
  if recovery.is_symlink():raise ValueError("recovery is a symlink")
  folder=recovery/digest;folder.mkdir(parents=True,exist_ok=True)
  if folder.is_symlink():raise ValueError("backup folder is a symlink")
  target=folder/"payload"
  if target.is_symlink():raise ValueError("backup is a symlink")
  try:fd=os.open(target,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600)
  except FileExistsError:
   if hashlib.sha256(target.read_bytes()).hexdigest()!=digest:raise ValueError("existing backup mismatch")
  else:
   with os.fdopen(fd,"wb") as stream:stream.write(data);stream.flush();os.fsync(stream.fileno())
  if hashlib.sha256(target.read_bytes()).hexdigest()!=digest:raise ValueError("backup verification failed")
  recorded=sorted({row.get("local") for row in rows if row.get("path")==path and isinstance(row.get("local"),str)})
  saved.append((path,digest,digest in recorded))
 except (OSError,ValueError,TypeError) as error:skipped.append((path,str(error)))
report=Path(__file__).parent/"held-current-preservation.md"
report.write_text((report.read_text()+"\n" if report.exists() else "")+"# Current Files of Held Conflicts\n\nPoint-in-time stable current bytes copied to the local-only digest-addressed recovery store, outside the ticket. Matching the held local digest is reported separately; a mismatch does not recover the historic bytes. No file was resolved or published.\n\n"+"".join("- `%s`: `%s`; matches a recorded hold: %s\n"%(path,digest,matched) for path,digest,matched in saved)+"\nSkipped: "+repr(skipped)+"\n")
print("paths",len(paths),"preserved",len(saved),"matching held local",sum(x[2] for x in saved),"skipped",len(skipped))
