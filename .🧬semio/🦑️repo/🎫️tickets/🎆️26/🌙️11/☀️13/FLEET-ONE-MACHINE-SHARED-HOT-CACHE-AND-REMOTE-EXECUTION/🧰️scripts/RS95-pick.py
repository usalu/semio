import sys
f=sys.argv[1];ch=sys.argv[2:];t=open(f,encoding="utf-8",newline="").read().split("\n");o=[];i=0;k=0
while i<len(t):
    if t[i].startswith("<<<<<<< "):
        S=[];B=[];C=[];cur=S;i+=1
        while not t[i].startswith(">>>>>>> "):
            if t[i].startswith("||||||| "):cur=B
            elif t[i]=="=======":cur=C
            else:cur.append(t[i])
            i+=1
        c=ch[k];k+=1
        o+= S if c=="s" else C if c=="c" else S+C if c=="sc" else C+S
    else:o.append(t[i])
    i+=1
open(f[:-len(".conflict")],"w",encoding="utf-8",newline="").write("\n".join(o))
