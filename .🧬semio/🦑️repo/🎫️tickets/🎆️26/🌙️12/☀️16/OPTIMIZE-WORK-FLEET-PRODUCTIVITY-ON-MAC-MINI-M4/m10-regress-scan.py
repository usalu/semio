import json,glob,re,os,hashlib,datetime,sys
R="/Users/ueli/Documents/semio/";B="/Users/Shared/semio-store/v1/blobs/";here=os.path.dirname(os.path.abspath(__file__))
since=int(datetime.datetime(2026,12,17,11,0).timestamp()*1000)
pat=re.compile(r'"path":"((?:[^"\\]|\\.)*)"');hist={}
for f in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
    o=f.split("/")[-3]
    for line in open(f,encoding="utf-8",errors="replace"):
        m=pat.search(line)
        if not m: continue
        try:e=json.loads(line)
        except: continue
        if e.get("operation") not in("put","delete","link"): continue
        hist.setdefault(e["path"],[]).append((int(e["hlc"].split("-")[0]),e["hlc"],o,e.get("operation"),e.get("sha256"),e.get("base")))
HOLDERS={"g1-m07","g1-m11","g1-m03"}
res=[]
for p,h in hist.items():
    if p.endswith(".lock") or p.endswith("Cargo.lock") or p.startswith(".git/") or p.startswith(".cache/"): continue
    h.sort();last=h[-1]
    if last[3]!="put" or last[0]<since or not last[5] or last[5]==last[4]: continue
    cur,base=last[4],last[5]
    bi=[i for i,x in enumerate(h[:-1]) if x[3]=="put" and x[4]==base]
    if not bi: continue
    bi=bi[-1]
    if h[bi][2]==last[2] or not any(x[3]=="put" and x[4]==cur and (x[2]==last[2] or last[2] in HOLDERS) for x in h[:bi]): continue
    if h[bi][0]<since-3600000: continue
    if not os.path.exists(B+base[:2]+"/"+base): continue
    res.append(dict(path=p,m10=base,cur=cur,m10by=h[bi][2],m10at=h[bi][0],headby=last[2],headat=last[0]))
json.dump(res,open(here+"/🗑️generated/regress.json","w"))
import collections
print(len(hist),len(res),collections.Counter((x["m10by"],x["headby"]) for x in res).most_common(8))
