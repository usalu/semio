import os,re,sys
root=sys.argv[1];seen=set();queue=[os.path.join(root,"📜️script.ts")];miss=[]
imp=re.compile(r'import\s*(?:type\s*)?\{([^}]*)\}\s*from\s*["\'](\.[^"\']+\.ts)["\']',re.S)
exp_cache={}
def exports(p):
    if p in exp_cache:return exp_cache[p]
    s=open(p,encoding="utf-8").read();names=set(re.findall(r'export\s+(?:declare\s+)?(?:async\s+)?(?:function\*?|const|let|var|class|type|interface|enum|abstract\s+class)\s+([A-Za-z_$][\w$]*)',s))
    for g in re.findall(r'export\s*(?:type\s*)?\{([^}]*)\}',s):
        for n in g.split(","):
            n=n.strip().replace("type ","")
            if n:names.add(n.split(" as ")[-1].strip())
    star=re.findall(r'export\s*\*\s*from\s*["\'](\.[^"\']+\.ts)["\']',s)
    exp_cache[p]=(names,star,s);return exp_cache[p]
def has(p,n,depth=0):
    names,star,_=exports(p)
    if n in names:return True
    return depth<8 and any(os.path.exists(q) and has(q,n,depth+1) for q in (os.path.normpath(os.path.join(os.path.dirname(p),x)) for x in star))
while queue:
    p=queue.pop()
    if p in seen or not os.path.exists(p):continue
    seen.add(p)
    try:s=open(p,encoding="utf-8").read()
    except:continue
    for names,spec in imp.findall(s):
        q=os.path.normpath(os.path.join(os.path.dirname(p),spec))
        if not os.path.exists(q):miss.append(f"FILE {p} -> {spec}");continue
        for n in names.split(","):
            n=n.strip()
            if not n:continue
            n=re.sub(r'^type\s+','',n).split(" as ")[0].strip()
            if not has(q,n):miss.append(f"{n}  in {q}  <- {p}")
        queue.append(q)
    for spec in re.findall(r'(?:from|import)\s*\(?\s*["\'](\.[^"\']+\.ts)["\']',s):queue.append(os.path.normpath(os.path.join(os.path.dirname(p),spec)))
print(len(seen),"files");print("\n".join(sorted(set(miss))))
