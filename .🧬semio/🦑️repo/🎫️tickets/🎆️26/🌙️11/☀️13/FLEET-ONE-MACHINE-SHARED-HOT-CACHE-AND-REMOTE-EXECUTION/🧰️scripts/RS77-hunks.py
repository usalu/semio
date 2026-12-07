import sys,re,difflib
f=sys.argv[1];t=open(f,encoding="utf8").read()
for m in re.finditer(r"<<<<<<< stage\n(.*?)\|\|\|\|\|\|\| base\n(.*?)=======\n(.*?)>>>>>>> live\n",t,re.S):
    st,ba,li=m.groups();print("=== HUNK at",t[:m.start()].count("\n")+1)
    tk=lambda x:re.findall(r"\s+|\w+|[^\w\s]",x)
    b=tk(ba)
    for nm,x in(("stage",st),("live",li)):
        print("--",nm,"vs base")
        sm=difflib.SequenceMatcher(None,b,tk(x),autojunk=False)
        for op,i1,i2,j1,j2 in sm.get_opcodes():
            if op!="equal":print("  ",op,repr("".join(b[max(0,i1-6):i1])),"|",repr("".join(b[i1:i2])),"->",repr("".join(tk(x)[j1:j2])))
