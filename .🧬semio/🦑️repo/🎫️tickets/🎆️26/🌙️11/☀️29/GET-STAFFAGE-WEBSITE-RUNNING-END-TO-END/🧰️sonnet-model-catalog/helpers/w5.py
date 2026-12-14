import time,sys,json,os
td=open("/tmp/td.txt").read().strip()
R=f"/Users/ueli/Documents/semio/{td}"; G=R+"/🗑️generated/sonnet-model-catalog"
end=time.time()+float(sys.argv[1])
def rd(n):
    try: return open(G+"/"+n).read()
    except: return ""
n0=len(rd("lanes.log").splitlines())+len(rd("facts.jsonl").splitlines())
while time.time()<end:
    if len(rd("lanes.log").splitlines())+len(rd("facts.jsonl").splitlines())>n0: break
    time.sleep(3)
print("LANES:",rd("lanes.log").strip()[-600:])
for l in rd("facts.jsonl").splitlines(): 
    r=json.loads(l)
    print({k:r[k] for k in r if k!="files"} if "files" in r else r)
for l in open(R+"/📒️model-catalog-ledger.jsonl"):
    r=json.loads(l)
    if r["verdict"]!="green": print("LEDGER",r["unit"],r["verdict"],r["seconds"],(r.get("message") or "")[:200])
