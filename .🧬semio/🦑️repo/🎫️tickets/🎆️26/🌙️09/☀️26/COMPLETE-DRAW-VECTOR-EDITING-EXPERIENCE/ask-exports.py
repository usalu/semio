"""🔭️ Reads, without writing anything, each target of a missing named export from peers and says which of them export the name."""
import json,subprocess,os,base64,hashlib,re
from concurrent.futures import ThreadPoolExecutor
T=os.path.dirname(os.path.abspath(__file__))
found=json.load(open(T+"/🗑️generated/imports.json"))["unexported"]
paths=sorted({u["target"] for u in found})
env=dict(os.environ,SEMIO_LANGUAGE="en")
def read(o):
    rows,todo={},paths
    while todo:
        p=subprocess.run(["repo","fleet","mesh","call",o,"read","--input="+json.dumps({"paths":todo[:20]},ensure_ascii=False),"--json"],capture_output=True,text=True,env=env,timeout=240)
        try: r=json.JSONDecoder().raw_decode(p.stdout[p.stdout.index("{"):])[0]["result"]
        except Exception: return o,None
        got=[row for row in r["rows"] if "base64" in row]
        rows.update({row["path"]:base64.b64decode(row["base64"]) for row in got})
        todo=r.get("rest",[])+todo[20:]
        if not got and r.get("rest"): break
    return o,rows
ORIGINS="g1-server g1-m01 g1-m02 g1-m03 g1-m04 g1-m05 g1-m07 g1-m08 g1-m11 g1-m13 g1-m14 g1-m15 g1-m16 g1-m17 g1-m18 g1-m20 g1-m21 g1-m22".split()
with ThreadPoolExecutor(3) as pool: peers=dict(pool.map(read,ORIGINS))
print("unanswered",[o for o,r in peers.items() if r is None])
for path in paths:
    local=hashlib.sha256(open(path,"rb").read()).hexdigest()
    variants={}
    for o,rows in peers.items():
        if rows and path in rows:
            h=hashlib.sha256(rows[path]).hexdigest()
            if h!=local: variants.setdefault(h,[]).append(o)
    print("\nTARGET",path,"| same as here:",sum(1 for r in peers.values() if r and path in r and hashlib.sha256(r[path]).hexdigest()==local))
    for h,origins in variants.items():
        text=peers[origins[0]][path].decode()
        print("  variant",h[:10],origins,"mentions",sorted({u["name"] for u in found if u["target"]==path and re.search(r"\b"+u["name"]+r"\b",text)}))
