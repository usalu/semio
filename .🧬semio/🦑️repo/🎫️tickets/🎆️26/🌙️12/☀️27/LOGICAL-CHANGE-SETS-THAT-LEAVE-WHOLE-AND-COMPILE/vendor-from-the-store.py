#!/usr/bin/env python3
"""📦️ vendor-from-the-store.py <folder with Cargo.lock> <vendor folder>: lays every registry crate of a lock into a directory source, from the fleet's own fetched files, each checked against the lock's checksum. No network."""
import hashlib,io,json,os,re,sys,tarfile
S="/Users/Shared/semio-store/v1/fleet/fetch/";L,V=sys.argv[1],sys.argv[2];os.makedirs(V,exist_ok=True);n=0
for name,version,sha in re.findall(r'name = "([^"]+)"\nversion = "([^"]+)"\nsource = "registry[^"]*"\nchecksum = "([0-9a-f]{64})"',open(L+"/Cargo.lock",encoding="utf8").read()):
    d=f"{V}/{name}-{version}"
    if os.path.exists(d+"/.cargo-checksum.json"):continue
    data=open(S+sha[:2]+"/"+sha,"rb").read();assert hashlib.sha256(data).hexdigest()==sha,name
    with tarfile.open(fileobj=io.BytesIO(data),mode="r:gz") as t:
        for m in t.getmembers():
            p=os.path.normpath(m.name)
            if p.startswith(("..","/")) or not p.startswith(f"{name}-{version}") or not m.isfile():continue
            q=V+"/"+p;os.makedirs(os.path.dirname(q),exist_ok=True);open(q,"wb").write(t.extractfile(m).read())
    json.dump({"files":{},"package":sha},open(d+"/.cargo-checksum.json","w"));n+=1
print(n,"crates laid")
