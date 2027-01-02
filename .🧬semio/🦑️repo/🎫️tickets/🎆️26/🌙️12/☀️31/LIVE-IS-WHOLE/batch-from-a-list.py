"""🚚️ Prepares the half-hour batch: takes a list of files live names and lacks (json rows with path and namedBy), leaves out what live has now, the double files watched, held folders and everything two running Macs have or nobody has, looks for other new files beside the rest on the owner's Mac, and writes the two inputs left-behind-groups.py reads. Reads only. Usage, from the checkout root: python3 -I batch-from-a-list.py <list.json>; then left-behind-groups.py, then left-behind-join.py"""
import sys;"--old" in sys.argv and (sys.argv.remove("--old") or True) or sys.exit("STOPS: this older program does not say when a Mac gives no real answer (too large, left for the next call, no answer). Move it to ask_mac.py first, or run it with --old and read its numbers as at least.")
import collections,json,os,subprocess,sys,time
D=os.path.dirname(os.path.abspath(__file__))+"/";L=json.load(open(sys.argv[1],encoding="utf8"));L=L if isinstance(L,list) else next(v for v in L.values() if isinstance(v,list));W={l.strip() for l in open(D+"double-files-watched.txt",encoding="utf8")};X=collections.defaultdict(set);HELD=("🎓️teaching/🏛️architecture/🧍️staffage","🔎️thumbnail/")
for r in L:
    p=r["path"]
    if not os.path.lexists(p) and p not in W and not any(h in p for h in HELD):X[p].add(r["namedBy"])
RUN=("m01","m07","m10","m14","m15","m16","m18","m21");at=collections.defaultdict(dict)
def ls(m,dirs):
    o={}
    for i in range(0,len(dirs),50):
        for w in json.loads(subprocess.run(["repo","fleet","mesh","call","g1-"+m,"listing","--json","--language=en","--input="+json.dumps({"dirs":dirs[i:i+50]},ensure_ascii=False)],capture_output=True,text=True,timeout=45).stdout)["result"]["rows"]:
            for e in w.get("entries",[]):o[w["dir"]+"/"+e[0]]=(e[1],e[2],e[3]/1000)
    return o
dirs=sorted({os.path.dirname(p) for p in X});ALL={m:ls(m,dirs) for m in RUN}
for m in RUN:
    for p in X:
        if p in ALL[m]:at[p][m]=ALL[m][p]
c=lambda v:f"{v[1]} {time.strftime('%d %b %H:%M:%S',time.localtime(v[2]))}"
one={p for p in X if len(at[p])==1};two={p for p in X if len(at[p])>1};none=set(X)-one-two;print(len(L),"in the list,",len(X),"still missing and allowed | one Mac",len(one),"| several",len(two),"| on no running Mac",len(none))
for p in sorted(two):print("  SEVERAL",p[-100:],{m:c(v) for m,v in at[p].items()})
for p in sorted(none):print("  NOBODY",p[-110:],"<-",sorted(X[p])[0][-50:])
A={};N={}
for m in RUN:
    P=[p for p in one if m in at[p]]
    if not P:continue
    A[m]=[];todo=sorted({os.path.dirname(p) for p in P});seen=set(todo)
    while todo:
        g=ls(m,todo);todo=[]
        for p,(k,n,t) in g.items():
            if os.path.lexists(p):continue
            if k=="d":
                if p not in seen:seen.add(p);todo.append(p)
            else:A[m].append([time.strftime("%d %b %H:%M",time.localtime(t)),n,p])
    N[m]=[(t,n,p,sorted(X[p])) for t,n,p in A[m] if p in P]
n="new-files-left-behind-2027-01-01-"+time.strftime("x%H%M")+".json";json.dump(A,open(D+n,"w",encoding="utf8"),ensure_ascii=False,indent=0);json.dump(N,open(D+"🗑️generated/left-behind-named.json","w",encoding="utf8"),ensure_ascii=False,indent=0);print({m:len(v) for m,v in N.items()},n)
open(D+"🗑️generated/several.txt","w",encoding="utf8").write("\n".join(sorted(two))+"\n")
