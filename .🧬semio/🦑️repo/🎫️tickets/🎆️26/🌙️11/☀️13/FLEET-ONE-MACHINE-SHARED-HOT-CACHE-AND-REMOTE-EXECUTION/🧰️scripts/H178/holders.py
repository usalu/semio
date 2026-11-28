import os,re,statistics,collections
d=os.path.join(os.environ["TMPDIR"],"semio-footprint")
pat=re.compile(r"sample step (source\.served)[^:]*: footprint (\d+) MB.*?managed (\d+) MB, external (\d+) MB, buffers (\d+) MB, (\d+) objects, loop lag \d+ ms; most numerous: (.*)$")
best=[]
for n in os.listdir(d):
    if not n.endswith(".log"):continue
    top=None
    for line in open(os.path.join(d,n),errors="ignore"):
        m=pat.search(line)
        if m:
            f,mg,e,b,o=map(int,m.groups()[1:6])
            if top is None or mg>top[1]:top=(f,mg,e,o,m.group(7))
    if top:best.append(top)
print("plans served from the sealed source:",len(best))
for name,i in(("footprint",0),("managed",1),("external",2),("objects",3)):
    v=sorted(x[i] for x in best);print(f"{name:10} p50={v[len(v)//2]} p90={v[int(len(v)*.9)]} max={v[-1]}")
cls=collections.defaultdict(list)
for f,mg,e,o,text in best:
    for part in text.split(", "):
        k,_,c=part.rpartition(" ")
        if c.isdigit():cls[k].append(int(c))
print("top holders by constructor (median count at the managed peak sample, share of median objects):")
med=statistics.median(x[3] for x in best)
for k,v in sorted(cls.items(),key=lambda kv:-statistics.median(kv[1]))[:8]:
    print(f"  {k:28} median {int(statistics.median(v)):8}  max {max(v):8}  {100*statistics.median(v)/med:4.1f}% of objects")
