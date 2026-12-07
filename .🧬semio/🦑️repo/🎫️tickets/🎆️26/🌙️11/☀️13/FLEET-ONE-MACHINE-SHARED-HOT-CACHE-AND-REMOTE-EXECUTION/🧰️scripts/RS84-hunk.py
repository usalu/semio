import sys,re
# usage: RS84-hunk.py <conflict> <hunk index> <replacement file>  -> rewrites <conflict> with that hunk replaced (other hunks untouched); when no hunks remain writes <conflict minus .conflict>
f,k,r=sys.argv[1],int(sys.argv[2]),open(sys.argv[3],encoding="utf8").read()
t=open(f,encoding="utf8").read()
ms=list(re.finditer(r"<<<<<<< stage\n.*?\|\|\|\|\|\|\| base\n.*?=======\n.*?>>>>>>> cur\n",t,re.S))
m=ms[k];t=t[:m.start()]+r+t[m.end():]
open(f,"w",encoding="utf8").write(t);left=t.count("<<<<<<< stage");print("hunks left",left)
if left==0:open(f[:-len(".conflict")],"w",encoding="utf8").write(t)
