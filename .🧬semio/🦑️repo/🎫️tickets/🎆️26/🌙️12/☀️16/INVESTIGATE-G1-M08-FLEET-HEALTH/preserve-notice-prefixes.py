from pathlib import Path
import hashlib,json,os
root=Path.cwd().resolve(); recovery=root/".cache/f/preserved-held"; ticket=Path(__file__).parent
rows=[json.loads(line) for line in (root/".cache/f/unpublished-edits.jsonl").read_text().splitlines() if line.strip()]
paths={}
for row in rows:
 value=row.get("local",{}).get("sha256"); path=row.get("path")
 if isinstance(path,str) and isinstance(value,str) and len(value)==64 and all(c in "0123456789abcdef" for c in value) and not (recovery/value/"payload").exists(): paths.setdefault(path,set()).add(value)
saved=[]; skipped=[]
for path,wanted in paths.items():
 try:
  source=root/path
  if source.is_symlink() or not source.resolve().is_relative_to(root): raise ValueError("unsafe path")
  before=source.stat()
  if before.st_size>32*1024*1024: raise ValueError("too large")
  data=source.read_bytes();after=source.stat()
  if (before.st_dev,before.st_ino,before.st_size,before.st_mtime_ns)!=(after.st_dev,after.st_ino,after.st_size,after.st_mtime_ns): raise ValueError("source changed")
  h=hashlib.sha256();offset=0
  for line in data.splitlines(keepends=True):
   h.update(line);offset+=len(line);digest=h.copy().hexdigest()
   if digest not in wanted:continue
   folder=recovery/digest;folder.mkdir(parents=True,exist_ok=True)
   if recovery.is_symlink() or folder.is_symlink(): raise ValueError("unsafe recovery")
   target=folder/"payload"
   if target.is_symlink():raise ValueError("unsafe payload")
   try: fd=os.open(target,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600)
   except FileExistsError:
    if hashlib.sha256(target.read_bytes()).hexdigest()!=digest:raise ValueError("existing mismatch")
   else:
    with os.fdopen(fd,"wb") as stream:stream.write(data[:offset]);stream.flush();os.fsync(stream.fileno())
   if hashlib.sha256(target.read_bytes()).hexdigest()!=digest:raise ValueError("verification failed")
   saved.append((path,digest,offset));wanted.remove(digest)
   if not wanted:break
 except (OSError,ValueError) as error:skipped.append((path,str(error)))
(ticket/"notice-prefix-recovery.md").write_text("# Notice Prefix Recovery\n\nExact notice hashes recovered from stable current-file line prefixes; this does not establish authorship or establish the absence of other versions.\n\n"+repr(saved)+"\n\nSkipped: "+repr(skipped)+"\n")
print("paths",len(paths),"recovered",len(saved),"skipped",len(skipped))
