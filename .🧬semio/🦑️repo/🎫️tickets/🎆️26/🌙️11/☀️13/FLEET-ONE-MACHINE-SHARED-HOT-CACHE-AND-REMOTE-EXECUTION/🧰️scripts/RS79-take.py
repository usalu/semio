import sys
f=sys.argv[1];side=sys.argv[2];hunks=sys.argv[3] if len(sys.argv)>3 else "all"
sel=None if hunks=="all" else {int(x) for x in hunks.split(",")}
t=open(f,encoding="utf-8",newline="").read().split("\n");o=[];i=0;n=0;rem=0
while i<len(t):
    if t[i].startswith("<<<<<<< "):
        j=i+1;S=[];B=[];C=[];cur=S
        while not t[j].startswith(">>>>>>> "):
            if t[j].startswith("||||||| "):cur=B
            elif t[j]=="=======":cur=C
            else:cur.append(t[j])
            j+=1
        n+=1
        if sel is None or n in sel:
            o+={"stage":S,"cur":C,"base":B,"both":C+S,"both2":S+C}[side]
        else:o+=t[i:j+1];rem+=1
        i=j+1
    else:o.append(t[i]);i+=1
out=f[:-len(".conflict")] if rem==0 else f
open(out,"w",encoding="utf-8",newline="").write("\n".join(o));print("wrote",out,"remaining",rem)
