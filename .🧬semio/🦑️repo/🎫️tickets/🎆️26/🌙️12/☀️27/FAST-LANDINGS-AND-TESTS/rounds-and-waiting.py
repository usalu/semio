#!/usr/bin/env python3
"""🔗️ rounds-and-waiting.py [minutes]: does a sync round get longer with the files that Mac could not send? For each running Mac: the hub's list of unsent texts (`unsent-by-path.json`), how many of those the store holds again and again (content renewed in the last half hour, which the old program does for every waiting file in every round, by change-sets' reading), and the publish seconds of the rounds seen while it looks. Reads only.
@see arrival-lag.py"""
import collections,json,os,sys,time
S=os.path.expanduser("~/.local/share/semio/");R="/Users/Shared/semio-store/v1/origins/";B="/Users/Shared/semio-store/v1/blobs/";MACS=["g1-m%02d"%n for n in(1,7,10,14,15,16,18,21)]
def ranks(v):
    o=sorted(v);return [o.index(x)+(o.count(x)-1)/2 for x in v]
def together(a,b):
    """🎚️ The rank correlation of two rows, None when one of them does not vary."""
    x,y=ranks(a),ranks(b);n=len(x);mx,my=sum(x)/n,sum(y)/n;u=sum((p-mx)**2 for p in x);v=sum((q-my)**2 for q in y);return None if not u or not v else round(sum((p-mx)*(q-my) for p,q in zip(x,y))/(u*v)**.5,2)
def main(minutes):
    u=json.load(open(S+"unsent-by-path.json",encoding="utf8"));n=collections.Counter();hot=collections.Counter();size=collections.Counter();now=time.time()
    for p,rows in u["paths"].items():
        for r in rows:
            m=r["machine"]
            if m not in MACS:continue
            n[m]+=1
            try:s=os.stat(B+r["sha256"][:2]+"/"+r["sha256"])
            except OSError:continue
            if now-s.st_mtime<1800:hot[m]+=1;size[m]+=s.st_size
    seen=collections.defaultdict(dict);end=time.time()+60*minutes
    while True:
        for m in MACS:
            try:c=json.load(open(R+m+"/activity.json",encoding="utf8"));st=c.get("stages") or {};seen[m][c.get("turnMs")]=st.get("publish",0)/1000
            except(OSError,ValueError):pass
        if time.time()>end:break
        time.sleep(10)
    mid={m:sorted(v.values())[len(v)//2] for m,v in seen.items()};print("Mac | unsent texts, list of",time.strftime("%H:%M",time.localtime(max(u["copied"].values())/1000)) if u.get("copied") else "?","| renewed in 30 min | their MB | publish s, middle of rounds seen")
    for m in MACS:print(m,n[m],hot[m],round(size[m]/1e6,1),f"{mid.get(m,0):.0f}",f"({len(seen[m])} rounds, {min(seen[m].values()):.0f} to {max(seen[m].values()):.0f})",sep=" | ")
    w=[m for m in MACS if m in mid];print("rank correlation with publish: unsent",together([n[m] for m in w],[mid[m] for m in w]),"| renewed",together([hot[m] for m in w],[mid[m] for m in w]))
if __name__=="__main__":
    if sys.argv[1:]==["test"]:assert together([1,2,3],[2,4,9])==1 and together([1,2,3],[3,2,1])==-1 and together([1,1],[1,2]) is None;print("all good")
    else:main(float(sys.argv[1]) if len(sys.argv)>1 else 3)
