import sys,time,json,glob
td=open("/tmp/td.txt").read().strip()
G=f"/Users/ueli/Documents/semio/{td}/🗑️generated/sonnet-model-catalog"
want=int(sys.argv[1]); end=time.time()+float(sys.argv[2])
def done():
    try: return sum(1 for l in open(G+"/shards.jsonl") if '"route"' in l)
    except: return 0
while done()<want and time.time()<end: time.sleep(5)
print("shards done",done())
for l in open(G+"/shards.jsonl"): print(l.strip()[:200])
for l in open(f"/Users/ueli/Documents/semio/{td}/📒️model-catalog-ledger.jsonl"):
    r=json.loads(l); print(r["unit"],r["verdict"],r["seconds"],r.get("rssMB"),r.get("route"),(r.get("message") or "")[:140])
