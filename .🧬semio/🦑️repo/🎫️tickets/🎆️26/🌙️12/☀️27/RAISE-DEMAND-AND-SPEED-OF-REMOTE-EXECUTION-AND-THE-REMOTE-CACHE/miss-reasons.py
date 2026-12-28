"""🔎️ Counts why unit cache reads missed on this machine and how many missed keys the fleet had stored before (publish events of this machine's lanes only)."""
import json,glob,collections,time
c=collections.Counter();k=collections.Counter();hours=collections.defaultdict(collections.Counter);ex={}
stored={};miss=[]
for f in glob.glob(".cache/b/r/m/u/x/p*.jsonl")+[".cache/b/r/m/u/x/uploader.jsonl"]:
    for l in open(f,errors="ignore"):
        try:x=json.loads(l)
        except: continue
        kind=x.get("kind");k[kind]+=1
        if kind=="remote-miss":
            r=str(x.get("reason") or x.get("detail"))[:60];c[r]+=1;ex.setdefault(r,x);miss.append((x["atMs"],x.get("key"),r))
        if kind in("remote-miss","remote-hit"): hours[time.strftime("%d %H",time.localtime(x["atMs"]/1000))][kind]+=1
        if kind in("publish","remote-publish","remote-hit") and x.get("key"): stored[x["key"]]=min(stored.get(x["key"],9e18),x["atMs"])
print(k.most_common(8));print("miss reasons",c.most_common(12))
for r,x in list(ex.items())[:3]: print(json.dumps(x)[:400])
again=sum(1 for at,key,_ in miss if key in stored and stored[key]<at-60000)
print("misses of a key this machine had seen stored more than 1 min before:",again,"of",len(miss))
for h in sorted(hours): print(h,dict(hours[h]),"hit share",round(hours[h]["remote-hit"]/sum(hours[h].values()),2))
