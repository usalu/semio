from pathlib import Path
import hashlib,json,os

source=Path(".cache/f/preserved-held")
destination=Path.home()/".semio"/"fleet-recovery"/"g1-m08"
saved=[];skipped=[]
if any(p.is_symlink() for p in (destination,destination.parent,destination.parent.parent)):raise ValueError("recovery path is a symlink")
for item in source.iterdir():
 digest=item.name
 if not item.is_dir() or item.is_symlink() or len(digest)!=64 or any(c not in "0123456789abcdef" for c in digest):continue
 try:
  payload=item/"payload"
  if payload.is_symlink():raise ValueError("source is a symlink")
  data=payload.read_bytes()
  if hashlib.sha256(data).hexdigest()!=digest:raise ValueError("source mismatch")
  folder=destination/digest;folder.mkdir(parents=True,exist_ok=True)
  if folder.is_symlink():raise ValueError("destination is a symlink")
  target=folder/"payload"
  if target.is_symlink():raise ValueError("target is a symlink")
  try:fd=os.open(target,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600)
  except FileExistsError:
   if hashlib.sha256(target.read_bytes()).hexdigest()!=digest:raise ValueError("existing mismatch")
  else:
   with os.fdopen(fd,"wb") as stream:stream.write(data);stream.flush();os.fsync(stream.fileno())
  if hashlib.sha256(target.read_bytes()).hexdigest()!=digest:raise ValueError("verification mismatch")
  record=item/"record.json"
  if record.is_file() and not record.is_symlink():
   info=record.read_bytes();json.loads(info)
   try:fd=os.open(folder/"record.json",os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600)
   except FileExistsError:pass
   else:
    with os.fdopen(fd,"wb") as stream:stream.write(info);stream.flush();os.fsync(stream.fileno())
  saved.append(digest)
 except (OSError,ValueError,TypeError) as error:skipped.append((digest,str(error)))
report=Path(__file__).parent/"held-recovery-mirror.md"
report.write_text((report.read_text()+"\n" if report.exists() else "")+"# Held Recovery Mirror\n\nHash-verified durable local copies were mirrored outside the worktree under the user home .semio/fleet-recovery/g1-m08. They remain on this machine and are not an independent hardware backup. Existing files were not replaced.\n\nVerified: %s\n\nSkipped: %s\n"%(repr(saved),repr(skipped)))
print("verified",len(saved),"skipped",len(skipped))
