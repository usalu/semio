import sys,importlib.util,json,collections,glob
S=sys.argv[1];W=sys.argv[2];sys.path.insert(0,S);sys.argv=[S+"/name.py",S,W]
def load(n):
    sp=importlib.util.spec_from_file_location(n,S+"/%s.py"%n);m=importlib.util.module_from_spec(sp);sp.loader.exec_module(m);return m
nm=load("name");wd=load("dis")
def locs(fn,depth,seen):
    if fn<nm.imports or fn in seen:return []
    seen.add(fn)
    l,t=nm.describe(fn,3)
    if l or depth==0:return [x[-70:] for x in l]+[x[:60] for x in t][:1]
    out=[]
    for _,op,a in wd.dis(fn)[1]:
        if op=='call':
            for x in locs(a,depth-1,seen):
                if x not in out:out.append(x)
        if len(out)>=4:break
    return out
for fn in (576,436,1006,2086,1253,733,569,3364,3718,312,1221):
    s,e=nm.code[fn-nm.imports]
    l,t=nm.describe(fn,5)
    print(fn,e-s,[x[-80:] for x in l],t[:2] or '', '' if l else locs(fn,2,set())[:4])
