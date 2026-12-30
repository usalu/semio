"""🚨️ Would a clean join take lines from live that the machine may never have received? A line that live has and the join drops is in doubt when an older published version of the file did not have it yet and the line did not come from this machine: then the machine's text may just be from before it. Such joins become `join-in-doubt` in <name>-sorted.json and leave <name>-sorted/tree. Reads live and journals; writes only there.
Usage: python3 -I join-doubt.py <m22> [machine, when the name has a tag: m08-tools m08]"""
import collections,glob,json,os,sys
name=sys.argv[1];m="g1-"+(sys.argv[2] if len(sys.argv)>2 else name);L=os.path.expanduser("~/.local/share/semio/");R="/Users/ueli/Documents/semio/";S="/Users/Shared/semio-store/v1/";rows=json.load(open(L+name+"-sorted.json"));J={r["path"]:r for r in rows if r["state"]=="clean-join"};H=collections.defaultdict(list)
for f in glob.glob(S+"origins/*/segments/*.jsonl"):
    if "/._" in f:continue
    o=f.split("/")[-3]
    for l in open(f,encoding="utf8",errors="replace"):
        i=l.find('"path":"');p=l[i+8:l.find('"',i+8)]
        if p in J and '"operation":"put"' in l:e=json.loads(l);H[p].append((e["hlc"],o,e["sha256"]))
def lines(b):return {x.strip() for x in b.decode("utf8","replace").split("\n") if x.strip()}
read=lambda f:open(f,"rb").read() if os.path.isfile(f) else None;n=collections.Counter();show=[]
for p,r in J.items():
    joined=read(L+name+"-sorted/tree/"+p);live=read(R+p)
    if joined is None or live is None:n["gone"]+=1;continue
    drops=lines(live)-lines(joined);doubt=[]
    if drops:
        seen=[(o,lines(b)) for _,o,s in sorted(H[p]) for b in [read(f"{S}blobs/{s[:2]}/{s}")] if b is not None]
        for x in drops:
            first=next((k for k,(o,t) in enumerate(seen) if x in t),None)
            if first is None or first>0 and seen[first][0]!=m:doubt.append(x)
    r["live-lines-dropped"]=len(drops);r["in-doubt"]=len(doubt)
    if doubt:r["state"]="join-in-doubt";r["doubt"]=[x[:160] for x in doubt[:5]];os.remove(L+name+"-sorted/tree/"+p);n["in doubt"]+=1;show.append((len(doubt),len(drops),p))
    else:n["drops only lines it knew" if drops else "drops nothing"]+=1
json.dump(rows,open(L+name+"-sorted.json","w"),ensure_ascii=False,indent=0);print(name,"joins",len(J),dict(n));[print("  ",*x[:2],x[2][-110:]) for x in sorted(show,reverse=True)[:12]]
