"""Files that TypeScript or JavaScript of live, published in the last days, imports by a relative path but live lacks. Reads the journals and live. Argument: days back; `--json` prints rows for the fetcher."""
import collections,glob,json,os,re,sys,time
root="/Users/ueli/Documents/semio/";since=time.time()-86400*float(sys.argv[1]);F={};E=(".ts",".tsx",".mts",".mjs",".js",".cjs")
for s in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
    if "/._" in s or os.path.getmtime(s)<since: continue
    for l in open(s,encoding="utf-8",errors="replace"):
        if '"put"' not in l: continue
        try: j=json.loads(l)
        except ValueError: continue
        t=int(j["hlc"].split("-")[0])/1000;p=j["path"]
        if t>=since and p.endswith(E) and not p.startswith((".🧬semio",".git/")) and t>F.get(p,(0,))[0]: F[p]=(t,s.split("/")[6])
X=re.compile(r"""^\s*(?:import|export)\b[^"'`;]*?["'](\.{1,2}/[^"'\n?]+)["']|^\s*\}\s*from\s*["'](\.{1,2}/[^"'\n?]+)["']|(?<![\w.])import\(\s*["'](\.{1,2}/[^"'\n?]+)["']""",re.M);n=0;out=[]
for f in F:
    try: t=open(root+f,encoding="utf-8",errors="replace").read()
    except OSError: continue
    for m in X.finditer(t):
        q=next(g for g in m.groups() if g);n+=1;p=os.path.normpath(os.path.join(os.path.dirname(f),q));alternatives=[p]+[p+e for e in(*E,".d.ts",".json","/index.ts")]+[re.sub(r"\.m?js$",e,p) for e in(".ts",".tsx",".mts") if re.search(r"\.m?js$",p)]
        if not any(os.path.exists(root+a) for a in alternatives): out.append((p,f,t[:m.start()].count("\n")+1))
if "--json" in sys.argv: print(json.dumps([{"path":p,"by":f,"line":i,"origin":F[f][1],"sentMs":F[f][0]*1000} for p,f,i in out],ensure_ascii=False));sys.exit()
print("files",len(F),"relative imports",n,"missing on live",len({p for p,*_ in out}),collections.Counter(F[f][1] for _,f,_ in out).most_common())
for p,f,i in sorted(out): print(("test " if "🧪️" in f or ".test." in f else "CODE "),p[-120:],"| by",f.split("/")[-2]+"/"+f.split("/")[-1],i,F[f][1],time.strftime("%d %b %H:%M",time.localtime(F[f][0])))
