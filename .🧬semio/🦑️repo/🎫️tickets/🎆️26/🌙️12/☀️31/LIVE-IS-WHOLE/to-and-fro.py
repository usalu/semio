"""🎾️ Files two people's Macs send in turn: A, B, A within an hour (the second turn), from the journals alone. Says for each whether a text came back word for word. Leaves out tickets, 🗑️generated, locks and the schema indexes tools write, and what g1-server sends. Usage: python3 -I to-and-fro.py [days, 14] [minutes, 60] [list]"""
import collections,glob,json,os,sys,time
days=float(sys.argv[1]) if len(sys.argv)>1 else 14;span=60*float(sys.argv[2] if len(sys.argv)>2 else 60);now=time.time();ev=collections.defaultdict(list)
for f in glob.glob("/Users/Shared/semio-store/v1/origins/g1-m*/segments/*.jsonl"):
    if "/._" in f or os.path.getmtime(f)<now-days*86400:continue
    for l in open(f,encoding="utf8",errors="replace"):
        try:x=json.loads(l)
        except ValueError:continue
        p=x.get("path","");t=int(x["hlc"][:13])/1000
        if x.get("operation")=="put" and t>now-days*86400 and "/🎫️tickets/" not in p and "🗑️generated" not in p and "schema-document-index" not in p and not p.endswith(("Cargo.lock","bun.lock",".lock")):ev[p].append((t,x["hlc"].split("-",2)[2],x.get("sha256","")))
hit=[]
for p,r in ev.items():
    r.sort();run=[]
    for e in r:
        if not run or run[-1][1]!=e[1]:run.append(e)
        else:run[-1]=e
    for a,b,c in zip(run,run[1:],run[2:]):
        if a[1]==c[1] and c[0]-a[0]<=span:hit.append((c[0],a[1],b[1],p,c[2]==a[2],c[2]!=b[2]));break
back=[h for h in hit if h[4] and h[5]];print(len(ev),"files |",len(hit),"with A, B, A in",int(span/60),"minutes |",len(back),"of them with A's very text back over B's |",round(len(hit)/days,1),"and",round(len(back)/days,1),"a day")
print("by day",dict(sorted(collections.Counter(time.strftime("%m-%d",time.localtime(h[0])) for h in hit).items())));print("very text back, by day",dict(sorted(collections.Counter(time.strftime("%m-%d",time.localtime(h[0])) for h in back).items())))
if "list" in sys.argv:[print(time.strftime("%d. %H:%M",time.localtime(t)),a,b,"VERY TEXT BACK" if k and d else "",p[-90:]) for t,a,b,p,k,d in sorted(hit) if k and d or "pending-picture" in p or "analytic" in p]
