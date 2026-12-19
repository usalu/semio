import re,sys,os
root=sys.argv[1]; apply=sys.argv[2]=="apply"
key=re.compile(r'("?)openFilesMaximum("?)(\s*):(\s*)(-?\d[\d_.]*|null|[A-Za-z_][\w.]*)(?![\w.(|\[])')
def span(t,a,b):
    d=0;i=a
    while i>=0:
        c=t[i]
        if c in '}])': d+=1
        elif c in '{[(':
            if d==0: break
            d-=1
        i-=1
    s=i;d=0;j=b
    while j<len(t):
        c=t[j]
        if c in '{[(': d+=1
        elif c in '}])':
            if d==0: break
            d-=1
        j+=1
    return s,j
changed=[]
for dp,dn,fn in os.walk(root):
    dn[:]=[d for d in dn if d not in("node_modules","target",".git")]
    for f in fn:
        p=os.path.join(dp,f)
        if not f.endswith((".ts",".rs",".py",".json")):continue
        if "🧪" not in p and "🧫" not in p and not f.endswith(".json"):continue
        try:t=open(p,encoding="utf8").read()
        except:continue
        if "swapOutMegabytesPerSecond" not in t or "openFilesMaximum" not in t:continue
        out=[];last=0;n=0
        for m in key.finditer(t):
            s,e=span(t,m.start(),m.end())
            if "attachedImages" in t[s:e]:continue
            if "swapOutMegabytesPerSecond" not in t[s:e] and "openFiles" not in t[s:e].replace("openFilesMaximum",""):continue
            q=m.group(1)
            nl=re.match(r'[ \t]*\n([ \t]*)',t[m.end():])
            if nl and t[m.end():].lstrip(" \t").startswith("\n") and not t[m.end():].lstrip(" \t\n").startswith("}"):
                pass
            rest=t[m.end():m.end()+1]
            if q=='"':
                sep=m.group(3)+":"+m.group(4)
                ins=f',"attachedImages"{m.group(3)}:{m.group(4)}'+("None" if f.endswith(".py") else "null")
            else: ins=",attachedImages:null"
            out.append(t[last:m.end()]);out.append(ins);last=m.end();n+=1
        out.append(t[last:])
        if n:
            changed.append((p,n))
            if apply:open(p,"w",encoding="utf8").write("".join(out))
for p,n in changed:print(n,p.replace(root,""))
print(len(changed),"files")
