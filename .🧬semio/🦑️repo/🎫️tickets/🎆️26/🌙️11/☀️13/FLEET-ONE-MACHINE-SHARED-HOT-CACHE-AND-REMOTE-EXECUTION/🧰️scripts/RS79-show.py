import sys,re,difflib
f=sys.argv[1];W=int(sys.argv[2]) if len(sys.argv)>2 else 60
t=open(f,encoding="utf-8",errors="replace").read().split("\n")
i=0;n=0
def toks(s):return re.findall(r"\w+|\s+|[^\w\s]",s)
def dif(a,b):
    A="\n".join(a);B="\n".join(b);ta,tb=toks(A),toks(B);out=[]
    for op,i1,i2,j1,j2 in difflib.SequenceMatcher(None,ta,tb,autojunk=False).get_opcodes():
        if op!="equal":
            ctx=("".join(ta[max(0,i1-8):i1]))[-W:]
            out.append("   @..%s [-%s-]{+%s+}"%(ctx.replace("\n","\\n"),"".join(ta[i1:i2])[:400],"".join(tb[j1:j2])[:400]))
    return out
while i<len(t):
    if t[i].startswith("<<<<<<< "):
        j=i+1;S=[];B=[];C=[];cur=S
        while not t[j].startswith(">>>>>>> "):
            if t[j].startswith("||||||| "):cur=B
            elif t[j]=="=======":cur=C
            else:cur.append(t[j])
            j+=1
        n+=1;print("== hunk",n,"line",i+1,"stage/base/cur lines",len(S),len(B),len(C))
        print("  STAGE vs BASE");[print(x) for x in dif(B,S)]
        print("  CUR vs BASE");[print(x) for x in dif(B,C)]
        i=j
    i+=1
