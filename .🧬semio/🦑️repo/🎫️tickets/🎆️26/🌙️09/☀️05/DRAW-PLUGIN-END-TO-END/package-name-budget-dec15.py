import os,re,sys,bisect
R="/Users/ueli/Documents/semio"
P="semio-s-artifact-stdio-"
M=[(P+"contract-editing-artifact-tree-view",P+"contract-editing-tree-view"),(P+"dwg-snapshot-objects-associativity",P+"dwg-snapshot-objects-assoc"),(P+"xlsx-base-workbook-physical-commit",P+"xlsx-base-workbook-commit")]
M+=[(a.replace("-","_"),b.replace("-","_")) for a,b in M]
skip={".cache","target",".git","node_modules","tickets"}
def key(b):
    n=re.search(r'^name = "([^"]*)"',b,re.M);v=re.search(r'^version = "([^"]*)"',b,re.M)
    return (n.group(1),v.group(1) if v else "")
def lock(t):
    parts=t.split("\n[[package]]\n");head,blocks=parts[0],parts[1:]
    ren=[b for b in blocks if any(a in b.split("\n",3)[0] for a,_ in M[:3])]
    out=[]
    for b in blocks:
        for a,n in M[:3]:
            if re.search(r'^name = "%s"$'%re.escape(a),b,re.M):b=b.replace('name = "%s"'%a,'name = "%s"'%n,1)
        def deps(m):
            lines=m.group(1).split("\n");ent=[l for l in lines if l.startswith(' "')]
            new=ent
            if any(a in m.group(1) for a,_ in M[:3]):
                new=[l for l in ent]
                for a,n in M[:3]:new=[l.replace('"%s'%a,'"%s'%n) for l in new]
                if ent==sorted(ent):new=sorted(new)
            return "dependencies = [\n"+"\n".join(new)+"\n]"
        b=re.sub(r'dependencies = \[\n((?: "[^\n]*",?\n?)*)\]',lambda m:deps(m),b)
        out.append(b)
    changed=[i for i,(o,b) in enumerate(zip(blocks,out)) if key(o)!=key(b)]
    keys=[key(b) for b in out]
    for i in sorted(changed,reverse=True):
        b=out.pop(i);k=keys.pop(i);j=bisect.bisect(keys,k);out.insert(j,b);keys.insert(j,k)
    return "\n[[package]]\n".join([head]+out)
n=0
for d,ds,fs in os.walk(R):
    ds[:]=[x for x in ds if x not in skip]
    for f in fs:
        p=os.path.join(d,f)
        try:t=open(p,encoding="utf-8").read()
        except Exception:continue
        if not any(a in t for a,_ in M):continue
        o=t
        if f=="Cargo.lock":t=lock(t)
        else:
            for a,b in M:t=t.replace(a,b)
        if t!=o:open(p,"w",encoding="utf-8").write(t);n+=1;print(os.path.relpath(p,R))
print("changed",n,file=sys.stderr)
