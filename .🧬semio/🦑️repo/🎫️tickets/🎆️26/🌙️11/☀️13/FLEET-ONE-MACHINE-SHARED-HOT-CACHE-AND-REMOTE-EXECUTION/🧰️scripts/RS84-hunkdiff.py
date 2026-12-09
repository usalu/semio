import re,sys,difflib
t=open(sys.argv[1]+".conflict",encoding="utf8").read()
only=[int(x) for x in sys.argv[2:]]
for i,m in enumerate(re.finditer(r"<<<<<<< stage\n(.*?)\|\|\|\|\|\|\| base\n(.*?)=======\n(.*?)>>>>>>> cur\n",t,re.S)):
    if only and i not in only:continue
    s,b,c=[x.split("\n") for x in m.groups()]
    print("-- hunk",i,len(s),len(b),len(c))
    for n,x in (("S-B",s),("C-B",c)):
        for l in list(difflib.unified_diff(b,x,lineterm="",n=0))[:16]:
            if not l.startswith(("---","+++","@@")):print(" ",n,l[:230])
