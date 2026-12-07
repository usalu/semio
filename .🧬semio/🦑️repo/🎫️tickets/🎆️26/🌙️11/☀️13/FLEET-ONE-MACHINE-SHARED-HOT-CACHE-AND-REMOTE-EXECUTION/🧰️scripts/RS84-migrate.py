import sys,os,re,json,hashlib,collections,subprocess
# usage: RS84-migrate.py <stage> <tipdir-with-bases.json> <repo path>... : rewrites `semio_framework_value::X` uses in the staged-or-tip file to the leaf crate the stage already uses for X; sets base from the tip; stage tree gets the new content. map is learned from the stage tree itself
S,tip=sys.argv[1:3];paths=sys.argv[3:]
M=os.path.join(os.path.dirname(os.path.abspath(S)),"") 
mp=collections.defaultdict(collections.Counter)
for dp,_,fs in os.walk(S+"/tree"):
    for f in fs:
        if f.endswith(".rs"):
            t=open(dp+"/"+f,encoding="utf8",errors="replace").read()
            for m in re.finditer(r"semio_framework_value_(\w+)::(\w+)",t):mp[m.group(2)][m.group(1)]+=1
best={k:v.most_common(1)[0][0] for k,v in mp.items()}
d=json.load(open(S+"/stage.json"));bj=json.load(open(tip+"/bases.json"))
def mig(t):
    miss=set()
    def one(m):
        seg=m.group(1)
        c=best.get(seg)
        if c is None:miss.add(seg);return m.group(0)
        return "semio_framework_value_%s::%s"%(c,seg)
    t=re.sub(r"semio_framework_value::(\w+)",one,t)
    def grp(m):
        names=[x.strip() for x in m.group(1).split(",") if x.strip()];by=collections.defaultdict(list)
        for n in names:
            b=n.split("::")[0].split(" as ")[0].strip();c=best.get(b)
            if c is None:miss.add(b);by[None].append(n)
            else:by[c].append(n)
        if None in by:return m.group(0)
        return "".join("use semio_framework_value_%s::{%s};"%(c,", ".join(v)) for c,v in by.items())
    t=re.sub(r"use semio_framework_value::\{([^}]*)\};",grp,t)
    return t,miss
for p in paths:
    src=S+"/tree/"+p if os.path.exists(S+"/tree/"+p) else tip+"/"+p
    b=open(tip+"/"+p,"rb").read();h=hashlib.sha256(b).hexdigest()
    t=open(src,"rb").read().decode("utf8");crlf=b"\r\n" in b
    t=t.replace("\r\n","\n");n,miss=mig(t)
    if crlf:n=n.replace("\n","\r\n")
    os.makedirs(os.path.dirname(S+"/tree/"+p),exist_ok=True);open(S+"/tree/"+p,"w",encoding="utf8",newline="").write(n)
    os.makedirs(S+"/base",exist_ok=True);open(S+"/base/"+h,"wb").write(b);d["bases"][p]=h
    print("migrated",p[-60:],"unmapped",sorted(miss))
json.dump(d,open(S+"/stage.json","w"),ensure_ascii=False,indent=1)
