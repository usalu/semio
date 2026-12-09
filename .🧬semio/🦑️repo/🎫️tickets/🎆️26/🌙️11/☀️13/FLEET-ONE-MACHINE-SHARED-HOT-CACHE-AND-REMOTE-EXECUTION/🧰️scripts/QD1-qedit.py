import sys,os,json
# usage: qedit.py QUEUE op args ; ops: move-before ID BEFORE_ID | deps ID a,b | drop ID | adddep ID dep
Q=sys.argv[1];op=sys.argv[2];a=sys.argv[3:]
L=open(Q,encoding="utf8").read().split("\n")
trail=L[-1]==""
if trail:L=L[:-1]
f=lambda i:next(k for k,l in enumerate(L) if l.split()[:1]==[i])
if op=="move-before":
    l=L.pop(f(a[0]));L.insert(f(a[1]),l)
elif op=="deps":
    p=L[f(a[0])].split()[:2];L[f(a[0])]=" ".join(p+([a[1]] if a[1] else []))
elif op=="adddep":
    p=L[f(a[0])].split();d=p[2].split(",") if len(p)>2 else []
    if a[1] not in d:d.append(a[1])
    L[f(a[0])]=" ".join(p[:2]+[",".join(d)])
elif op=="drop":
    L.pop(f(a[0]))
t=Q+".qd1tmp";open(t,"w",encoding="utf8").write("\n".join(L)+("\n" if trail else ""));os.replace(t,Q)
print("ok",op,a)
