#!/usr/bin/env python3
"""🕳️ hidden-by-copies.py: which landings since 1 January 2027, 22:00 may have gone over an unsent text that `own-texts.py` took for sent, only because a copy of it in a ticket folder stood in a journal (fault mended 2 January 2027, 08:26). Takes every sum that the journals know from ticket files alone, every path a landing replaced, and what is known of unsent texts: the Macs' lists and the secured copies. Reads only; writes the rows to hidden-by-copies.json.
@see own-texts.py"""
import collections,glob,json,os,re,sys,time
S=os.path.expanduser("~/.local/share/semio/");T=os.path.dirname(os.path.abspath(__file__))+"/";SINCE=time.mktime(time.strptime("2027-01-01 22:00","%Y-%m-%d %H:%M"))
def alone(lines):
    """🗂️ The sums that only ticket files carry, each with the first time and the names of the copies."""
    tick={};out=set()
    for l in lines:
        try:e=json.loads(l)
        except ValueError:continue
        x=e.get("sha256")
        if "🎫" in e.get("path",""):
            if x:tick.setdefault(x,[int(e["hlc"].split("-")[0])/1000,set()]);tick[x][1].add(e["path"])
        else:out|={v for v in(x,e.get("base")) if v}
    return {x:v for x,v in tick.items() if x not in out}
def landed():
    """🛬️ Stage to the time and the replaced paths of each landing, by the way-back copies the landing tool keeps."""
    out={}
    for d in glob.glob(S+"*-stage-rollback-2027-01-0[12]"):
        n=os.path.basename(d).split("-rollback-")[0];f=S+n+"/stage.json";t=os.path.getmtime(d)
        if t>=SINCE and os.path.isfile(f):out[n]=[t,[p for p,b in json.load(open(f,encoding="utf8"))["bases"].items() if b]]
    return out
def unsent():
    """🧍️ Every known unsent text: (Mac, path, sum)."""
    got=set()
    for p,rows in json.load(open(S+"unsent-by-path.json",encoding="utf8"))["paths"].items():got|={(r["machine"],p,r["sha256"]) for r in rows}
    for f in glob.glob(S+"own-texts-secured/g1-m*/*.path"):got.add((f.split("/")[-2],open(f,encoding="utf8").read().strip(),os.path.basename(f)[:-5]))
    return got
def main():
    a=alone(l for f in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl") if "/._" not in f for l in open(f,encoding="utf8",errors="replace"));L=landed();u=unsent();where=collections.defaultdict(list)
    for n,(t,ps) in L.items():
        for p in ps:where[p].append((t,n))
    rows=[{"stage":n,"landed":time.strftime("%d.%m %T",time.localtime(t)),"mac":m,"path":p,"sum":x,"copyKnownSince":time.strftime("%d.%m %T",time.localtime(a[x][0])),"copy":sorted(a[x][1])[0]} for m,p,x in u if x in a for t,n in where.get(p,()) if a[x][0]<t]
    json.dump(rows,open(T+"🗑️generated/hidden-by-copies.json","w",encoding="utf8"),ensure_ascii=False,indent=1)
    print("sums known from tickets alone",len(a),"| landings",len(L),"| paths they replaced",len(where),"| unsent texts known",len(u),"| among them only known from a copy",sum(x in a for _,_,x in u),"| ROWS",len(rows))
    for r in sorted(rows,key=lambda r:r["landed"]):print(r["landed"],r["stage"][:44],r["mac"],r["sum"][:12],r["path"][-70:],"| copy",r["copyKnownSince"])
if __name__=="__main__":
    if sys.argv[1:]==["test"]:
        w=lambda p,x,b=None:json.dumps({"hlc":"1000-0-m","path":p,"sha256":x,"base":b},ensure_ascii=False);assert set(alone([w("🎫️tickets/a","1"),w("🎫️tickets/b","2"),w("c.rs","2"),w("🎫️tickets/d","3"),w("e.rs","4","3"),"{broken"]))=={"1"};print("all good")
    else:main()
