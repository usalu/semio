import sys,re
dep=re.compile(r'^ "[^"]+",?$')
def resolve(S,B,C):
    s,b,c=[x.split("\n") for x in (S,B,C)]
    if len(s)==len(b)==len(c):
        out=[]
        for x,y,z in zip(s,b,c):
            if x==y:out.append(z)
            elif z==y or z==x:out.append(x)
            else:return None
        return "\n".join(out)
    s,b,c=[[x for x in g.split("\n") if x] for g in (S,B,C)]
    if all(dep.match(x) for x in s+b+c):
        r=[x for x in dict.fromkeys(b+s+c) if (x in s or x not in b) and (x in c or x not in b)]
        return "".join(x+"\n" for x in sorted(set(r),key=lambda x:x.strip())).rstrip("\n")
    if len(b)>=10 and len(c)<=2:return C.rstrip("\n")
    return None
tag=sys.argv[1];t=open(tag+".conflict",encoding="utf8").read();bad=[0]
def f(m):
    r=resolve(*m.groups())
    if r is None:bad[0]+=1;return m.group(0)
    return r+"\n"
t=re.sub(r"<<<<<<< stage\n(.*?)\|\|\|\|\|\|\| base\n(.*?)=======\n(.*?)>>>>>>> cur\n",f,t,flags=re.S)
if bad[0]==0:open(tag,"w",encoding="utf8").write(t);print(tag,"resolved")
else:print(tag,"UNRESOLVED",bad[0])
