"""🎬️ Read only: would the units this hub kept at home for lack of room have fitted? Each unit's peak is the highest measured one of its crate (`<unit cache>/c/*.peak`), judged against the room of the machines that stood open at that minute (record-grants.py: available - 2,457 floor - swap charge - booked and not grown into; top grants only, so an upper bound; waiting local requests are unknown, so again an upper bound). Then the same for the sizes of all measured compiles, minute by minute. Usage: python3 -I replay-no-room.py <grants.jsonl> <from HH:MM> <machine=HH:MM-HH:MM,...>..."""
import bisect,collections,glob,json,os,re,sys,time
day=time.strftime("%Y-%m-%d ");at=lambda c:time.mktime(time.strptime(day+c,"%Y-%m-%d %H:%M"))*1000;start=at(sys.argv[2])
opened={a.split("=")[0]:[tuple(map(at,w.split("-"))) for w in a.split("=")[1].split(",")] for a in sys.argv[3:]}
room=collections.defaultdict(list)
for l in open(sys.argv[1]):
    r=json.loads(l)
    if r["t"]<start or r["o"] not in opened:continue
    room[r["o"]].append((r["t"],r["a"]-2457-min(r["a"],1228,max(0,(r["s"] or 0)-4096)//2)-sum(max(0,g[6]-(g[4] or 0)) for g in r["g"])))
def at_time(o,t):
    if not any(a<=t<b for a,b in opened[o]):return None
    v=room[o];i=bisect.bisect(v,(t,1e9))-1
    return v[i][1] if i>=0 and t-v[i][0]<12e4 else None
peak=collections.defaultdict(int)
for f in glob.glob(".cache/b/r/m/u/c/*.peak"):
    try:m=max(json.load(open(f)).values())
    except (ValueError,OSError):continue
    name=os.path.basename(f)[:-5];peak[name]=max(peak[name],m)
def of(crate):
    v=[m for n,m in peak.items() if n==crate or n.endswith(crate) or n.startswith(crate+"_") and re.fullmatch(r"[0-9a-f]{6,}",n[len(crate)+1:])];return max(v) if v else None
rows=[json.loads(l) for l in open(f".cache/f/offload-counters/waits/{time.strftime('%Y-%m-%d')}.jsonl")];kept=[r for r in rows if r.get("reason")=="no-room" and r["atMs"]>=start];tab=collections.Counter();where=collections.Counter()
for r in kept:
    p=of(r["crate"]);size="unmeasured" if p is None else "<=512" if p<=512 else "<=1024" if p<=1024 else ">1024";need=2048 if p is None else p;fits=[o for o in opened if (at_time(o,r["atMs"]) or -1)>=need];tab[size,bool(fits)]+=1
    for o in fits:where[o]+=1
print("kept on this hub for no room:",len(kept),dict(tab),"by machine",dict(where))
d=json.load(open(os.path.expanduser("~/.local/share/semio/rce-logs/20261228/measured-peaks.json")))["crates"];sizes=[(v["maxMegabytes"],v["runs"]) for v in d.values()];n=sum(r for _,r in sizes)
end=max(t for v in room.values() for t,_ in v);mins=0;share=0;old=0;best=[]
t=start
while t<end:
    v=[x for x in(at_time(o,t) for o in opened) if x is not None];b=max(v) if v else 0;best.append(b);mins+=1;share+=sum(r for m,r in sizes if m<=b)/n;old+=b>=2048;t+=6e4
print(f"minutes {mins}; a unit of the measured mix fits on some open machine in {100*share/mins:.0f} %; asked with 2,048 MB: {100*old/mins:.0f} %; best room median {sorted(best)[mins//2]:.0f} MB")
