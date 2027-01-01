"""🕳️ Names on live that lead nowhere: Rust modules (`mod x;`, with or without #[path]), included files, and relative imports of TypeScript, in the tracked files below ✏️s, 🧰️framework and 🌎️hub and in those the journals brought in two days. Code and tests apart; says which of the missing files lie unsent on a running Mac by the newest left-behind list. Leaves out comments and names inside inline modules or templates, so it can miss some; a name made by a macro or a cfg for another platform can be counted wrongly. Reads only. Writes 🗑️generated/nowhere-on-live.json. Usage, from the checkout root: python3 -I nowhere-on-live.py"""
import collections,glob,json,os,re,subprocess,time
D=os.path.dirname(os.path.abspath(__file__));T=("✏️s/","🧰️framework/","🌎️hub/");F=set(subprocess.run(["git","-c","core.quotepath=off","ls-files","--",*(t+"*"+e for t in T for e in(".rs",".ts",".tsx",".mjs"))],capture_output=True,text=True).stdout.split("\n"))
for f in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
    if time.time()-os.path.getmtime(f)>2*86400:continue
    for l in open(f,encoding="utf8",errors="replace"):
        try:p=json.loads(l).get("path","")
        except ValueError:continue
        if p.startswith(T) and p.endswith((".rs",".ts",".tsx",".mjs")):F.add(p)
test=lambda p:any(k in p for k in("🧪️","/tests/",".test.","_test.","_tests.","🧫️"));U=lambda x:re.sub(r"\\u\{([0-9A-Fa-f]+)\}",lambda c:chr(int(c[1],16)),x)
P=re.compile(r'(?m)^((?:#\[[^\n]*\]\s*)*)(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;');I=re.compile(r'\binclude(?:_str|_bytes)?!\s*\(\s*"([^"]+)"\s*,?\s*\)');M=re.compile(r'(?m)^(?:import|export)\b[^;\'"\n]*?(?:\n[^;\'"]*?)?\bfrom\s*["\'](\.{1,2}/[^"\']+)["\']|^import\s*["\'](\.{1,2}/[^"\']+)["\']|\bimport\(\s*["\'](\.{1,2}/[^"\']+)["\']');rows=[];n=0
for p in sorted(F):
    try:t=open(p,encoding="utf8",errors="replace").read()
    except OSError:continue
    n+=1;d=os.path.dirname(p);add=lambda kind,x,at,tst:rows.append((kind,tst,p,t.count("\n",0,at)+1,os.path.normpath(os.path.join(d,x))))
    if p.endswith(".rs"):
        for m in P.finditer(t):
            a=m[1];q=re.search(r'#\[path\s*=\s*"([^"]+)"',a);s=os.path.basename(p)[:-3];x=[U(q[1])] if q else [m[2]+".rs",m[2]+"/mod.rs",s+"/"+m[2]+".rs",s+"/"+m[2]+"/mod.rs"]
            if not any(os.path.exists(os.path.join(d,y)) for y in x):add("mod",x[0],m.start(),"test" in a or test(p) or test(x[0]))
        for m in I.finditer(t):
            s=t.rfind("\n",0,m.start())+1;x=U(m[1])
            if "//" in t[s:m.start()] or os.path.exists(os.path.join(d,x)):continue
            add("include",x,m.start(),test(p) or test(x) or bool(re.search(r"#\[cfg\((?:all\(|any\()?test\b",t[max(0,s-2500):s])))
    else:
        for m in M.finditer(t):
            x=(m[1] or m[2] or m[3]).split("?")[0]
            if "${" in x or any(os.path.exists(os.path.join(d,x+e)) for e in("",".ts",".tsx",".mjs",".js","/index.ts")) or x.endswith(".js") and os.path.exists(os.path.join(d,x[:-3]+".ts")):continue
            add("import",x,m.start(),test(p))
L={p:m for m,l in json.load(open(sorted(glob.glob(D+"/new-files-left-behind-*.json"),key=os.path.getmtime)[-1],encoding="utf8")).items() for _,_,p in l};json.dump([(*r,L.get(r[4])) for r in rows],open(D+"/🗑️generated/nowhere-on-live.json","w",encoding="utf8"),ensure_ascii=False,indent=0)
print(time.strftime("%T"),n,"files read")
for w,tst in(("CODE",False),("TESTS",True)):
    r=[x for x in rows if x[1]==tst];f={x[4] for x in r};print(w,len(r),"names,",len(f),"missing files | by kind",dict(collections.Counter(x[0] for x in r)),"| lying on a Mac",dict(collections.Counter(L[x] for x in f if x in L)),"| on none of the list",sum(x not in L for x in f))
    if not tst:
        c=collections.Counter("/".join(x[2].split("/")[:5]) for x in r);print(*c.most_common(25),sep="\n")
