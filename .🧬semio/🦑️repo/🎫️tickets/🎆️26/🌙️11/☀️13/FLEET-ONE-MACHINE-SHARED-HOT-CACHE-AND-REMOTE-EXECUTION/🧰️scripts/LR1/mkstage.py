import hashlib,json,os,shutil,sys
ROOT="/Users/ueli/Documents/semio"
def begin(stage,sid,lane,title):
    if os.path.exists(stage):shutil.rmtree(stage)
    os.makedirs(stage+"/tree");os.makedirs(stage+"/base")
    return {"version":1,"id":sid,"lane":lane,"title":title,"bases":{},"deletes":[]}
def take(stage,meta,rel):
    live=os.path.join(ROOT,rel)
    if rel in meta["bases"]:return os.path.join(stage,"tree",rel)
    data=open(live,"rb").read();h=hashlib.sha256(data).hexdigest()
    open(os.path.join(stage,"base",h),"wb").write(data)
    meta["bases"][rel]=h
    dst=os.path.join(stage,"tree",rel);os.makedirs(os.path.dirname(dst),exist_ok=True);open(dst,"wb").write(data)
    return dst
def edit(stage,meta,rel,old,new,count=1):
    dst=take(stage,meta,rel);s=open(dst,encoding="utf8").read()
    assert s.count(old)==count,(rel,old,s.count(old))
    open(dst,"w",encoding="utf8").write(s.replace(old,new))
def jedit(stage,meta,rel,fn):
    dst=take(stage,meta,rel);d=json.load(open(dst,encoding="utf8"));fn(d)
    open(dst,"w",encoding="utf8").write(json.dumps(d,ensure_ascii=False,indent=2)+"\n")
def newfile(stage,meta,rel,text):
    dst=os.path.join(stage,"tree",rel);os.makedirs(os.path.dirname(dst),exist_ok=True);open(dst,"w",encoding="utf8").write(text);meta["bases"][rel]=None
def finish(stage,meta):
    open(stage+"/stage.json","w",encoding="utf8").write(json.dumps(meta,ensure_ascii=False,indent=2))
def takefrom(stage,meta,rel,other):
    data=open(os.path.join(other,"tree",rel),"rb").read();h=hashlib.sha256(data).hexdigest()
    open(os.path.join(stage,"base",h),"wb").write(data)
    meta["bases"][rel]=h
    dst=os.path.join(stage,"tree",rel);os.makedirs(os.path.dirname(dst),exist_ok=True);open(dst,"wb").write(data)
def taketip(stage,meta,rel,tipdir):
    data=open(os.path.join(tipdir,rel),"rb").read();h=hashlib.sha256(data).hexdigest()
    open(os.path.join(stage,"base",h),"wb").write(data)
    meta["bases"][rel]=h
    dst=os.path.join(stage,"tree",rel);os.makedirs(os.path.dirname(dst),exist_ok=True);open(dst,"wb").write(data)
