#!/usr/bin/env python3
"""🧩 missing-halves.py <hour from> <hour to> ("28 08:10" "28 08:50", December): of the program files under the library's build folder that were last changed in that time: exported names that no other program uses (only tests, or nobody), names a .d.mts declares and its .mjs does not export, and the other way round. Reading only, by names: a name used through `import *` is seen as used, one in a text or a comment too."""
import os,re,subprocess,sys,time
R="/Users/ueli/Documents/semio/";B=[R+"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library",R+"🧰️framework/🔨️modules/🏃️process"]
E=re.compile(r"^\s*export\s+(?:declare\s+)?(?:async\s+)?(?:const|let|function\*?|class|enum)\s+([\w$]+)",re.M);L=re.compile(r"export\s*\{([^}]*)\}")
def given(t):return set(E.findall(t))|{x.split(" as ")[-1].strip() for m in L.findall(t) for x in m.split(",") if x.strip() and not x.strip().startswith("type ")}
at=lambda s:time.mktime(time.strptime("2026 12 "+s,"%Y %m %d %H:%M"));a,b=at(sys.argv[1]),at(sys.argv[2]);texts={};hour=[]
for root in B:
    for d,ds,fs in os.walk(root):
        ds[:]=[x for x in ds if x not in("node_modules","target",".cache","🗑️generated")]
        for f in fs:
            if f.endswith((".ts",".mjs",".js",".mts")):
                p=os.path.join(d,f);texts[p]=open(p,encoding="utf8",errors="replace").read()
                if a<=os.path.getmtime(p)<=b:hour.append(p)
word=re.compile(r"[\w$]+");users={}
for p,t in texts.items():
    for w in set(word.findall(t)):users.setdefault(w,set()).add(p)
short=lambda p:p.split("📚️library/")[-1].split("🏃️process/")[-1];test=lambda p:"🧪️test" in p or ".test." in p
print(len(texts),"files read,",len(hour),"of that hour")
for p in sorted(hour):
    if test(p):continue
    if p.endswith(".d.mts"):
        q=p[:-6]+".mjs"
        if q in texts:
            x,y=given(texts[p]),given(texts[q]);print(short(p),"| declared, not exported:",sorted(x-y) or "none","| exported, not declared:",sorted(y-x) or "none")
        continue
    twin=p[:-4]+".d.mts" if p.endswith(".mjs") else p
    for n in sorted(given(texts[p])):
        u={x for x in users.get(n,()) if x not in(p,twin)};prog=[x for x in u if not test(x)]
        if not prog:
            inside=len(re.findall(r"(?<![\w$])"+re.escape(n)+r"(?![\w$])",texts[p]))-1
            print(short(p),"|",n,"| used by no other program;","tests:",len(u),"| own file:",inside)
