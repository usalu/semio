import sys,importlib.util,re,collections
S=sys.argv[1];W=sys.argv[2];sys.path.insert(0,S);sys.argv=[S+"/name.py",S,W]
def load(n):
    sp=importlib.util.spec_from_file_location(n,S+"/%s.py"%n);m=importlib.util.module_from_spec(sp);sp.loader.exec_module(m);return m
nm=load("name");wd=load("dis")
from wasmstack import leb
m=nm.m;p=8
while p<len(m):
    sid=m[p];p+=1;size,p=leb(m,p);end=p+size
    if sid==7:
        n,q=leb(m,p)
        for _ in range(n):
            l,q=leb(m,q);name=m[q:q+l].decode();q+=l;kind=m[q];q+=1;idx,q=leb(m,q)
            if idx in(6347,301,576):print("export",name,idx)
    p=end
for fn in (6347,301,576):
    rows=wd.dis(fn)[1];ops=collections.Counter(op for _,op,_ in rows)
    calls=collections.Counter(a for _,op,a in rows if op=="call")
    s,e=nm.code[fn-nm.imports]
    print(fn,"bytes",e-s,"instr",len(rows),"loops",ops.get("loop",0))
    print("  ops",ops.most_common(22))
    print("  calls",calls.most_common(12))
