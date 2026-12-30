from pathlib import Path
import hashlib,json,os
root=Path.cwd();recovery=root/".cache/f/preserved-held";opened={}
for row in map(json.loads,(root/".cache/f/conflicts/events.jsonl").read_text().splitlines()):
 path=row.get("path")
 if row.get("event")=="conflict-detected":opened[path]=row
 elif row.get("event")=="conflict-resolved" and path in opened and opened[path].get("hlc")==row.get("hlc"):opened.pop(path)
saved=[];missing=[]
for path,row in opened.items():
 if not row.get("held"):continue
 try:
  source=root/path
  if source.is_symlink() or not source.resolve().is_relative_to(root.resolve()):raise ValueError("unsafe source")
  before=source.stat();data=source.read_bytes();after=source.stat()
  if (before.st_dev,before.st_ino,before.st_size,before.st_mtime_ns)!=(after.st_dev,after.st_ino,after.st_size,after.st_mtime_ns):raise ValueError("source changed")
  expected=row.get("local")
  if hashlib.sha256(data).hexdigest()==expected:continue
  existing=recovery/expected/"payload"
  if existing.is_file() and not existing.is_symlink() and hashlib.sha256(existing.read_bytes()).hexdigest()==expected:continue
  h=hashlib.sha256();offset=0;prefix=None
  for line in data.splitlines(keepends=True):
   h.update(line);offset+=len(line)
   if h.copy().hexdigest()==expected:prefix=data[:offset];break
  if prefix is None:raise ValueError("no matching line prefix")
  folder=recovery/expected;folder.mkdir(parents=True,exist_ok=True)
  if recovery.is_symlink() or folder.is_symlink():raise ValueError("unsafe recovery")
  target=folder/"payload"
  if target.is_symlink():raise ValueError("unsafe payload")
  try:fd=os.open(target,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600)
  except FileExistsError:
   if hashlib.sha256(target.read_bytes()).hexdigest()!=expected:raise ValueError("existing mismatch")
  else:
   with os.fdopen(fd,"wb") as stream:stream.write(prefix);stream.flush();os.fsync(stream.fileno())
  if hashlib.sha256(target.read_bytes()).hexdigest()!=expected:raise ValueError("backup mismatch")
  saved.append((path,expected,offset))
 except (OSError,ValueError,TypeError) as error:missing.append((path,str(error)))
(Path(__file__).parent/"held-prefix-recovery.md").write_text("# Held Local Prefix Recovery\n\nThe exact recorded held digest was recovered from a line-boundary prefix of the stable current file and preserved by SHA-256 outside the ticket. This establishes byte identity, not who made the later edits. No conflict was resolved.\n\n"+"".join("- `%s`: `%s`, %d bytes\n"%x for x in saved)+"\nUnrecovered: "+repr(missing)+"\n")
print("recovered",len(saved),"unrecovered",len(missing))
