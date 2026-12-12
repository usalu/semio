import json,hashlib,os,shutil,sys,time,glob
V="/Users/Shared/semio-store/v1"
rec=sorted(glob.glob(f"{V}/native/darwin-aarch64/*/native.json"))[-1]
meta=json.load(open(rec)); binp=os.path.join(os.path.dirname(rec),"repo")
data=open(binp,"rb").read()
sha=hashlib.sha256(data).hexdigest()
assert sha==meta["sha256"] and len(data)==meta["bytes"],"native record does not match its binary"
D=meta["sourceDigest"]; assert len(D)==64
base=f"{V}/bootstrap/code"; target=f"{base}/{D}"
if os.path.isdir(target): print("exists",D); sys.exit(0)
tmp=f"{base}/.tmp-stl-{os.getpid()}"
os.makedirs(f"{tmp}/files/bin")
open(f"{tmp}/files/bin/repo-darwin-aarch64","wb").write(data); os.chmod(f"{tmp}/files/bin/repo-darwin-aarch64",0o755)
seal={"version":1,"digest":D,"createdMs":int(time.time()*1000),"moduleRoot":"🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree","files":[{"path":"bin/repo-darwin-aarch64","bytes":len(data),"sha256":sha,"executable":True}]}
open(f"{tmp}/sealed.json","w").write(json.dumps(seal,separators=(",",":")))
os.rename(tmp,target); print("published",D,sha[:12],len(data))
