"""H162 stage helper. begin <stage> <rel> [from-stage-tree]: copies the live file (or a prior stage's file) into SP/H162/<stage>/tree and records its base hash; finish <stage> <title>: writes stage.json."""
import os,sys,hashlib,json
R="/Users/ueli/Documents/semio"
SP="/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H162"
def begin(stage,rel,src=None):
    d=f"{SP}/{stage}";t=f"{d}/tree/{rel}";os.makedirs(os.path.dirname(t),exist_ok=True);os.makedirs(d+"/base",exist_ok=True)
    live=open(f"{R}/{rel}","rb").read();h=hashlib.sha256(live).hexdigest();open(f"{d}/base/{h}","wb").write(live)
    b=open(src,"rb").read() if src else live
    if not os.path.exists(t): open(t,"wb").write(b)
    p=f"{d}/bases.json";bs=json.load(open(p)) if os.path.exists(p) else {}
    bs.setdefault(rel,h);json.dump(bs,open(p,"w"),ensure_ascii=False);return t
def finish(stage,title):
    d=f"{SP}/{stage}";bs=json.load(open(f"{d}/bases.json"))
    json.dump({"version":1,"id":stage,"lane":"H162","title":title,"bases":bs,"deletes":[]},open(f"{d}/stage.json","w"),ensure_ascii=False,indent=1)
if __name__=="__main__":
    a=sys.argv
    if a[1]=="begin":print(begin(a[2],a[3],a[4] if len(a)>4 else None))
    else:finish(a[2],a[3])
