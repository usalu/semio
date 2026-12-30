from pathlib import Path
import hashlib,json,os
root=Path.cwd().resolve();recovery=root/".cache/f/preserved-held";store=Path("/Volumes/semio-store/v1/blobs")
rows=[json.loads(line) for line in (root/".cache/f/unpublished-edits.jsonl").read_text().splitlines() if line.strip()]
wanted={r.get("local",{}).get("sha256") for r in rows};wanted={x for x in wanted if isinstance(x,str) and len(x)==64 and all(c in "0123456789abcdef" for c in x)}
found={};skipped=[]
def check(path,expected=None):
 try:
  if path.is_symlink() or not path.is_file():return
  before=path.stat()
  if before.st_size>32*1024*1024:return
  data=path.read_bytes();after=path.stat()
  if (before.st_dev,before.st_ino,before.st_size,before.st_mtime_ns)!=(after.st_dev,after.st_ino,after.st_size,after.st_mtime_ns):return
  digest=hashlib.sha256(data).hexdigest()
  if digest not in wanted or expected is not None and digest!=expected:return
  if recovery.is_symlink():raise ValueError("recovery symlink")
  folder=recovery/digest;folder.mkdir(parents=True,exist_ok=True)
  if folder.is_symlink():raise ValueError("folder symlink")
  target=folder/"payload"
  if target.is_symlink():raise ValueError("target symlink")
  try:fd=os.open(target,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600)
  except FileExistsError:
   if hashlib.sha256(target.read_bytes()).hexdigest()!=digest:raise ValueError("existing mismatch")
  else:
   with os.fdopen(fd,"wb") as stream:stream.write(data);stream.flush();os.fsync(stream.fileno())
  if hashlib.sha256(target.read_bytes()).hexdigest()!=digest:raise ValueError("backup mismatch")
  found[digest]=str(path)
 except (OSError,ValueError) as error:skipped.append((str(path),str(error)))
for digest in wanted:
 for path in (recovery/digest/"payload",store/digest[:2]/digest):
  if digest not in found:check(path,digest)
for path in (root/".cache/f/lost").rglob("*"):
 if len(found)==len(wanted):break
 check(path)
missing=sorted(wanted-set(found));report=Path(__file__).parent/"notice-version-preservation.md"
report.write_text("# Historical Unpublished Notice Versions\n\nRead-only search of current local recovery payloads, the shared content-addressed blobs, and bounded local lost files. Every preserved version was hashed, copied exclusively and verified. Missing here does not prove a version is lost; other sources may exist.\n\n"+"".join("- `%s`: `%s`\n"%(digest,found[digest]) for digest in sorted(found))+"\nMissing: "+repr(missing)+"\n\nSkipped: "+repr(skipped)+"\n")
print("unique notice hashes",len(wanted),"preserved",len(found),"missing in checked locations",len(missing),"skipped",len(skipped))
