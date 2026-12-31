"""🔢️ Counts the fleet runs the hub's scheduler logged since a time, by kind, requester and hour, and how many a held class only counted. Reads the log and its older parts only; it says from when the log reaches. Usage: python3 -I count-fleet-runs.py <YYYY-MM-DDTHH:MM local time>"""
import collections,datetime,glob,os,re,sys
L=os.path.expanduser("~/Documents/semio/.cache/f/sidecars/build-scheduler.log");since=datetime.datetime.fromisoformat(sys.argv[1]).astimezone();rows=[];first=None;seen=set()
for f in sorted(glob.glob(L+"*"),reverse=True):
    for l in open(f,errors="replace"):
        t=re.search(r"\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d(?:\.\d+)?Z",l)
        if not t:continue
        at=datetime.datetime.fromisoformat(t[0].replace("Z","+00:00")).astimezone();first=min(first or at,at)
        m=re.search(r"fleet-run.*?: ([a-z-]+), requester (\S+), for ([^;\n\"/]+)",l)
        if m and at>=since and l not in seen:seen.add(l);rows.append((at,m[1],m[2].rstrip(","),"only counted" in l))
print("log reaches back to",first and first.strftime("%d %H:%M"),"| asked since",since.strftime("%d %H:%M"),"| COMPLETE" if first and first<=since else "| THE LOG DOES NOT REACH BACK FAR ENOUGH");print(len(rows),"fleet runs,",sum(r[3] for r in rows),"past a held class")
for name,key in (("kind",lambda r:r[1]),("requester",lambda r:r[2]),("kind and requester",lambda r:r[1]+" "+r[2]),("hour",lambda r:r[0].strftime("%d %H"))):print(name+":",", ".join(f"{k} {v}" for k,v in sorted(collections.Counter(map(key,rows)).items(),key=lambda x:(-x[1],x[0]) if name!="hour" else x[0])) or "-")
