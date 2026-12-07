import sys,os
f=sys.argv[1];n=int(sys.argv[2]);new=sys.stdin.read()
if new.endswith("\n"):new=new[:-1]
t=open(f,encoding="utf-8",newline="").read().split("\n");o=[];i=0;k=0
while i<len(t):
    if t[i].startswith("<<<<<<< "):
        j=i
        while not t[j].startswith(">>>>>>> "):j+=1
        k+=1
        if k==n:o+=new.split("\n") if new!="" else []
        else:o+=t[i:j+1]
        i=j+1
    else:o.append(t[i]);i+=1
rem=sum(1 for l in o if l.startswith("<<<<<<< "))
out=f[:-len(".conflict")] if rem==0 and f.endswith(".conflict") else f
open(out,"w",encoding="utf-8",newline="").write("\n".join(o))
if rem==0 and f.endswith(".conflict"):os.remove(f) if False else None
print("wrote",out,"remaining",rem)
