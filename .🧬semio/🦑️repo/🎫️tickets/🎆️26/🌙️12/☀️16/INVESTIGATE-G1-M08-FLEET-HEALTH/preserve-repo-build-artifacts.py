from pathlib import Path
import hashlib,os
base=Path(".🧬semio/🦑️repo/⚡️cache/🗃️bin/release/repo");recovery=Path(".cache/f/preserved-held");saved=[];skipped=[]
for name in ("repo","repo.exe","repo-dispatch","repo-dispatch.exe","release-source.json","built-artifacts.json",".semio-artifact.json"):
 source=base/name
 try:
  if not source.exists():continue
  if source.is_symlink() or recovery.is_symlink():raise ValueError("unsafe source or recovery")
  before=source.stat()
  with source.open("rb") as stream:digest=hashlib.file_digest(stream,"sha256").hexdigest()
  after=source.stat()
  if (before.st_dev,before.st_ino,before.st_size,before.st_mtime_ns)!=(after.st_dev,after.st_ino,after.st_size,after.st_mtime_ns):raise ValueError("source changed")
  folder=recovery/digest;folder.mkdir(parents=True,exist_ok=True);target=folder/"payload"
  if folder.is_symlink() or target.is_symlink():raise ValueError("unsafe target")
  try:fd=os.open(target,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600)
  except FileExistsError:
   with target.open("rb") as stream:assert hashlib.file_digest(stream,"sha256").hexdigest()==digest
  else:
   with os.fdopen(fd,"wb") as out,source.open("rb") as inp:
    while chunk:=inp.read(1048576):out.write(chunk)
    out.flush();os.fsync(out.fileno())
  with target.open("rb") as stream:
   if hashlib.file_digest(stream,"sha256").hexdigest()!=digest:raise ValueError("saved content mismatch")
  end=source.stat()
  if (before.st_dev,before.st_ino,before.st_size,before.st_mtime_ns)!=(end.st_dev,end.st_ino,end.st_size,end.st_mtime_ns):raise ValueError("source changed while copying")
  saved.append((name,digest,before.st_size))
 except (OSError,ValueError,AssertionError) as error:skipped.append((name,str(error)))
(Path(__file__).parent/"repo-build-artifact-preservation.md").write_text("# Build Artifact Preservation\n\nRead-only current artifacts copied by exact content hash outside the shared worktree before a snapshot retry; this is a same-machine copy. Concurrent changes invalidate a capture.\n\nSaved: "+repr(saved)+"\n\nSkipped: "+repr(skipped)+"\n")
print("preserved",len(saved),"skipped",len(skipped))
