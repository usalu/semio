"""🧺️ Lays the left-behind files that code on live names (no tests) as stages, one for each caller's neighbourhood: fetches them byte for byte from their Mac, adds every other left-behind file of that Mac those texts or their tests name, joins groups that share a file or a caller, and says for each group: files, callers, whether another running Mac has something at one of the paths (then it is NOT for the standing yes), and what the fetched texts name that is nowhere. Lands nothing. Usage, from the checkout root: python3 -I left-behind-groups.py"""
import sys;"--old" in sys.argv and (sys.argv.remove("--old") or True) or sys.exit("STOPS: this older program does not say when a Mac gives no real answer (too large, left for the next call, no answer). Move it to ask_mac.py first, or run it with --old and read its numbers as at least.")
import collections,glob,hashlib,json,os,re,shutil,subprocess,sys,tempfile,time
D=os.path.dirname(os.path.abspath(__file__));G=D+"/🗑️generated/";S=os.path.expanduser("~/.local/share/semio/");N=json.load(open(G+"left-behind-named.json",encoding="utf8"));ALL=json.load(open(sorted(glob.glob(D+"/new-files-left-behind-*.json"))[-1],encoding="utf8"))
test=lambda f:any(k in f for k in("🧪️","/tests",".test.","_test."));T={}
def text(m,p):
    if (m,p) not in T:
        o=tempfile.mkdtemp();subprocess.run([sys.executable,"-I",D+"/on-the-machine.py",m,o,p],capture_output=True);f=glob.glob(o+"/*");T[m,p]=open(f[0],"rb").read() if len(f)==1 else None;shutil.rmtree(o)
    return T[m,p]
def names(p,x):
    d=os.path.dirname(p);x=x.decode("utf8","replace");r={os.path.normpath(os.path.join(d,q)) for q in re.findall(r"[\"'`]((?:\.{1,2}/)?[^\"'`\n]{1,300}\.(?:rs|ts|tsx|mjs|json|csv|graphql|wgsl))[\"'`]",x) if "://" not in q and "{" not in q and "$" not in q}
    return r|({d+"/"+q+".rs" for q in re.findall(r"^\s*(?:pub(?:\([^)]*\))? )?mod (\w+);",x,re.M)} if p.endswith(".rs") else set())
stages=[]
for m,l in N.items():
    mine={p for _,_,p in ALL[m] if not os.path.lexists(p)};groups=[]
    for t,n,p,h in l:
        c=[f for f in h if not test(f)] or list(h)
        if os.path.lexists(p) or not c:continue
        F,todo,gone={p},[p],set()
        while todo:
            q=todo.pop();x=text("g1-"+m,q)
            if x is None:gone.add("NO ANSWER "+q);continue
            for r in names(q,x):
                if r in mine and r not in F:F.add(r);todo.append(r)
                elif r not in mine and not os.path.lexists(r) and r.startswith(("✏️s","🧰️","🌎️")):gone.add(r)
        groups.append([F,set(c),gone])
    i=0
    while i<len(groups):
        for j in range(len(groups)-1,i,-1):
            if groups[i][0]&groups[j][0] or groups[i][1]&groups[j][1] or {os.path.dirname(c) for c in groups[i][1]}&{os.path.dirname(c) for c in groups[j][1]}:
                for k in range(3):groups[i][k]|=groups[j][k]
                groups.pop(j);i=-1;break
        i+=1
    stages+=[(m,*g) for g in groups]
P=sorted({p for _,F,_,_ in stages for p in F});dirs=sorted({os.path.dirname(p) for p in P});at=collections.defaultdict(dict)
for m in("m01","m07","m10","m14","m15","m16","m18","m21"):
    for i in range(0,len(dirs),50):
        try:
            for w in json.loads(subprocess.run(["repo","fleet","mesh","call","g1-"+m,"listing","--json","--language=en","--input="+json.dumps({"dirs":dirs[i:i+50]},ensure_ascii=False)],capture_output=True,text=True,timeout=40).stdout)["result"]["rows"]:
                for e in w.get("entries",[]):at[w["dir"]+"/"+e[0]][m]=e[2]
        except Exception:at["!"][m]=1
for f in glob.glob(S+"left-behind-[0-9][0-9]-m[0-9][0-9]-stage"):shutil.rmtree(f)
for k,(m,F,C,gone) in enumerate(stages,1):
    n=f"left-behind-{k:02}-{m}";d=S+n+"-stage/";os.makedirs(d+"tree");ok=True
    for p in sorted(F):
        x=text("g1-"+m,p);ok&=x is not None
        if x is not None:os.makedirs(os.path.dirname(d+"tree/"+p),exist_ok=True);open(d+"tree/"+p,"wb").write(x)
    json.dump({"version":1,"id":n,"lane":"agent","title":f"New files of g1-{m} that its sync left behind and live names already, byte for byte","after":[],"deletes":[],"bases":{p:None for p in sorted(F)}},open(d+"stage.json","w"),ensure_ascii=False)
    others={p[-60:]:{o:z for o,z in at[p].items() if o!=m} for p in F if set(at[p])-{m}};print(f"## {n} | {len(F)} files, {sum(test(p) for p in F)} of them tests","" if ok else "| NOT ALL FETCHED","| ANOTHER MAC HAS ONE: "+str(others) if others else "");print("   called by",*(c[-95:] for c in sorted(C)[:3]))
    if gone:print("   NAMED AND NOWHERE:",*(g[-110:] for g in sorted(gone)[:4]),len(gone))
print("no answer:",dict(at["!"]),time.strftime("%T"))
