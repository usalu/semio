import sys,re
t=open(sys.argv[1]+".conflict",encoding="utf8").read()
t=re.sub(r"<<<<<<< stage\n.*?\|\|\|\|\|\|\| base\n.*?=======\n(.*?)>>>>>>> cur\n",lambda m:m.group(1),t,flags=re.S)
open(sys.argv[1],"w",encoding="utf8").write(t)
