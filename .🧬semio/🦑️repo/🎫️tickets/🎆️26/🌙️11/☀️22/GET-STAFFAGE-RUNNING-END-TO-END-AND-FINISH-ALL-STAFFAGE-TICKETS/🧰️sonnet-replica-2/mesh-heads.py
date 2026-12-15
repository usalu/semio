import json,sys,mmap,glob,urllib.parse,re
store="/Volumes/semio-store/v1"
snap=sorted(glob.glob(store+"/snapshots/g1-server/*.json"))[-1]
paths=json.load(open(sys.argv[1]))
out={}
f=open(snap,'rb'); mm=mmap.mmap(f.fileno(),0,access=mmap.ACCESS_READ)
for p in paths:
    for name in (p,urllib.parse.quote(p,safe="/-_.~")):
        key=('"'+name+'":{').encode(); i=mm.find(key)
        if i>=0: break
    if i<0: out[p]={"snapshot":None}; continue
    j=mm.find(b"}",i); out[p]={"snapshot":json.loads(mm[i+len(key)-1:j+1])}
ev={p:[] for p in paths}; pset=set(paths)
for sf in glob.glob(store+"/origins/*/segments/*.jsonl"):
    for l in open(sf,errors="replace"):
        if '"operation"' not in l: continue
        try:d=json.loads(l)
        except: continue
        if d.get("path") in pset: ev[d["path"]].append({k:d.get(k) for k in("hlc","operation","sha256","bytes","base")}|{"seg":sf.split("/")[-3]})
for p in paths: out[p]["events"]=sorted(ev[p],key=lambda e:int(e["hlc"].split("-")[0]))
json.dump(out,open(sys.argv[2],"w"),ensure_ascii=False)
print(len(out),snap)
