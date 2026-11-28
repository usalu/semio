"""H166: stage helper. usage: stage.py <stage-dir> <title> <relpath>... ; copies each live file (if it exists) into base/<sha256> and tree/<rel>, records stage.json bases. Skips files already staged."""
import hashlib,json,os,shutil,sys
ROOT="/Users/ueli/Documents/semio"
st,title,*rels=sys.argv[1:]
os.makedirs(os.path.join(st,"base"),exist_ok=True);os.makedirs(os.path.join(st,"tree"),exist_ok=True)
jp=os.path.join(st,"stage.json")
meta=json.load(open(jp,encoding="utf8")) if os.path.exists(jp) else {"version":1,"id":os.path.basename(st),"lane":"H166","title":title,"bases":{},"deletes":[]}
for rel in rels:
    dest=os.path.join(st,"tree",rel)
    if os.path.exists(dest): continue
    live=os.path.join(ROOT,rel)
    os.makedirs(os.path.dirname(dest),exist_ok=True)
    if os.path.exists(live):
        data=open(live,"rb").read();h=hashlib.sha256(data).hexdigest()
        open(os.path.join(st,"base",h),"wb").write(data);open(dest,"wb").write(data);meta["bases"][rel]=h
json.dump(meta,open(jp,"w",encoding="utf8"),ensure_ascii=False,indent=1)
