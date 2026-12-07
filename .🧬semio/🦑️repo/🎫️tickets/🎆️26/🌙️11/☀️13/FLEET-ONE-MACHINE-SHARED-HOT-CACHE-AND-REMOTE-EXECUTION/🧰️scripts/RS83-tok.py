import sys,re,difflib,os
f=sys.argv[1];out=f[:-len(".conflict")] if f.endswith(".conflict") else f+".res"
t=open(f,encoding="utf-8",newline="").read().split("\n")
def toks(s):return re.findall(r"\w+|[ \t]+|\n|[^\w\s]",s)
def ops(a,b):return [o for o in difflib.SequenceMatcher(None,a,b,autojunk=False).get_opcodes() if o[0]!="equal"]
def lm(B,S,C):
    b,s,c=B.split("\n"),S.split("\n"),C.split("\n")
    dele=set();ins=[]
    for o,i1,i2,j1,j2 in difflib.SequenceMatcher(None,b,s,autojunk=False).get_opcodes():
        if o in("delete","replace"):dele.update(b[i1:i2])
        if o in("insert","replace"):ins.append((b[i1-1] if i1>0 else None,s[j1:j2]))
    out=[l for l in c if l not in dele or l in s]
    for anchor,new in ins:
        new=[l for l in new if l not in out]
        if not new:continue
        k=out.index(anchor)+1 if anchor in out else len(out)
        out[k:k]=new
    return "\n".join(out)
def tm(B,S,C):
    b,s,c=toks(B),toks(S),toks(C);os_,oc=ops(b,s),ops(b,c);ev=[]
    for o in os_:ev.append((o[1],o[2],"".join(s[o[3]:o[4]]),"s"))
    for o in oc:ev.append((o[1],o[2],"".join(c[o[3]:o[4]]),"c"))
    ev.sort(key=lambda e:(e[0],e[1],e[3]!="c"))
    res=[];pos=0;last=None
    for a,z,txt,w in ev:
        if last and (a,z,txt)==last[:3] and w!=last[3]:continue
        if a<pos:return None
        res.append("".join(b[pos:a]));res.append(txt);pos=z;last=(a,z,txt,w)
    res.append("".join(b[pos:]));return "".join(res)
o=[];i=0;bad=0
while i<len(t):
    if t[i].startswith("<<<<<<< "):
        j=i+1;S=[];B=[];C=[];cur=S
        while not t[j].startswith(">>>>>>> "):
            if t[j].startswith("||||||| "):cur=B
            elif t[j]=="=======":cur=C
            else:cur.append(t[j])
            j+=1
        m=tm("\n".join(B),"\n".join(S),"\n".join(C))
        if m is None and os.environ.get('LINES')=='1':m=lm("\n".join(B),"\n".join(S),"\n".join(C))
        if m is None:bad+=1;o+=t[i:j+1];print("unresolved hunk at line",i+1)
        else:o+=m.split("\n")
        i=j+1
    else:o.append(t[i]);i+=1
if bad:print("unresolved",bad);sys.exit(1)
open(out,"w",encoding="utf-8",newline="").write("\n".join(o));print("wrote",out)
