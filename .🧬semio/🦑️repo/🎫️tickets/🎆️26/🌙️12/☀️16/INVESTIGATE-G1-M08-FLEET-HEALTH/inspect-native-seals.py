from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import hashlib,json

ticket=Path(__file__).parent
binary=Path.home()/"Library/Application Support/semio/fleet/entry/native/repo"
before=binary.stat()
h=hashlib.sha256()
with binary.open("rb") as stream:
 for block in iter(lambda:stream.read(1024*1024),b""):h.update(block)
after=binary.stat()
stable=(before.st_dev,before.st_ino,before.st_size,before.st_mtime_ns)==(after.st_dev,after.st_ino,after.st_size,after.st_mtime_ns)
digest=h.hexdigest()
base=Path("/Volumes/semio-store/v1/bootstrap/code")
dirs=[p for p in base.iterdir() if len(p.name)==64 and all(c in "0123456789abcdef" for c in p.name)]
def inspect(path):
 try:
  s=json.loads((path/"sealed.json").read_text())
  if s.get("digest")!=path.name:return ("invalid",None)
  found=[f.get("path") for f in s.get("files",[]) if f.get("sha256")==digest]
  return ("read",found)
 except (OSError,ValueError,TypeError):return ("unreadable",None)
with ThreadPoolExecutor(max_workers=4) as executor:results=list(executor.map(inspect,dirs))
matches=[(p.name,r[1]) for p,r in zip(dirs,results) if r[1]]
(ticket/"native-seal-inventory.md").write_text("# Native Seal Inventory\n\nRead-only inventory of named code-store snapshot records. It compares the bytes currently at the installed native binary path with seal entries; it does not prove that the file is the same inode the running daemon mapped at startup, validate each seal schema, or establish that a matching payload is intact.\n\nBinary SHA-256: `%s`; file stable while hashing: %s. Named snapshot directories: %s; readable matching-name records: %s; unreadable or invalid: %s.\n\nMatches: %s\n"%(digest,stable,len(dirs),sum(r[0]=="read" for r in results),sum(r[0]!="read" for r in results),repr(matches)))
print("binary stable",stable,"records",len(dirs),"read",sum(r[0]=="read" for r in results),"unreadable-or-invalid",sum(r[0]!="read" for r in results),"matches",len(matches))
