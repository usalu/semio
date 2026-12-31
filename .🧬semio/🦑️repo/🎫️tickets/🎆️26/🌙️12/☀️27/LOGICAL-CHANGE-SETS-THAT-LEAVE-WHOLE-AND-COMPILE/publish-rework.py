"""🔁️ What a machine's `publish` works on again in every round, seen from the store: the daemon sets the time of a content to now each time it handles its file, so a file nobody sent whose content was touched in the last minutes is being worked on again. Takes the texts of <m>-unsent.sqlite that no journal has for their path, looks at their contents in the store twice, and names files, spacing and kinds. Reads only.
Usage: python3 -I publish-rework.py <m15> [seconds between the two looks=0]"""
import collections,glob,json,os,re,sqlite3,sys,time
m=sys.argv[1];gap=float(sys.argv[2]) if len(sys.argv)>2 else 0;B="/Users/Shared/semio-store/v1/";d=sqlite3.connect("file:"+os.path.expanduser(f"~/.local/share/semio/{m}-unsent.sqlite")+"?mode=ro",uri=True,timeout=60)
X={p:(s,t) for p,s,t in d.execute("select path,sha256,mtime_ms from files")};sent=collections.defaultdict(set)
for f in glob.glob(B+"origins/*/segments/*.jsonl"):
    if "/._" in f:continue
    for l in open(f,encoding="utf8",errors="replace"):
        i=l.find('"path":"');p=l[i+8:l.find('"',i+8)]
        if p in X:
            j=l.find('"sha256":"');sent[p].add(l[j+10:j+74] if j>=0 else "")
W={p:v for p,v in X.items() if v[0] not in sent[p]};print(len(X),"texts known,",len(W),"never sent for their path:",sum(not sent[p] for p in W),"new,",sum(bool(sent[p]) for p in W),"edits")
def look():
    r={}
    for p,(s,_) in W.items():
        try:r[p]=os.stat(f"{B}blobs/{s[:2]}/{s}").st_mtime
        except OSError:pass
    return r
a=look();now=time.time();
if gap:time.sleep(gap)
b=look() if gap else a;last=time.time();hot=sorted((t,p) for p,t in b.items() if last-t<900);again=[p for p in b if p in a and b[p]>a[p]]
kind=lambda p:"ticket" if p.startswith(".🧬semio/") else "test" if re.search(r"🧪️|\.test\.",p) else p.split("/")[0]
gaps=sorted(y[0]-x[0] for x,y in zip(hot,hot[1:]) if 0<=y[0]-x[0]<30)
print(len(b),"of them lie in the store;",len(hot),"touched in the last 15 minutes;",len(again),"touched again between the looks")
if gaps:print("time between two touches: middle %.2f s, 9 of 10 below %.2f s, sum %.0f s"%(gaps[len(gaps)//2],gaps[int(len(gaps)*.9)],sum(gaps)))
print("kinds",collections.Counter((kind(p),"new" if not sent[p] else "edit") for _,p in hot).most_common(8));[print(time.strftime("%H:%M:%S",time.localtime(t)),"written",time.strftime("%d %H:%M",time.localtime(W[p][1]/1000)),"new" if not sent[p] else "edit",p[-120:]) for t,p in hot[-12:]]
json.dump([p for _,p in hot],open(os.path.expanduser(f"~/.local/share/semio/{m}-rework.json"),"w"),ensure_ascii=False)
