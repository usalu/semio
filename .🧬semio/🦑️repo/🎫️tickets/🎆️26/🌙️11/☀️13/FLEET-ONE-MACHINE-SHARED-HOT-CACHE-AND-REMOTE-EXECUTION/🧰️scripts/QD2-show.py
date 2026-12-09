import re,sys
t=open(sys.argv[1],encoding="utf8").read();lim=int(sys.argv[2]) if len(sys.argv)>2 else 2500
for k,m in enumerate(re.finditer(r"<<<<<<< stage\n(.*?)\|\|\|\|\|\|\| base\n(.*?)=======\n(.*?)>>>>>>> cur\n",t,re.S)):
    print("#### hunk",k)
    for n,x in zip(("STAGE","BASE","CUR"),m.groups()):print("--",n);print(x[:lim])
