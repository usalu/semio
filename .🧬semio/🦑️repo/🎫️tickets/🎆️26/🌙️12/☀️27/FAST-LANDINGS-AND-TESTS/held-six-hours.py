#!/usr/bin/env python3
"""⏳️ held-six-hours.py | watch [hours] | test: which texts the sync holds back now because they were written on an older base (`stale-writer` in .cache/f/held-stale.jsonl, or no reason at all: an older content of its path sent again; both are released by the same clock, 🔁️replica/⚙️engine/🦀️.rs `hold_stale_puts`), over which newer text of live each would fall, and when: six hours after its sending every receiver lays it all the same (`stale_hold_release_verdict`, found 2 January 2027, 10:25; at 08:59:52 and 09:05:55 that had made semio-plugin red). `watch` looks every ten minutes and ends with exit 1 at the first hold it has not named before, so that whoever started it is woken; THE CURE by the same function: live's text sent anew before the hour comes has the later time, and the held one is dropped. The named ones are kept in held-six-hours-named.json. Reads only.
@see ../../☀️31/LIVE-IS-WHOLE/"""
import hashlib,json,os,sys,time
L=os.path.expanduser("~/Documents/semio/");F=L+".cache/f/held-stale.jsonl";K=os.path.expanduser("~/.local/share/semio/fast-landings/held-six-hours-named.json");SIX=21600
sent=lambda e:int(e["hlc"].split("-")[0])/1000
def open_(lines,now,live):
    """🔓️ The newest hold of each path and text whose six hours are not over and whose text does not stand on live."""
    out={}
    for l in lines:
        try:e=json.loads(l)
        except ValueError:continue
        if e.get("reason") in(None,"stale-writer") and now<sent(e)+SIX and live(e["path"])!=e["sha256"]:out[(e["path"],e["sha256"])]=e
    return sorted(out.values(),key=sent)
def tail(n=4<<20):
    with open(F,"rb") as h:h.seek(max(0,os.path.getsize(F)-n));return h.read().decode("utf8","replace").split("\n")
sha=lambda p:hashlib.sha256(open(L+p,"rb").read()).hexdigest() if os.path.isfile(L+p) else None
def row(e):
    x=sha(e["path"]);return f"{e['origin']} sent {time.strftime('%T',time.localtime(sent(e)))} | FALLS OVER LIVE AT {time.strftime('%d.%m %T',time.localtime(sent(e)+SIX))} | held {e['sha256'][:12]} over {e['head'][:12]}, live now {str(x)[:12]}{'' if x==e['head'] else ' (moved on since)'} | {e['path']}"
def test():
    w=lambda p,x,t,r="stale-writer":json.dumps({"path":p,"sha256":x,"hlc":f"{t*1000}-0-m","reason":r,"head":"h"});L_=[w("a","1",1000),w("a","1",1000),w("b","2",1000),w("c","3",1000,"publish-held"),w("f","6",1000,None),"{x",w("d","4",100)]
    got=open_(L_,1000+SIX-1,lambda p:"2" if p=="b" else "0");assert [e["path"] for e in got]==["a","f"] and open_(L_,1000+SIX,lambda p:"0")==[];print("all good")
def main(hours):
    end=time.time()+3600*hours
    while True:
        now=open_(tail(),time.time(),sha)
        try:known=set(json.load(open(K)))
        except(OSError,ValueError):known=set()
        new=[e for e in now if e["sha256"] not in known]
        if new or not hours:
            print(time.strftime("%T"),len(now),"held now,",len(new),"not named before",*map(row,now),sep="\n  ");json.dump(sorted(known|{e["sha256"] for e in now}),open(K,"w"));return 1 if new else 0
        if time.time()>end:print("nothing new in",hours,"hours");return 0
        time.sleep(600)
if __name__=="__main__":
    a=sys.argv[1:];sys.exit(test() if a==["test"] else main(float(a[1]) if len(a)>1 else 10) if a[:1]==["watch"] else main(0))
