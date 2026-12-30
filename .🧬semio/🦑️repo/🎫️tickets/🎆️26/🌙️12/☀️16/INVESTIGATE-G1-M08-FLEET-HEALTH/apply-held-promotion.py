from pathlib import Path
import hashlib,json,os,re,sys
root=Path.cwd();ticket=Path(__file__).parent
path=Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/📤️promotion/🟦️.ts")
expected="d67f2d1a130911e10e3fd4e4904e6ce400ad939b6dd37f3ab00d4b737fa6c234";server="d8035aeea9879d0c626b102a7601650c9673b23ab68faee2ec8f0ebb05fdd0fc";recovery=root/".cache/f/preserved-held"
opened={}
for row in map(json.loads,(root/".cache/f/conflicts/events.jsonl").read_text().splitlines()):
 key=row.get("path")
 if row.get("event")=="conflict-detected":opened[key]=row
 elif row.get("event")=="conflict-resolved" and key in opened and opened[key].get("hlc")==row.get("hlc"):opened.pop(key)
assert opened.get(str(path),{}).get("held") is True
assert not path.is_symlink() and hashlib.sha256(path.read_bytes()).hexdigest()==expected
for digest in (expected,server):
 source=recovery/digest/"payload";assert source.is_file() and not source.is_symlink() and hashlib.sha256(source.read_bytes()).hexdigest()==digest
rows=(ticket/"🗑️generated/reconciled-promotion-current-api-from-local.patch").read_text().splitlines();header="--- "+str(path); i=rows.index(header)+1;assert rows[i]=="+++ "+str(path);i+=1;hunks=[]
while i<len(rows) and not rows[i].startswith("--- "):
 line=rows[i];i+=1
 if not line.startswith("@@ " ):continue
 match=re.match(r"@@ -(\d+)(?:,\d+)? \+\d+(?:,\d+)? @@",line);assert match
 before=[];after=[]
 while i<len(rows) and not rows[i].startswith(("@@ ","--- ")):
  row=rows[i];i+=1
  if row.startswith(" "):before.append(row[1:]);after.append(row[1:])
  elif row.startswith("-"):before.append(row[1:])
  elif row.startswith("+"):after.append(row[1:])
  else:assert row=="" or row.startswith("\\")
 hunks.append((int(match.group(1))-1,before,after))
lines=path.read_text().split("\n")
for start,before,after in reversed(hunks):
 assert lines[start:start+len(before)]==before
 lines[start:start+len(before)]=after
candidate="\n".join(lines).encode();digest=hashlib.sha256(candidate).hexdigest();folder=recovery/digest;folder.mkdir(parents=True,exist_ok=True)
assert not recovery.is_symlink() and not folder.is_symlink();target=folder/"payload";assert not target.is_symlink()
try:fd=os.open(target,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600)
except FileExistsError:assert hashlib.sha256(target.read_bytes()).hexdigest()==digest
else:
 with os.fdopen(fd,"wb") as stream:stream.write(candidate);stream.flush();os.fsync(stream.fileno())
assert hashlib.sha256(target.read_bytes()).hexdigest()==digest
if "--apply" in sys.argv:
 assert hashlib.sha256(path.read_bytes()).hexdigest()==expected
 with path.open("wb") as stream:stream.write(candidate);stream.flush();os.fsync(stream.fileno())
 assert hashlib.sha256(path.read_bytes()).hexdigest()==digest
print("held",True,"hunks",len(hunks),"candidate",digest,"applied","--apply" in sys.argv)
