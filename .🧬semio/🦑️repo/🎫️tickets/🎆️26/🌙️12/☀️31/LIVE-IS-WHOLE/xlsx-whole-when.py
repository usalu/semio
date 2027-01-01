"""🗓️ For each commit that touched XLSX: how many Rust files of it name a module file the commit does not hold, tests apart. Shows when the folder was last whole by name; says nothing about whether it compiled. Reads git only. Usage, from the checkout root: python3 -I xlsx-whole-when.py [how many commits, 40]"""
import os,re,subprocess,sys
X="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/";git=lambda *a,i=None:subprocess.run(["git","-c","core.quotepath=off",*a],capture_output=True,input=i).stdout
C=[l.split(" ",1) for l in git("log","--format=%h %ad","--date=format:%d %b %H:%M","-n",(sys.argv[1:] or ["40"])[0],"--",X).decode().split("\n") if l];cache={}
def names(b):
    if b not in cache:cache[b]=re.findall(r'(#\[cfg\(test\)\]\s*)?#\[path *= *"([^"]+\.rs)"\]',git("cat-file","blob",b).decode(errors="replace"))
    return cache[b]
for c,d in C:
    T={p:m.split()[2] for m,p in (l.split("\t",1) for l in git("ls-tree","-r","-z",c,"--",X).decode().split("\0") if l)};miss=[];test=0
    for p,b in T.items():
        if not p.endswith(".rs"):continue
        for t,q in names(b):
            x=os.path.normpath(os.path.dirname(p)+"/"+q)
            if x.startswith(X) and x not in T:
                if t or "🧪️tests" in x or "test" in os.path.basename(x):test+=1
                else:miss.append(x[len(X)+40:])
    print(c,d,len(T),"files | named and missing:",len(miss),"| in tests",test,"|",*[m[-46:] for m in miss[:2]],flush=True)
