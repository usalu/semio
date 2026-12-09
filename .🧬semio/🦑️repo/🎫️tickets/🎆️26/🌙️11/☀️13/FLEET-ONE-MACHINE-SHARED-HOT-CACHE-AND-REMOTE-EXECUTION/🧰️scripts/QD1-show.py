import sys,glob,re
lim=int(sys.argv[2]) if len(sys.argv)>2 else 1500
for f in sorted(glob.glob(sys.argv[1]+"__*.conflict")):
  t=open(f,encoding="utf8").read();print("#####",f,open(f[:-8]+"path").read().split("\n")[1][-70:])
  for i,m in enumerate(re.finditer(r"<<<<<<< stage\n(.*?)\|\|\|\|\|\|\| base\n(.*?)=======\n(.*?)>>>>>>> tip\n",t,re.S),1):
    print("--- conflict",i);
    for n,x in zip("SBT",m.groups()):print(n,":",x[:lim].replace("\n","\n   "))
