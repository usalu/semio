"""The state of every worker from its own records in the store: serves or not, on which version since when and whether the rebuild fails, how old the last hub entry it has read is, waiting changes, readiness. Reads only the store. Prints JSON lines."""
import glob,json,os,re,time
S="/Users/Shared/semio-store/v1/origins/";now=time.time();seg={}
for f in glob.glob(S+"g1-server/segments/*.jsonl"):
    if "/._" not in f: seg[int(re.search(r"(\d+)\.jsonl",f)[1])]=f
def unread(cursor):
    n,b=cursor["segment"],cursor["bytes"]
    for k in sorted(x for x in seg if x>=n):
        with open(seg[k],"rb") as h:
            if k==n: h.seek(b)
            l=h.readline()
            if l.strip():
                try: return int(json.loads(l)["hlc"].split("-")[0])/1000
                except Exception: return None
    return now
for i in range(1,23):
    o=f"g1-m{i:02}";r={"worker":o}
    g=lambda n:json.load(open(S+o+"/"+n)) if os.path.exists(S+o+"/"+n) else None
    try: h=g("host.json");r["seenMinutes"]=round((now-h["atMs"]/1000)/60)
    except Exception: r["seenMinutes"]=None
    try: v=g("serving.json");w=v["verdict"];r.update(serves=w["serves"],reason=w["reason"],recordMinutes=round((now-v["updatedMs"]/1000)/60),behindSeconds=int(m[1]) if(m:=re.search(r"behind for (\d+) s",w["en"])) else None,failing=bool(re.search(r"behind for \d+ s \(",w["en"])) or w["reason"]=="promotion-failed",detail=(w["en"].split(" s (")[-1] if " s (" in w["en"] else w["detail"])[:260])
    except Exception: pass
    try: r["unreadHubMinutes"]=round((now-unread(g("heads.json")["cursors"]["g1-server"]))/60)
    except Exception: r["unreadHubMinutes"]=None
    try: r["waiting"]=g("attest.json")["queue"]["incoming"]
    except Exception: r["waiting"]=None
    try: y=g("ready.json");r["ready"]=y.get("state");r["stage"]=y.get("stage")
    except Exception: pass
    print(json.dumps(r,ensure_ascii=True))
