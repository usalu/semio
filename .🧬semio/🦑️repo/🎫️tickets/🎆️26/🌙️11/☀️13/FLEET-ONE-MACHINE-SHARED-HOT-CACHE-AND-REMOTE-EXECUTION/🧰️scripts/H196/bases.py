"""🔎 H196: compares every base of the stages to the live file; prints stale ones. usage: bases.py <stage-dir>..."""
import hashlib,json,os,sys
ROOT="/Users/ueli/Documents/semio"
for s in sys.argv[1:]:
    j=json.load(open(os.path.join(s,"stage.json")))
    for rel,sha in j["bases"].items():
        p=os.path.join(ROOT,rel);now=hashlib.sha256(open(p,"rb").read()).hexdigest() if os.path.isfile(p) else "MISSING"
        print(("ok    " if now==sha else "STALE ")+s.split("/")[-2]+"/"+s.split("/")[-1]+" "+rel[-90:])
    for rel in j["deletes"]:
        print("delete",rel,os.path.isfile(os.path.join(ROOT,rel)))
    for rel in os.listdir(os.path.join(s,"tree")) if False else []: pass
