import sys,re
f=sys.argv[1];t=open(f,encoding="utf8").read();n=[0]
def g(m):n[0]+=1;return m.group(1)+m.group(3)
t=re.sub(r"<<<<<<< stage\n(.*?)\|\|\|\|\|\|\| base\n(.*?)=======\n(.*?)>>>>>>> live\n",g,t,flags=re.S)
open(f,"w",encoding="utf8").write(t);print("union of",n[0],"hunks; markers left",t.count("<<<<<<<"))
