from collections import Counter
import hashlib,json,os,re,runpy,subprocess,sys
from pathlib import Path
helper=runpy.run_path(str(Path(sys.argv[1])/"queue-private-ref-custody.py"))
root=helper["VAULT"]/"g1-m12-20261227-queued-private-refs-0938"
read=helper["ref_bytes"]
rows=json.loads(read(root,"manifest.json",16384))
assert len(rows)==17
gitid=lambda kind,data:hashlib.sha1(kind+b" "+str(len(data)).encode()+b"\0"+data).hexdigest().encode()
modes={b"40000":b"tree",b"100644":b"blob",b"100755":b"blob",b"120000":b"blob",b"160000":b"gitlink"}
roots=set()
for row in rows:
 h=row["queuedSha256"]
 assert helper["DIGEST"].fullmatch(h)
 data=read(root,h,41)
 assert helper["sha"](data)==h and helper["OID"].fullmatch(data)
 roots.add(data[:40])
edges={}; counts=Counter()
def add(oid,kind):
 assert re.fullmatch(rb"[0-9a-f]{40}",oid) and edges.setdefault(oid,kind)==kind
for oid in sorted(roots):
 raw=read(root,"referenced-objects/"+oid.decode(),1048576)
 header, raw = raw.split(b"\0", 1)
 kind, expected = header.split(b" ")
 assert kind in (b"commit", b"tree") and int(expected)==len(raw) and gitid(kind,raw)==oid
 counts[kind.decode()]+=1
 if kind==b"commit":
  for line in raw.split(b"\n\n",1)[0].splitlines():
   field,_,value=line.partition(b" ")
   if field in (b"tree",b"parent"):add(value,b"tree" if field==b"tree" else b"commit")
 else:
  at=0
  while at<len(raw):
   modeend=raw.index(b" ",at); end=raw.index(b"\0",modeend)
   assert end>modeend+1 and end+21<=len(raw)
   add(raw[end+1:end+21].hex().encode(),modes[raw[at:modeend]])
   at=end+21
def git(mode, ids):
 assert len(ids)<=1024
 args=["repo","tools","exec","--light","git","--","cat-file",mode]
 env=dict(os.environ,GIT_OPTIONAL_LOCKS="0",GIT_NO_LAZY_FETCH="1",GIT_TERMINAL_PROMPT="0",GIT_NO_REPLACE_OBJECTS="1")
 return subprocess.run(args,input=b"".join(oid+b"\n" for oid in ids),env=env,capture_output=True,timeout=18,check=True).stdout
ids=sorted(oid for oid,kind in edges.items() if kind!=b"gitlink")
sizes={}; missing=[]
for oid,line in zip(ids,git("--batch-check",ids).splitlines(),strict=True):
 parts=line.split()
 if parts==[oid,b"missing"]: missing.append(oid.decode());continue
 assert len(parts)==3 and parts[:2]==[oid,edges[oid]] and parts[2].isdigit()
 sizes[oid]=int(parts[2])
assert sum(sizes.values())<=8*1024*1024
data=git("--batch",list(sizes)); pos=0
verified={}
for oid,n in sizes.items():
 end=data.index(b"\n",pos)
 assert data[pos:end].split()==[oid,edges[oid],str(n).encode()]
 start=end+1
 assert data[start+n:start+n+1]==b"\n" and gitid(edges[oid],data[start:start+n])==oid
 verified[oid]=data[start:start+n]
 pos=start+n+1
assert pos==len(data)
print(json.dumps({"archivedRoots":counts,"verifiedNextObjects":len(sizes),"bytes":sum(sizes.values()),"byType":Counter(edges[oid].decode() for oid in sizes),"missing":missing,"gitlinks":sum(kind==b"gitlink" for kind in edges.values())}))

env=dict(os.environ,GIT_OPTIONAL_LOCKS="0",GIT_NO_LAZY_FETCH="1",GIT_TERMINAL_PROMPT="0",GIT_NO_REPLACE_OBJECTS="1")
def confirmed_git(*args):
 return subprocess.run(["repo","tools","exec","--light","git","--",*args],capture_output=True,env=env,timeout=12,check=True).stdout
head=confirmed_git("rev-parse","--verify","HEAD").strip()
assert head==b"f7277870b18d964408cebef473913eea67e1f6ed"
tree=confirmed_git("rev-parse","--verify","HEAD^{tree}").strip()
headbytes=confirmed_git("cat-file","tree",tree.decode())
assert gitid(b"tree",headbytes)==tree
common=set();at=0
while at<len(headbytes):
 end=headbytes.index(b"\0",at)
 common.add(headbytes[end+1:end+21].hex().encode())
 at=end+21
unique={oid:size for oid,size in sizes.items() if oid not in common}
print(json.dumps({"outsideObservedHeadRoot":len(unique),"bytes":sum(unique.values()),"types":Counter(edges[oid].decode() for oid in unique),"atObservedHeadRoot":len(sizes)-len(unique),"headStable":confirmed_git("rev-parse","--verify","HEAD").strip()==head}))

assert len(roots)==17 and len(sizes)==100 and not missing and len(unique)==60 and sum(unique.values())==5895938
assert confirmed_git("rev-parse","--verify","HEAD").strip()==head
destination=helper["VAULT"]/"g1-m12-20261227-private-ref-frontier-1201"
destination.mkdir(mode=0o700)
manifest=[]
for oid in sorted(unique):
 raw=verified[oid]
 kind=edges[oid]
 envelope=kind+b" "+str(len(raw)).encode()+b"\0"+raw
 key=oid.decode()
 assert hashlib.sha1(envelope).hexdigest()==key
 helper["write_private"](destination/key,envelope)
 restored=read(destination,key,8*1024*1024)
 assert restored==envelope
 manifest.append({"oid":key,"type":kind.decode(),"bytes":len(raw),"sha256":helper["sha"](envelope)})
receipt=json.dumps({"version":1,"privateRefRootsVerified":len(roots),"head":head.decode(),"headTree":tree.decode(),"scope":"next-object-level-outside-observed-head-root","objects":manifest},separators=(",",":")).encode()
helper["write_private"](destination/"manifest.json",receipt)
for path in (destination,helper["VAULT"]):
 fd=os.open(path,os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW)
 try: os.fsync(fd)
 finally: os.close(fd)
assert read(destination,"manifest.json",32768)==receipt
print(json.dumps({"privateCustody":str(destination),"objects":len(manifest),"payloadBytes":sum(unique.values()),"receiptSha256":helper["sha"](receipt),"headStillObserved":confirmed_git("rev-parse","--verify","HEAD").strip()==head}))
