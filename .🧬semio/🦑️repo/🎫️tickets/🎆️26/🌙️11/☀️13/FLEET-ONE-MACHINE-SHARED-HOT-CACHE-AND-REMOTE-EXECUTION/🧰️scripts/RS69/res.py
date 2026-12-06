import sys,re
src,dst=sys.argv[1],sys.argv[2]
subs=[tuple(a.split("=>",1)) for a in sys.argv[3:]]
s=open(src,encoding="utf8").read()
pat=re.compile(r"<<<<<<< stage\n(.*?)=======\n(.*?)>>>>>>> live\n",re.S)
ms=list(pat.finditer(s));print("conflicts",len(ms))
def pick(i,m):
    a,b=m.group(1),m.group(2)
    mode=subs[i][0] if i<len(subs) else "?"
    if mode=="stage":return a
    if mode=="live":return b
    if mode=="both":return a+b
    if mode=="sub":
        x,y=subs[i][1].split("|",1);return b.replace(x,y)
    raise SystemExit("unresolved %d"%i)
out=[];pos=0
for i,m in enumerate(ms):out.append(s[pos:m.start()]);out.append(pick(i,m));pos=m.end()
out.append(s[pos:]);open(dst,"w",encoding="utf8").write("".join(out))
