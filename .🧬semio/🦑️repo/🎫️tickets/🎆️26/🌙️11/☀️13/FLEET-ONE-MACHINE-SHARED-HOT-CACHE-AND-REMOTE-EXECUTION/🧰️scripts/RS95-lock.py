import sys,re
f=sys.argv[1];t=open(f,encoding="utf-8",newline="").read().split("\n");o=[];i=0
while i<len(t):
    if t[i].startswith("<<<<<<< "):
        S=[];B=[];C=[];cur=S;i+=1
        while not t[i].startswith(">>>>>>> "):
            if t[i].startswith("||||||| "):cur=B
            elif t[i]=="=======":cur=C
            else:cur.append(t[i])
            i+=1
        allr=S+B+C
        if not all(re.fullmatch(r' "[^"]+",?',l) for l in allr):print("NONLIST",f);sys.exit(1)
        keep=[l for l in B if l in S and l in C]
        res=set(keep)|(set(S)-set(B))|(set(C)-set(B))
        o+=sorted(res,key=lambda l:l.strip(' ",'))
    else:o.append(t[i])
    i+=1
open(f[:-len(".conflict")],"w",encoding="utf-8",newline="").write("\n".join(o))
