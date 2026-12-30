from pathlib import Path
import hashlib,json,os,time
root=Path.cwd().resolve();recovery=root/".cache/f/preserved-held";log=root/".cache/f/unpublished-edits.jsonl";ticket=Path(__file__).parent
end=time.monotonic()+120;seen=set();saved=[];skipped=[];cycles=0
while time.monotonic()<end:
 try:rows=[json.loads(line) for line in log.read_text().splitlines() if line.strip()]
 except (OSError,ValueError) as error:skipped.append(str(error));time.sleep(2);continue
 for row in rows:
  path=row.get("path");digest=row.get("local",{}).get("sha256");key=(path,digest)
  if key in seen or not isinstance(path,str) or not isinstance(digest,str) or len(digest)!=64 or any(c not in "0123456789abcdef" for c in digest):continue
  seen.add(key)
  try:
   target=recovery/digest/"payload"
   if target.exists():continue
   source=root/path
   if source.is_symlink() or not source.resolve().is_relative_to(root):continue
   before=source.stat()
   if before.st_size>32*1024*1024:continue
   data=source.read_bytes();after=source.stat()
   if (before.st_dev,before.st_ino,before.st_size,before.st_mtime_ns)!=(after.st_dev,after.st_ino,after.st_size,after.st_mtime_ns) or hashlib.sha256(data).hexdigest()!=digest:continue
   folder=target.parent;folder.mkdir(parents=True,exist_ok=True)
   if recovery.is_symlink() or folder.is_symlink() or target.is_symlink():raise ValueError("unsafe recovery")
   try:fd=os.open(target,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600)
   except FileExistsError:
    if hashlib.sha256(target.read_bytes()).hexdigest()!=digest:raise ValueError("existing mismatch")
   else:
    with os.fdopen(fd,"wb") as stream:stream.write(data);stream.flush();os.fsync(stream.fileno())
   if hashlib.sha256(target.read_bytes()).hexdigest()!=digest:raise ValueError("backup mismatch")
   saved.append((path,digest))
  except (OSError,ValueError) as error:skipped.append((path,str(error)))
 cycles+=1;time.sleep(2)
(ticket/"notice-watch.md").open("a").write("# Notice Watch\n\nBounded read-only notice monitoring preserved exact stable current bytes for matching new notice hashes. It cannot preserve a version already absent when observed.\n\nCycles: "+str(cycles)+"; newly saved: "+repr(saved)+"; skipped: "+repr(skipped)+"\n")
print("cycles",cycles,"newly saved",len(saved),"skipped",len(skipped))
