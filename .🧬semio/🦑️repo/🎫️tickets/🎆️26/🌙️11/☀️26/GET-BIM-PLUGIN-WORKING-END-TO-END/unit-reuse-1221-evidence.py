import collections,datetime,glob,json,os

STORES={"volume":"/Users/ueli/.l/3f08/x/p-16c1dec9/m/u","repository":"/Users/ueli/Documents/semio/.cache/b/r/m/u"}

def rows(path):
    for line in open(path):
        try: yield json.loads(line)
        except ValueError: pass

def clock(at): return datetime.datetime.fromtimestamp(at/1000).strftime("%m-%d %H:%M")

for name,root in STORES.items():
    events=sorted((r for f in glob.glob(root+"/x/*.jsonl") for r in rows(f) if "lane" in r and "atMs" in r),key=lambda r:r["atMs"])
    print("==",name,"entries now",len(glob.glob(root+"/e/*/*")))
    lanes=collections.defaultdict(list)
    for r in events: lanes[r["lane"]].append(r)
    for lane,own in lanes.items():
        misses=[r for r in own if r.get("kind")=="miss" and r.get("key")]
        published=[r for r in own if r.get("kind")=="publish"]
        if not misses or misses[-1]["atMs"]<1797875000000: continue
        earlier={r["key"] for r in events if r.get("kind")=="publish" and r["atMs"]<misses[0]["atMs"]}
        present=sum(os.path.isdir(f"{root}/e/{r['key'][:2]}/{r['key']}") for r in published)
        print(lane,clock(misses[0]["atMs"]),clock(own[-1]["atMs"]),"hit",sum(r.get("kind")=="hit" for r in own),"miss",len(misses),"of which stored before",sum(r["key"] in earlier for r in misses),"published",len(published),"still present",present)
    evictions=[r for r in rows(root+"/y/evictions.jsonl")] if os.path.exists(root+"/y/evictions.jsonl") else []
    day=[r for r in evictions if r.get("reason")=="capacity" and clock(r["atMs"]).startswith("12-21")]
    print("capacity evictions on 12-21:",len(day),"GiB",round(sum(int(r.get("capacityBytes",0)) for r in day)/2**30,1))
    pairs=collections.Counter()
    for entry in glob.glob(root+"/e/*/*"):
        variants=[json.load(open(f)) for f in glob.glob(entry+"/*.json")]
        for index,first in enumerate(variants):
            for second in variants[index+1:]:
                left={o["name"]:o["sha256"] for o in first["outputs"] if o["name"].endswith((".rlib",".rmeta"))}
                right={o["name"]:o["sha256"] for o in second["outputs"]}
                if left: pairs[("+".join(sorted("measured" if v.get("provenance") else "unmeasured" for v in (first,second))),"differ" if any(right.get(k)!=v for k,v in left.items()) else "equal")]+=1
    print("output pairs under one key:",dict(pairs))
