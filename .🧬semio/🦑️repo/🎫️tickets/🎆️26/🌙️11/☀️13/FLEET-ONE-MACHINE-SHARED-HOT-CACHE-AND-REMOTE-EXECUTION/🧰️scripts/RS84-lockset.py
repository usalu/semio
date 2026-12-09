import sys,re
t=open(sys.argv[1]+".conflict",encoding="utf8").read()
dep=re.compile(r'^ "[^"]+",?$')
def f(m):
    S,B,C=m.groups();s,b,c=[[x for x in g.split("\n") if x] for g in (S,B,C)]
    if not all(dep.match(x) for x in s+b+c):return C
    r=[x for x in dict.fromkeys(b+s+c) if (x in s or x not in b) and (x in c or x not in b)]
    return "".join(x+"\n" for x in sorted(set(r),key=lambda x:x.strip()))
t=re.sub(r"<<<<<<< stage\n(.*?)\|\|\|\|\|\|\| base\n(.*?)=======\n(.*?)>>>>>>> cur\n",f,t,flags=re.S)
open(sys.argv[1],"w",encoding="utf8").write(t)
