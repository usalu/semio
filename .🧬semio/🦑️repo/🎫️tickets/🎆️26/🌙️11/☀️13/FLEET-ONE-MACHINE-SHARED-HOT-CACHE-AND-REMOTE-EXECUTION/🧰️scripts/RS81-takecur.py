import sys,re
f=sys.argv[1];subs=[a.split("=>",1) for a in sys.argv[2:]]
t=open(f,encoding="utf8",newline="").read()
def r(m):
    c=m.group(1)
    for a,b in subs:c=c.replace(a,b)
    return c
o=re.sub(r"<<<<<<< stage\n.*?\|\|\|\|\|\|\| base\n.*?=======\n(.*?)>>>>>>> cur\n",r,t,flags=re.S)
open(f[:-len(".conflict")],"w",encoding="utf8",newline="").write(o);print("ok",o.count("<<<<<<<"))
