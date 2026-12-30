from pathlib import Path
import hashlib,os
root=Path.cwd().resolve();lost=root/".cache/f/lost";recovery=root/".cache/f/preserved-held";saved=[];skipped=[]
if recovery.is_symlink() or lost.is_symlink():raise ValueError("unsafe recovery root")
for source in lost.rglob("*"):
 try:
  if source.is_symlink() or not source.is_file():continue
  before=source.stat()
  if before.st_size>64*1024*1024:raise ValueError("file exceeds 64 MiB bound")
  data=source.read_bytes();after=source.stat()
  if (before.st_dev,before.st_ino,before.st_size,before.st_mtime_ns)!=(after.st_dev,after.st_ino,after.st_size,after.st_mtime_ns):raise ValueError("source changed")
  digest=hashlib.sha256(data).hexdigest();folder=recovery/digest;folder.mkdir(parents=True,exist_ok=True)
  if folder.is_symlink():raise ValueError("folder symlink")
  target=folder/"payload"
  if target.is_symlink():raise ValueError("payload symlink")
  try:fd=os.open(target,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600)
  except FileExistsError:
   if hashlib.sha256(target.read_bytes()).hexdigest()!=digest:raise ValueError("existing mismatch")
  else:
   with os.fdopen(fd,"wb") as stream:stream.write(data);stream.flush();os.fsync(stream.fileno())
  if hashlib.sha256(target.read_bytes()).hexdigest()!=digest:raise ValueError("backup mismatch")
  saved.append((str(source.relative_to(root)),digest))
 except (OSError,ValueError) as error:skipped.append((str(source),str(error)))
report=Path(__file__).parent/"lost-preservation.md"
report.write_text("# Retained Conflict Recovery Copies\n\nPoint-in-time copies of stable bounded regular files already in local lost storage, preserved by digest outside the ticket. All copies were written exclusively, fsynced and reread by SHA-256. Paths identify their existing local retention locations; the copy does not establish history beyond those locations.\n\n"+"".join("- `%s`: `%s`\n"%row for row in saved)+"\nSkipped: "+repr(skipped)+"\n")
print("preserved",len(saved),"unique hashes",len({x[1] for x in saved}),"skipped",len(skipped))
