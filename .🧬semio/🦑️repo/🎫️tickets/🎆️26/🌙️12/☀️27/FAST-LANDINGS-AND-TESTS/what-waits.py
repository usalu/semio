#!/usr/bin/env python3
"""📬️ what-waits.py [Mac...] | note <hours>: what lies in the queue of a Mac that is behind: the contents its own record names (at most 256 by the sync's own cut), each with its newest sending: sender, folder, and how long ago. To see whether it is our landings, one person's wave, or just slowness. Says also how much was sent at all in the last three hours, by quarter hours. `note` writes one line an hour into 🗑️generated/hub-share.tsv: files and MB sent by all, by the hub, by the hub from ticket folders, and the five files it sent most often. Reads the store only.
@see arrival-lag.py"""
import collections,glob,json,os,sys,time
O="/Users/Shared/semio-store/v1/origins/"
def folder(p):
    a=p.split("/");return "/".join(a[:3]) if a[0]!=".🧬semio" else ("ticket files" if "🎫️tickets" in p else "/".join(a[1:3]))
def main(macs):
    now=time.time();want={};q={}
    for m in macs:a=json.load(open(O+m+"/attest.json",encoding="utf8"));q[m]=a.get("queue") or {};want[m]=set(q[m].get("blobs") or [])
    al=set().union(*want.values());last={};rate=collections.Counter();mb=collections.Counter();who=collections.Counter()
    for f in glob.glob(O+"*/segments/*.jsonl"):
        if "/._" in f or os.path.getmtime(f)<now-86400*3:continue
        o=f.split("/origins/")[1].split("/")[0]
        for l in open(f,encoding="utf8",errors="replace"):
            try:e=json.loads(l)
            except ValueError:continue
            t=int(str(e.get("hlc","0")).split("-")[0])/1000
            if now-t<10800 and "path" in e:k=int(t//900);rate[k]+=1;mb[k]+=e.get("bytes") or 0;who[(k,o)]+=1
            h=e.get("sha256")
            if h in al and t>last.get(h,(0,))[0]:last[h]=(t,o,e["path"])
    for m in macs:
        r=[last[h] for h in want[m] if h in last];print(f"\n{m}: waiting {q[m].get('checkout')}, named {len(want[m])}, found {len(r)}")
        if not r:continue
        ages=sorted((now-x[0])/60 for x in r);print("  sent, minutes ago: youngest",round(ages[0]),"middle",round(ages[len(ages)//2]),"oldest",round(ages[-1]))
        print("  by sender:",dict(collections.Counter(x[1] for x in r).most_common(6)));print("  by folder:",dict(collections.Counter(folder(x[2]) for x in r).most_common(7)))
        h=[x for x in r if x[1]=="g1-server"];print("  of the hub's:",dict(collections.Counter(folder(x[2]) for x in h).most_common(5)),"| locks:",sum(x[2].endswith("Cargo.lock") for x in r))
    print("\nsent by all, by quarter hour: time, files, MB, the three that sent most")
    for k in sorted(rate):print(" ",time.strftime("%H:%M",time.localtime(k*900)),rate[k],round(mb[k]/1e6),[(o,c) for (j,o),c in who.most_common() if j==k][:3])
def hour(now):
    """🏢️ The hub's share of what was sent in the last hour."""
    n=collections.Counter();b=collections.Counter();often=collections.Counter()
    for f in glob.glob(O+"*/segments/*.jsonl"):
        if "/._" in f or os.path.getmtime(f)<now-3600:continue
        hub="/g1-server/" in f
        for l in open(f,encoding="utf8",errors="replace"):
            try:e=json.loads(l)
            except ValueError:continue
            if "path" not in e or not 0<=now-int(str(e.get("hlc","0")).split("-")[0])/1000<3600:continue
            s=e.get("bytes") or 0;n["all"]+=1;b["all"]+=s
            if hub:
                n["hub"]+=1;b["hub"]+=s;often[e["path"].split("/")[-1]]+=1
                if folder(e["path"])=="ticket files":n["tickets"]+=1;b["tickets"]+=s
    return [time.strftime("%Y-%m-%d %H:%M",time.localtime(now))]+[x for k in("all","hub","tickets") for x in(n[k],round(b[k]/1e6,1))]+[" ".join(f"{k}:{v}" for k,v in often.most_common(5))]
def note(hours):
    end=time.time()+3600*hours
    while time.time()<end:
        with open(os.path.dirname(os.path.abspath(__file__))+"/🗑️generated/hub-share.tsv","a",encoding="utf8") as o:o.write("\t".join(map(str,hour(time.time())))+"\n")
        time.sleep(3600)
if __name__=="__main__":
    if sys.argv[1:]==["test"]:assert folder(".🧬semio/🦑️repo/🎫️tickets/x/y")=="ticket files" and folder("a/b/c/d")=="a/b/c";print("all good")
    elif sys.argv[1:2]==["note"]:note(float(sys.argv[2]))
    else:main(sys.argv[1:] or ["g1-m01","g1-m07","g1-m10","g1-m15","g1-m21"])
