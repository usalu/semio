import sys,re
f,*pairs=sys.argv[1:]
t=open(f,encoding="utf8").read()
rep=open(pairs[0],encoding="utf8").read().split("\n#####\n")
pat=re.compile(r"<<<<<<< stage\n.*?>>>>>>> live\n",re.S)
hs=list(pat.finditer(t));assert len(hs)==len(rep),(len(hs),len(rep))
out=[];at=0
for m,r in zip(hs,rep):
    out.append(t[at:m.start()]);out.append(r if r.endswith("\n") else r+"\n");at=m.end()
out.append(t[at:]);open(f,"w",encoding="utf8").write("".join(out));print("resolved",len(hs))
