import sys,re,difflib
f=sys.argv[1];t=open(f,encoding="utf8").read()
tk=lambda x:re.findall(r"\s+|\w+|[^\w\s]",x)
def fix(m):
    st,ba,li=m.groups()
    if ba=="":return st+li
    b=tk(ba);eds=[]
    for x in(st,li):
        for op,i1,i2,j1,j2 in difflib.SequenceMatcher(None,b,tk(x),autojunk=False).get_opcodes():
            if op!="equal":eds.append((i1,i2,tk(x)[j1:j2]))
    eds.sort(key=lambda e:(e[0],e[1]))
    for a,c in zip(eds,eds[1:]):
        if c[0]<a[1] or (c[0]==a[1] and (a[0]==a[1] or c[0]==c[1])):print("OVERLAP in",f[-50:],file=sys.stderr);return m.group(0)
    out=[];at=0
    for i1,i2,new in eds:out+=b[at:i1]+new;at=i2
    out+=b[at:]
    return "".join(out)
t2=re.sub(r"<<<<<<< stage\n(.*?)\|\|\|\|\|\|\| base\n(.*?)=======\n(.*?)>>>>>>> cur\n",lambda m:fix(m),t,flags=re.S)
open(f,"w",encoding="utf8").write(t2);print("remaining markers",t2.count("<<<<<<<"),f[-60:])
