"""🔁️ Lists Cargo.toml files that declare a table or a key twice, or inherit a dependency that their workspace does not list; exit 1 when there is one. Usage: duplicate-keys.py"""
import os,re,subprocess,sys
files=[f for f in subprocess.run(["git","-c","core.quotepath=off","ls-files","-co","--exclude-standard","-z","--","*Cargo.toml"],capture_output=True,text=True).stdout.split("\0") if f]
bad=0;own={};inherited={};pointer={}
for f in files:
    try: lines=open(f,encoding="utf8").read().splitlines()
    except OSError: continue
    table,seen,depth,quoted="",set(),0,False
    for n,line in enumerate(lines,1):
        if line.count('"""')%2: quoted=not quoted; continue
        if quoted: continue
        s=re.sub(r'"[^"]*"','""',line).split("#")[0]
        head=re.match(r'\s*(\[\[?)(.+?)\]\]?\s*$',line.split(" #")[0]) if depth==0 else None
        if head:
            table=head[2] if head[1]=="[" else head[2]+str(n)
            parent,_,leaf=table.rpartition(".")
            item=(parent,leaf.strip('"')) if parent.endswith("dependencies") else ("table",table)
        else:
            key=re.match(r'\s*("[^"]+"|[\w.-]+)\s*=',line) if depth==0 else None
            depth+=s.count("[")+s.count("{")-s.count("]")-s.count("}")
            if not key: continue
            name=key[1].strip('"');item=(table,name.split(".")[0] if table.endswith("dependencies") else name)
            if table=="package" and name=="workspace": pointer[f]=re.search(r'"([^"]*)"',line)[1]
            if table.endswith("dependencies") and table!="workspace.dependencies" and re.search(r'\bworkspace\s*=\s*true',line): inherited.setdefault(f,[]).append((n,name.split(".")[0]))
        if item in seen: bad+=1; print(f"{f}:{n}: {item[0]} {item[1]}")
        seen.add(item)
    own[f]={name for table,name in seen if table=="workspace.dependencies"} if ("table","workspace") in seen or any(t.startswith("workspace") or n.startswith("workspace") for t,n in seen if t=="table" or t.startswith("workspace.")) else None
for f,entries in inherited.items():
    folder=os.path.dirname(f);home=f if own.get(f) is not None else None
    if home is None and f in pointer: home=os.path.normpath(os.path.join(folder,pointer[f],"Cargo.toml"))
    while home is None and folder:
        folder=os.path.dirname(folder);candidate=os.path.join(folder,"Cargo.toml")
        if own.get(candidate) is not None: home=candidate
    if home is None or own.get(home) is None: continue
    for n,name in entries:
        if name not in own[home]: bad+=1; print(f"{f}:{n}: {name} is not listed in {home}")
print(len(files),"manifests,",bad,"errors"); sys.exit(bool(bad))
