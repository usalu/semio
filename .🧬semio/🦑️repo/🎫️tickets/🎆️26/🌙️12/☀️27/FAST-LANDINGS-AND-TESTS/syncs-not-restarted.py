#!/usr/bin/env python3
"""💓️ syncs-not-restarted.py note | watch [minutes]: `note` writes down since when the sync of each running Mac runs (`startedMs` in the store's activity.json), `watch` compares it every 20 s and says at once which one has started anew, and whether a Mac has come back receiving only (`publishGround` in attest.json). For landings below `🔁️replica/` (change-sets, 1 January 2027, 07:18). Reads the store only."""
import json,os,sys,time
R="/Users/Shared/semio-store/v1/origins/";H=os.path.dirname(os.path.abspath(__file__))+"/syncs-since.json";ALL=["g1-server"]+["g1-m%02d"%n for n in(1,7,10,14,15,16,18,21)]
def field(m,f,k):
    """🔎️ One field of one record, or None."""
    try:return json.load(open(f"{R}{m}/{f}",encoding="utf8")).get(k)
    except(OSError,ValueError):return None
def now():return {m:[field(m,"activity.json","startedMs"),field(m,"attest.json","publishGround")] for m in ALL}
def changes(old,new):
    """🚨️ What is worth a line: another start, or a ground that was good and is not any more. A record that cannot be read is no change."""
    return [f"{m} STARTED ANEW" for m in new if None not in(new[m][0],old.get(m,[None])[0]) and new[m][0]!=old[m][0]]+[f"{m} RECEIVES ONLY: {new[m][1]}" for m in new if old.get(m,[0,None])[1]=="ok" and new[m][1] not in("ok",None)]
if __name__=="__main__":
    w=sys.argv[1:] or [""]
    if w[0]=="test":
        o={"a":[1,"ok"],"b":[2,"ok"]};assert changes(o,o)==[] and changes(o,{"a":[9,"ok"],"b":[None,None]})==["a STARTED ANEW"] and changes(o,{"b":[2,"unsealed"]})==["b RECEIVES ONLY: unsealed"];print("all good")
    elif w[0]=="note":
        n=now();json.dump(n,open(H,"w"));[print(m,time.strftime("%d %b %H:%M",time.localtime(s/1000)) if s else "no start named",g) for m,(s,g) in n.items()]
    elif w[0]=="watch":
        o=json.load(open(H));told=set();end=time.time()+60*float(w[1] if len(w)>1 else 12)
        while time.time()<end:
            for c in changes(o,now()):
                if c not in told:told.add(c);print(time.strftime("%T"),c,flush=True)
            time.sleep(20)
        print(time.strftime("%T"),"watch over:",", ".join(sorted(told)) or "no sync started anew, none receives only now that did not before")
    else:print(__doc__)
