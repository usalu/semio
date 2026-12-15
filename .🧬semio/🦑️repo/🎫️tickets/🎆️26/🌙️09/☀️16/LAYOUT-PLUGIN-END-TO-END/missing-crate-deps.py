import os,re,sys
ident=sys.argv[1];crate=ident.replace("_","-");write="--write" in sys.argv;dep_path_of=sys.argv[2] if len(sys.argv)>2 and not sys.argv[2].startswith("--") else None
mans={}
for top in ("🧰️framework","✏️s"):
    for d,ds,fs in os.walk(top):
        ds[:]=[x for x in ds if x not in("target","node_modules")]
        if "Cargo.toml" in fs:
            p=os.path.join(d,"Cargo.toml");t=open(p,encoding="utf-8").read()
            m=re.search(r'(?ms)^\[lib\].*?^path\s*=\s*"([^"]+)"',t)
            if m and "[package]" in t: mans[os.path.normpath(os.path.dirname(os.path.join(d,m.group(1))))]=p
users=set()
for top in ("🧰️framework","✏️s"):
    for d,ds,fs in os.walk(top):
        ds[:]=[x for x in ds if x not in("target","node_modules")]
        for f in fs:
            if f.endswith(".rs"):
                fp=os.path.join(d,f)
                try: s=open(fp,encoding="utf-8").read()
                except: continue
                if ident in s:
                    x=os.path.normpath(d)
                    while x and x not in mans: x=os.path.dirname(x)
                    if x: users.add((mans[x],fp))
miss={}
for man,fp in users:
    t=open(man,encoding="utf-8").read()
    if re.search(r'(?m)^'+re.escape(crate)+r'\s*=',t) or ('name = "'+crate+'"') in t: continue
    miss.setdefault(man,[]).append(fp)
for man,fps in sorted(miss.items()):
    print(man);[print("   ",f) for f in fps[:3]]
print("missing",len(miss))
if write and dep_path_of:
    for man in miss:
        rel=os.path.relpath(dep_path_of,os.path.dirname(man))
        t=open(man,encoding="utf-8").read()
        t=re.sub(r'(?m)^\[dependencies\]\n','[dependencies]\n'+crate+' = { path = "'+rel+'" }\n',t,count=1)
        open(man,"w",encoding="utf-8").write(t);print("added",man)
