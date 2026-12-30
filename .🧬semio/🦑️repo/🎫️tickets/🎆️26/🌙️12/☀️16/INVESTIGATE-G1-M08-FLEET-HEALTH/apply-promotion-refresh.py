from pathlib import Path
import hashlib,json,os,re,subprocess,sys,time

root=Path.cwd();ticket=Path(__file__).parent
base=Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed")
paths=[base/name for name in ("📤️promotion/🟦️.ts","🔁️promoter/🟦️.ts","🚦️trampoline/🟦️.ts","📤️promotion/🧪️tests/exact-source.test.ts")]
local=["d67f2d1a130911e10e3fd4e4904e6ce400ad939b6dd37f3ab00d4b737fa6c234","6d23520148a62a4361df56687da2201ca6aecbf72e3ca578297c5b96fa44890d","a0a0619a45ed58764cc66b478a5f7f5c2e1428b2e2cbd3c23166108cee043afd","5a9be45ca95880f39d0ff54800b6bd19245921eb0c5f5ccea45135d549a1478f"]
peer=["d8035aeea9879d0c626b102a7601650c9673b23ab68faee2ec8f0ebb05fdd0fc","6d23520148a62a4361df56687da2201ca6aecbf72e3ca578297c5b96fa44890d","75f64c4e0b5cc09703853510d6c08ae4956b541acc2719bb4456a7ca2e904a1c","deeb80a67fcc3587b49a9b7f0add1132cb3de6ec9aca1a7a44fa93abe7e68c46"]
sha=lambda b:hashlib.sha256(b).hexdigest();recovery=root/".cache/f/preserved-held"
for report,need in (("promotion-reconciliation-refresh.md",peer[:3]),("promotion-test-server-head.md",peer[3:])):
 p=ticket/report;assert time.time()-p.stat().st_mtime<180 and all(value in p.read_text() for value in need)
health=json.loads((root/".cache/f/health.json").read_text());assert health.get("pid")==9711 and 0<=time.time()-health.get("wallMs",0)/1000<20
machine=json.loads((root/".cache/f/machine.json").read_text());attest=Path(machine["storeRoot"])/"v1/origins"/machine["originId"]/"attest.json"
answer=subprocess.run(["repo","tools","exec","--light","python","--","-c","import pathlib,sys; print(pathlib.Path(sys.argv[1]).read_text())",str(attest)],capture_output=True,text=True,timeout=12,check=True,env={**os.environ,"SEMIO_REPO_SELF_REINSTALL":"off"})
state=json.loads(answer.stdout);assert state.get("sync") is False and state.get("publishGround")=="unsealed" and 0<=time.time()-state.get("wallMs",0)/1000<120
assert not recovery.is_symlink()
for digest in peer:
 p=recovery/digest/"payload";assert p.is_file() and not p.is_symlink() and sha(p.read_bytes())==digest
old={str(p):p.read_bytes() for p in paths}
assert all(not p.is_symlink() and sha(old[str(p)])==digest for p,digest in zip(paths,local))
rows=(ticket/"🗑️generated/refreshed-promotion-current-api-from-local.patch").read_text().splitlines();i=0;changes={}
while i<len(rows):
 if not rows[i].startswith("--- "):i+=1;continue
 path=rows[i][4:];i+=1;assert rows[i]=="+++ "+path;i+=1;hunks=[]
 while i<len(rows) and not rows[i].startswith("--- "):
  line=rows[i];i+=1
  if not line.startswith("@@ "):continue
  match=re.match(r"@@ -(\d+)(?:,\d+)? \+\d+(?:,\d+)? @@",line);assert match
  before=[];after=[]
  while i<len(rows) and not rows[i].startswith(("@@ ","--- ")):
   row=rows[i];i+=1
   if row.startswith(" "):before.append(row[1:]);after.append(row[1:])
   elif row.startswith("-"):before.append(row[1:])
   elif row.startswith("+"):after.append(row[1:])
   else:assert row=="" or row.startswith("\\")
  hunks.append((int(match.group(1))-1,before,after))
 lines=old[path].decode().split("\n")
 for start,before,after in reversed(hunks):
  assert lines[start:start+len(before)]==before
  lines[start:start+len(before)]=after
 changes[path]="\n".join(lines).encode()
assert set(changes)==set(map(str,paths[:3]))
test=old[str(paths[3])].decode()
for before,after in (("a live command recaptures a fresh exact receipt older than the command","a live command reuses a fresh exact receipt older than the command"),("the live trampoline promotes an exact pointer captured before its command","the live trampoline reuses an exact pointer captured before its command"),("expect(reads).toBe(1);\n  expect(sealedExactSourceV1","expect(reads).toBe(0);\n  expect(sealedExactSourceV1"),("testPolicyV1,{},captured+1)","testPolicyV1,{})"),("expect(captures).toBe(1);","expect(captures).toBe(0);")):
 assert test.count(before)==1;test=test.replace(before,after,1)
changes[str(paths[3])]=test.encode()
def save(data):
 digest=sha(data);folder=recovery/digest;folder.mkdir(parents=True,exist_ok=True);target=folder/"payload";assert not folder.is_symlink() and not target.is_symlink()
 try:fd=os.open(target,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600)
 except FileExistsError:assert sha(target.read_bytes())==digest
 else:
  with os.fdopen(fd,"wb") as stream:stream.write(data);stream.flush();os.fsync(stream.fileno())
 return digest
saved={p:save(data) for p,data in {**old,**{p+" candidate":v for p,v in changes.items()}}.items()}
if "--apply" in sys.argv:
 assert all(sha(p.read_bytes())==digest for p,digest in zip(paths,local))
 for path,digest in zip(paths,local):
  assert sha(path.read_bytes())==digest
  with path.open("wb") as stream:stream.write(changes[str(path)]);stream.flush();os.fsync(stream.fileno())
  assert sha(path.read_bytes())==sha(changes[str(path)])
print(json.dumps({"saved":saved,"applied":"--apply" in sys.argv},ensure_ascii=False))
