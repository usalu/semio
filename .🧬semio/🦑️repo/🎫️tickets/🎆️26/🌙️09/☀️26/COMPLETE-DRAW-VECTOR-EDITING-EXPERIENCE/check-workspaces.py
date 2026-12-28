import os,re,sys
ws=sys.argv[1]; root=os.path.dirname(ws)
def sections(p):
    cur="";out=[]
    for line in open(p,encoding="utf-8"):
        s=line.strip()
        if s.startswith("["): cur=s.strip("[]"); out.append((cur,None,None)); continue
        m=re.match(r'([A-Za-z0-9_-]+)(\.workspace)?\s*=\s*(.*)',s)
        if m and cur: out.append((cur,m[1],(".workspace" if m[2] else "")+m[3]))
    return out
C={}
def deps(wsfile):
    if wsfile not in C:
        W={}
        base=os.path.dirname(wsfile)
        for sec,k,v in sections(wsfile):
            if sec=="workspace.dependencies" and k: W[k]=(v,base)
            if sec.startswith("workspace.dependencies."):
                n=sec.split(".",2)[2]; W.setdefault(n,("",base))
                if k=="path": W[n]=('path = '+v,base)
        C[wsfile]=W
    return C[wsfile]
def ws_of(p):
    text=open(p,encoding="utf-8").read()
    m=re.search(r'^workspace\s*=\s*"([^"]+)"',text,re.M)
    if m: return os.path.normpath(os.path.join(os.path.dirname(p),m[1],"Cargo.toml"))
    d=os.path.dirname(p)
    while len(d)>1:
        c=os.path.join(d,"Cargo.toml")
        if os.path.isfile(c) and re.search(r'^\[workspace',open(c,encoding="utf-8").read(),re.M): return c
        d=os.path.dirname(d)
def path_of(v,base):
    m=re.search(r'path\s*=\s*"([^"]+)"',v or "")
    return os.path.normpath(os.path.join(base,m[1],"Cargo.toml")) if m else None
txt=open(ws,encoding="utf-8").read()
mem=re.findall(r'"([^"]+)"',re.search(r'members\s*=\s*\[(.*?)\]',txt,re.S)[1])
todo=[os.path.join(root,m,"Cargo.toml") for m in mem];seen=set();bad=set()
while todo:
    p=todo.pop()
    if p in seen: continue
    seen.add(p)
    if not os.path.isfile(p): bad.add(("absent",p,""));continue
    w=ws_of(p); W=deps(w)
    for sec,k,v in sections(p):
        if "dependencies" not in sec or sec.startswith("workspace"): continue
        parts=sec.split(".")
        if parts[-1].endswith("dependencies"):
            if not k: continue
            if v.startswith(".workspace") or re.search(r'workspace\s*=\s*true',v):
                if k not in W: bad.add(("undeclared",p,k))
                else:
                    d=path_of(*W[k])
                    if d: todo.append(d)
            else:
                d=path_of(v,os.path.dirname(p))
                if d: todo.append(d)
        else:
            n=parts[-1]
            if k=="workspace" and n not in W: bad.add(("undeclared",p,n))
            if k=="workspace" and n in W and path_of(*W[n]): todo.append(path_of(*W[n]))
            if k=="path": todo.append(os.path.normpath(os.path.join(os.path.dirname(p),v.strip('"'),"Cargo.toml")))
print(len(seen),"manifests")
for b in sorted(bad): print(*b)
