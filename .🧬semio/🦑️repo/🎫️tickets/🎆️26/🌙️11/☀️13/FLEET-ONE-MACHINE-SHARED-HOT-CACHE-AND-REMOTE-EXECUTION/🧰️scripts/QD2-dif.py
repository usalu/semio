import re,sys,difflib
t=open(sys.argv[1],encoding='utf8').read();lim=int(sys.argv[2]) if len(sys.argv)>2 else 400
for k,m in enumerate(re.finditer(r"<<<<<<< stage\n(.*?)\|\|\|\|\|\|\| base\n(.*?)=======\n(.*?)>>>>>>> cur\n",t,re.S)):
    s,b,c=m.groups();print("#### hunk",k,len(s),len(b),len(c))
    print("-- stage vs base")
    for l in difflib.unified_diff(b.split("\n"),s.split("\n"),lineterm="",n=0):
        if not l.startswith(("---","+++")):print(l[:lim])
    print("-- cur vs base")
    for l in difflib.unified_diff(b.split("\n"),c.split("\n"),lineterm="",n=0):
        if not l.startswith(("---","+++")):print(l[:lim])
