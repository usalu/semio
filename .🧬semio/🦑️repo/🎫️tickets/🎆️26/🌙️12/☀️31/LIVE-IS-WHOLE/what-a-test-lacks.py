"""🧭️ Follows the relative imports of a TypeScript file over live plus a stage and names every file on the way that is nowhere, with who names it. Package names are followed through the workspaces' package.json when they point to a file of the repository; others are not. Reads only. Usage, from the checkout root: python3 -I what-a-test-lacks.py <file> [stage]"""
import glob,json,os,re,subprocess,sys
T=os.path.expanduser("~/.local/share/semio/"+sys.argv[2]+"/tree/") if len(sys.argv)>2 else None;at=lambda p:p if os.path.isfile(p) else T+p if T and os.path.isfile(T+p) else None
K={}
for f in subprocess.run(["git","-c","core.quotepath=off","ls-files","--","🧰️framework/*package.json"],capture_output=True,text=True).stdout.split("\n"):
    if f and os.path.isfile(f):
        try:j=json.load(open(f,encoding="utf8"))
        except ValueError:continue
        if isinstance(j,dict) and j.get("name"):K[j["name"]]=(os.path.dirname(f),j.get("exports") or {".":j.get("main")})
def pick(v):
    while isinstance(v,dict):v=v.get("source") or v.get("import") or v.get("default") or v.get("types") or next(iter(v.values()),None)
    return v if isinstance(v,str) else None
R=re.compile(r'(?:\bfrom|\bimport)\s*\(?\s*["\']([^"\'\n]+)["\']');seen=set();todo=[sys.argv[1]];gone={};outside=set()
while todo:
    p=todo.pop()
    if p in seen:continue
    seen.add(p);f=at(p)
    if not f or not p.endswith((".ts",".tsx",".mjs",".js")):continue
    x=re.sub(r"/\*.*?\*/","",open(f,encoding="utf8",errors="replace").read(),flags=re.S)
    for m in R.finditer(x):
        if re.search(r"(?:^|\n)\s*(?:import|export)\s+type\b[^;]*$",x[max(0,m.start()-400):m.start()]):continue
        s=m[1].split("?")[0]
        if s.startswith("."):q=os.path.normpath(os.path.join(os.path.dirname(p),s))
        else:
            n=next((k for k in sorted(K,key=len,reverse=True) if s==k or s.startswith(k+"/")),None)
            if not n:continue
            d,e=K[n];sub="."+s[len(n):];v=pick(e.get(sub)) if isinstance(e,dict) else e if sub=="." else None
            if not v and isinstance(e,dict):
                for a,b in e.items():
                    if "*" in a:
                        h,t=a.split("*",1)
                        if sub.startswith(h) and sub.endswith(t):b=pick(b);v=b and b.replace("*",sub[len(h):len(sub)-len(t) or None])
            if not v:outside.add(s);continue
            q=os.path.normpath(os.path.join(d,v))
        c=next((q+y for y in("",".ts",".tsx",".mjs",".js","/index.ts") if at(q+y)),None)
        if c:todo.append(c)
        else:gone.setdefault(q,p)
print(len(seen),"files followed | nowhere:",len(gone));[print("  ",k,"<-",v[-70:]) for k,v in sorted(gone.items())];print("package names not followed:",sorted(outside)[:12])
