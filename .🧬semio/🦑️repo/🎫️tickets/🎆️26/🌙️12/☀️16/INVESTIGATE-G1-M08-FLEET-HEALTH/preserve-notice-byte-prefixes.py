from pathlib import Path
import hashlib,json,os,time
try:os.nice(10)
except (AttributeError,OSError):pass
root=Path.cwd().resolve();recovery=root/".cache/f/preserved-held";ticket=Path(__file__).parent
rows=[json.loads(line) for line in (root/".cache/f/unpublished-edits.jsonl").read_text().splitlines() if line.strip()];paths={}
for row in rows:
 value=row.get("local",{}).get("sha256");path=row.get("path")
 if isinstance(path,str) and isinstance(value,str) and len(value)==64 and all(c in "0123456789abcdef" for c in value) and not (recovery/value/"payload").exists():paths.setdefault(path,set()).add(value)
saved=[];skipped=[];started=time.monotonic();done=0
for path,wanted in paths.items():
 if time.monotonic()-started>120:break
 try:
  source=root/path
  if source.is_symlink() or not source.resolve().is_relative_to(root):raise ValueError("unsafe path")
  before=source.stat()
  if before.st_size>4*1024*1024:raise ValueError("over byte-scan limit")
  data=source.read_bytes();after=source.stat()
  if (before.st_dev,before.st_ino,before.st_size,before.st_mtime_ns)!=(after.st_dev,after.st_ino,after.st_size,after.st_mtime_ns):raise ValueError("source changed")
  h=hashlib.sha256()
  for offset,value in enumerate(data,1):
   h.update(bytes((value,)));digest=h.copy().hexdigest()
   if digest not in wanted:continue
   folder=recovery/digest;folder.mkdir(parents=True,exist_ok=True);target=folder/"payload"
   if recovery.is_symlink() or folder.is_symlink() or target.is_symlink():raise ValueError("unsafe recovery")
   try:fd=os.open(target,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600)
   except FileExistsError:
    if hashlib.sha256(target.read_bytes()).hexdigest()!=digest:raise ValueError("saved mismatch")
   else:
    with os.fdopen(fd,"wb") as stream:stream.write(data[:offset]);stream.flush();os.fsync(stream.fileno())
   if hashlib.sha256(target.read_bytes()).hexdigest()!=digest:raise ValueError("backup mismatch")
   saved.append((path,digest,offset));wanted.remove(digest)
   if not wanted:break
  done+=1
 except (OSError,ValueError) as error:skipped.append((path,str(error)))
(ticket/"notice-byte-prefix-recovery.md").write_text("# Notice Byte Prefix Recovery\n\nRead-only low-priority search of stable current files through 4 MiB at every byte boundary, limited to 120 seconds between files. Exact matches alone are preserved. Other versions, larger files and unsearched paths remain possible.\n\nPaths: "+str(len(paths))+"; scanned: "+str(done)+"; recovered: "+repr(saved)+"; skipped: "+repr(skipped)+"\n")
print("paths",len(paths),"scanned",done,"recovered",len(saved),"skipped",len(skipped))
