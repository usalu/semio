import json,statistics as st,collections
p='/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/🗑️generated/memory/samples.jsonl'
R=collections.defaultdict(list)
for l in open(p):
    d=json.loads(l); m=d.get('memory'); g=d.get('grants')
    if isinstance(m,str): m=json.loads(m); g=json.loads(g) if isinstance(g,str) else g
    if not m: continue
    h=m['host']
    if h['totalMegabytes']!=16384: continue
    R[d['origin'].strip('"')].append((m['atMs'],h,g))
def q(a,f): a=sorted(a); return a[min(len(a)-1,int(f*len(a)))]
av=[];dd={60:[],180:[]};below=[];above=[];unreal=[]
for o,rows in R.items():
    rows.sort(key=lambda r:r[0])
    for i,(t,h,g) in enumerate(rows):
        a=h['availableMegabytes'];av.append(a)
        rate=h.get('swapOutMegabytesPerSecond') or 0
        (below if a<3276 else above).append((rate,h['pressure']))
        for w in dd:
            fut=[r[1]['availableMegabytes'] for r in rows[i+1:] if r[0]-t<=w*1000]
            if fut: dd[w].append(max(0,a-min(fut)))
        if g: unreal.append((g.get('bookedMegabytes',0)-sum(x.get('observedMegabytes') or 0 for x in g.get('top',[])), g.get('count',0)))
print('workers',len(R),'samples',len(av),{o:len(v) for o,v in R.items()})
ts=[r[0] for v in R.values() for r in v]; print('span h',(max(ts)-min(ts))/3.6e6)
print('available p1 p5 p10 p50 p90',[q(av,f) for f in (.01,.05,.1,.5,.9)])
for w,a in dd.items(): print('drawdown',w,'s p50 p90 p95 p99 max',[q(a,f) for f in (.5,.9,.95,.99)],max(a))
for n,s in (('below floor',below),('above floor',above)):
    print(n,len(s),'swapout>=1.6MB/s %.1f%%'%(100*sum(r>=16.4 for r,_ in s)/max(1,len(s))),'median rate',st.median([r for r,_ in s]) if s else None,'pressure',collections.Counter(p for _,p in s))
print('booked-observed(top) p50 p90',q([u for u,_ in unreal],.5),q([u for u,_ in unreal],.9))
