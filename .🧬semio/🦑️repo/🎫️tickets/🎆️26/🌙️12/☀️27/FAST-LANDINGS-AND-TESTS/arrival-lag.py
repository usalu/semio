#!/usr/bin/env python3
"""🐌️ arrival-lag.py note <hours> | show: how far behind the running Macs are with what has been sent. Every two minutes (five until 11:30) one line for each Mac into arrival-lag.tsv: time, Mac, files that wait to be laid, seconds of the sync's last whole round, its longest stage and the seconds of that, age of the Mac's own record, seconds of the step publish, files of this Mac that live names and lacks (left-behind-now.json). The whole of each Mac's two records that bears on it (done, total, every stage, absorb, latency, what waits by name) goes into arrival-lag.jsonl, so that one sees whether the same files go round and round (change-sets, 11:22). Reads the store only. Begun because files landed at 10:17 reached g1-m15 at 10:33 and g1-m10 at 10:45 while g1-m14 had them in twelve seconds (1 January 2027, 11:17).
@see store-hours.py"""
import json,os,sys,time
T=os.path.dirname(os.path.abspath(__file__));KEPT=os.path.expanduser("~/.local/share/semio/fast-landings");R="/Users/Shared/semio-store/v1/origins/";MACS=["g1-m%02d"%n for n in(1,7,10,14,15,16,18,21)];F=T+"/🗑️generated/arrival-lag.tsv"
def row(a,c,now):
    """📏️ One Mac's figures from its two records."""
    s=c.get("stages") or {};k=max(s,key=s.get) if s else "-";return [(a.get("queue") or {}).get("checkout"),round((c.get("turnMs") or 0)/1000),k,round(s.get(k,0)/1000),round(now-a["wallMs"]/1000),round(s.get("publish",0)/1000)]
def missing():
    try:return [r["sender"] for r in json.load(open(KEPT+"/left-behind-now.json",encoding="utf8"))["files"].values()]
    except(OSError,ValueError,KeyError):return None
def whole(m):
    """🧾️ What the two records say of the sync's rounds, unshortened but for the names, of which the first 300 are kept."""
    a,c=(json.load(open(R+m+"/"+f,encoding="utf8")) for f in("attest.json","activity.json"));q=a.get("queue") or {}
    return {"at":int(time.time()),"mac":m,"recordMs":a.get("wallMs"),"activityMs":c.get("wallMs"),**{k:c.get(k) for k in("stage","done","total","sinceMs","turnMs","stages","absorb")},"latency":a.get("latency"),"waiting":{k:v for k,v in q.items() if k!="blobs"},"blobs":(q.get("blobs") or [])[:300]}
def look():
    out=[];gone=missing()
    for m in MACS:
        try:out.append([m,*row(json.load(open(R+m+"/attest.json",encoding="utf8")),json.load(open(R+m+"/activity.json",encoding="utf8")),time.time()),"?" if gone is None else gone.count(m)])
        except(OSError,ValueError,KeyError):out.append([m,"no record"])
    return out
def test():
    assert row({"queue":{"checkout":3},"wallMs":9000},{"turnMs":99080,"stages":{"publish":98000,"git":5}},12)==[3,99,"publish",98,3,98] and row({"wallMs":12000},{},12)==[None,0,"-",0,0,0];print("all good")
def main(a):
    if a==["show"]:
        for r in look():print(*r,sep="\t")
        return
    end=time.time()+3600*float(a[1])
    while time.time()<end:
        with open(F,"a",encoding="utf8") as o:
            for r in look():o.write("\t".join(map(str,[time.strftime("%Y-%m-%d %H:%M"),*r]))+"\n")
        with open(T+"/🗑️generated/arrival-lag.jsonl","a",encoding="utf8") as o:
            for m in MACS:
                try:o.write(json.dumps(whole(m),ensure_ascii=False)+"\n")
                except(OSError,ValueError):pass
        time.sleep(120)
if __name__=="__main__":test() if sys.argv[1:]==["test"] else main(sys.argv[1:]) if sys.argv[1:]==["show"] or len(sys.argv)==3 and sys.argv[1]=="note" else print(__doc__)
