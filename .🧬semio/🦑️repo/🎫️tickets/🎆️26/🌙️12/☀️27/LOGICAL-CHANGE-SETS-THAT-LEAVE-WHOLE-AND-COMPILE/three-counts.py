"""🔢️ Groups every file of a full listing by name, size and time only: no file is read. G1 equal size as a published version of the path and a time that fits its arrival, G2 equal size and another time, G3 no published version of that size (not compared), G4 path unknown to all journals: a equal size as live, b another size than live, c not on live. Prints counts, writes <m>-groups.json.
Usage: python3 -I three-counts.py <m22>"""
import collections,glob,json,os,random,re,sys,time
m=sys.argv[1];L=os.path.expanduser("~/.local/share/semio/");S=json.load(open(L+m+"-full.json"));F=S["files"];R="/Users/ueli/Documents/semio/";O="/Users/Shared/semio-store/v1/origins/";V=collections.defaultdict(list);began=time.time()
for f in glob.glob(O+"*/segments/*.jsonl"):
    if "/._" in f:continue
    who=f[len(O):].split("/")[0]
    for l in open(f,encoding="utf8",errors="replace"):
        i=l.find('"path":"');p=l[i+8:l.find('"',i+8)]
        if p not in F:continue
        b=re.search(r'"bytes":(\d+)',l);h=re.search(r'"hlc":"(\d+)',l);s=l.find('"sha256":"')
        if b and h and s>=0:V[p].append((int(b[1]),int(h[1]),who,l[s+10:s+74]))
G=collections.defaultdict(list);gap=collections.Counter()
for p,(size,when) in F.items():
    if p not in V:
        try:l=os.stat(R+p).st_size
        except OSError:l=None
        G["4c in no journal, not on live" if l is None else "4a in no journal, live's size" if l==size else "4b in no journal, not live's size"].append(p);continue
    same=[v for v in V[p] if v[0]==size]
    if not same:G["3 no published version of this size"].append(p);continue
    d=min((when-v[1] for v in same),key=abs);own=any(v[2]=="g1-"+m for v in same)
    gap["own" if own else "other",next((k for k in(-86400,-3600,-60,-1,1,60,600,3600,86400) if d/1000<k),"later")]+=1
    G["1 equal size, time fits" if -2000<=d<=3600_000 or own and abs(d)<86400_000 else "2 equal size, other time"].append(p)
print("listing done",S["done"],"files",len(F),"| journals",round(time.time()-began),"s");[print(k,len(v)) for k,v in sorted(G.items())];print("time minus put (s, upper bound)",sorted(gap.items(),key=str));json.dump(G,open(L+m+"-groups.json","w"),ensure_ascii=False)
