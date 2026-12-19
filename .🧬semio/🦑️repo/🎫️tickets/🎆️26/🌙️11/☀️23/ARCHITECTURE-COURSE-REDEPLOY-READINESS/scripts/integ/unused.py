import re,sys,glob,os
R=sys.argv[1]
def keys(p):
    st=[];out=[]
    for i,l in enumerate(open(p).read().split("\n")):
        m=re.match(r'^(\s*)([A-Za-z0-9_]+): (\{|phrase\()',l)
        if not m: 
            if re.match(r'^\s*\},?$',l) and st: st.pop()
            continue
        ind=len(m.group(1))//2
        while len(st)>=ind and st: st.pop()
        if m.group(3)=="{": st.append(m.group(2))
        else: out.append((".".join(st+[m.group(2)]),i+1))
    return out
src=""
for f in glob.glob(R+"/🔨️modules/**/*.ts*",recursive=True)+[R+"/🟦️.tsx"]:
    if os.path.isfile(f): src+=open(f).read()
used=set(re.findall(r'"(course(?:\.[a-zA-Z]+){2,3})"',src))
for b in ["🔠️english-bundle","🔡️german-bundle"]:
    ks=keys(R+"/🔨️modules/🌐️i18n/"+b+"/🟦️.ts")
    print(b,len(ks),[k for k,_ in ks if k not in used])
