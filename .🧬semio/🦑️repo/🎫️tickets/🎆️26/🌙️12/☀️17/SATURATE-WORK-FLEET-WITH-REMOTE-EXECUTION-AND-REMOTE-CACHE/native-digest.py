import hashlib,os,sys
root=sys.argv[1] if len(sys.argv)>1 else "/Users/ueli/Documents/semio"
SKIP={"🧪️tests","🧫️fixtures","target","node_modules","🗑️generated",".cache",".git"}
FOREIGN={"📋️project.json","📋️build-owners.json","🔒️dependencies.json","package.json"}
found=[f for f in ["Cargo.toml","Cargo.lock","rust-toolchain.toml",".cargo/config.toml"] if os.path.isfile(os.path.join(root,f))]
def walk(d,prefix):
    for name in os.listdir(d):
        if name in SKIP: continue
        p=prefix+"/"+name; full=os.path.join(d,name)
        if os.path.isdir(full) and not os.path.islink(full): walk(full,p)
        elif os.path.isfile(full) and (name.endswith(".rs") or name=="Cargo.toml" or (name.endswith(".json") and name not in FOREIGN and not name.startswith("tsconfig"))): found.append(p)
walk(os.path.join(root,"🧰️framework"),"🧰️framework")
found.sort(key=lambda s:s.encode())
h=hashlib.sha256()
for p in found:
    data=open(os.path.join(root,p),"rb").read()
    h.update(p.encode()+b"\0"+str(len(data)).encode()+b"\0"); h.update(data)
print(h.hexdigest())
