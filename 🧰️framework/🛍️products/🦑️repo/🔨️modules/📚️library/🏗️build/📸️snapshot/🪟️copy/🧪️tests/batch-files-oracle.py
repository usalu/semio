"""🧪 Independent physical oracle for the selected snapshot leaf batch."""
import hashlib,json,os,stat,sys
from pathlib import Path
fixture=json.loads(Path(__file__).with_name("batch-files.json").read_text(encoding="utf-8"))
operation,rootname=sys.argv[1:3];root=Path(rootname)
source,target=root/"source",root/"target"
def write(path,content,mode=0o644):
 path.parent.mkdir(parents=True,exist_ok=True);path.write_text(content,encoding="utf-8");path.chmod(mode)
def content(row):return row["content"]*row.get("repeat",1)
def digest(path):
 hasher=hashlib.sha256()
 with path.open("rb") as source:
  for chunk in iter(lambda:source.read(65536),b""):hasher.update(chunk)
 return hasher.hexdigest()
def fingerprint(path):
 row=path.lstat(); execute="x" if os.name!="nt" and row.st_mode&0o111 else "-"
 return f"{row.st_size}:{row.st_mtime_ns}:{row.st_ino}:{execute}:"
def tree(folder):
 result={}
 for path in sorted(folder.rglob("*")):
  row=path.lstat();name=path.relative_to(folder).as_posix()
  if stat.S_ISLNK(row.st_mode):result[name]=["link",os.readlink(path)]
  elif stat.S_ISDIR(row.st_mode):result[name]=["dir",stat.S_IMODE(row.st_mode)]
  else:result[name]=["file",stat.S_IMODE(row.st_mode),hashlib.sha256(path.read_bytes()).hexdigest()]
 return result
if operation=="setup":
 source.mkdir();target.mkdir(); external_source=root/"external-source";external_target=root/"external-target";external_source.mkdir();external_target.mkdir()
 write(external_source/"file","external source");write(external_target/"file","external target");write(external_target/"leaf","external leaf")
 supports=True
 try:
  os.symlink(source,root/"link-probe",target_is_directory=True);(root/"link-probe").unlink()
 except OSError: supports=False
 link_kinds={"link","source-parent-link","target-parent-link","target-leaf-link"}
 selected=[row for row in fixture["rows"] if supports or row["kind"] not in link_kinds]
 if supports:
  os.symlink(external_source,source/"source-escape",target_is_directory=True);os.symlink(external_target,target/"target-escape",target_is_directory=True)
 old=None
 for row in selected:
  path=row["path"];kind=row["kind"]
  if kind in ("regular","replaced","target-leaf-link","target-parent-link"):
   if kind=="replaced":
    write(source/path,"old inode",row["mode"]);old=fingerprint(source/path)
    write(source/(path+".new"),row["content"],row["mode"]);os.replace(source/(path+".new"),source/path)
    assert fingerprint(source/path)!=old
   else:write(source/path,content(row),row["mode"])
  elif kind=="link":os.symlink("ordinary.txt",source/path)
  elif kind=="directory":(source/path).mkdir()
  if "previous" in row:write(target/path,row["previous"])
  if kind=="target-leaf-link":os.symlink(external_target/"leaf",target/path)
 if supports:
  os.symlink(target,root/"target-root-link",target_is_directory=True)
  os.symlink(source,root/"source-root-link",target_is_directory=True)
 expected=[[fingerprint(source/row["path"]),digest(source/row["path"])] if row["result"]=="copied" else None if row["result"]=="missing" else False for row in selected]
 before={"source":tree(source),"target":tree(target),"externalSource":tree(external_source),"externalTarget":tree(external_target),"results":expected,"oldInodeFingerprint":old,"paths":[row["path"] for row in selected],"symlinks":supports}
 (root/"expected.json").write_text(json.dumps(before,ensure_ascii=False))
 print(json.dumps({"version":2,"results":expected,"paths":before["paths"],"symlinks":supports},ensure_ascii=False))
elif operation in ("verify","unchanged"):
 before=json.loads((root/"expected.json").read_text())
 assert tree(source)==before["source"]
 assert tree(root/"external-source")==before["externalSource"]
 assert tree(root/"external-target")==before["externalTarget"]
 if operation=="unchanged":assert tree(target)==before["target"]
 else:
  actual=json.loads(Path(sys.argv[3]).read_text());assert actual=={"version":2,"results":before["results"]}
  for row in fixture["rows"]:
   if row["path"] not in before["paths"]:continue
   dest=target/row["path"]
   if row["result"]=="copied":
    assert dest.is_file() and not dest.is_symlink();assert dest.read_text(encoding="utf-8")==content(row);assert digest(dest)==dict(zip(before["paths"],before["results"]))[row["path"]][1]
    if os.name!="nt":assert stat.S_IMODE(dest.stat().st_mode)==row["mode"]
   elif "previous" in row:assert dest.read_text()==row["previous"]
  if before["symlinks"]:assert (target/"target-escape").is_symlink()
 print(json.dumps({"operation":operation,"verified":True}))
else:raise ValueError(operation)
