import json,hashlib,os,shutil,sys
ROOT="/Users/ueli/Documents/semio"
SP="/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H220"
def side(stage): return os.path.join(SP,stage+".bases.json")
def load(stage):
    p=side(stage); return json.load(open(p)) if os.path.exists(p) else {}
def take(stage,rels,parent=None):
    bases=load(stage); d=os.path.join(SP,stage)
    for rel in rels:
        if rel in bases: continue
        live=os.path.join(ROOT,rel); dst=os.path.join(d,"tree",rel)
        if parent and os.path.exists(os.path.join(SP,parent,"tree",rel)): live=os.path.join(SP,parent,"tree",rel)
        if os.path.exists(live):
            data=open(live,"rb").read(); h=hashlib.sha256(data).hexdigest()
            os.makedirs(os.path.join(d,"base"),exist_ok=True)
            open(os.path.join(d,"base",h),"wb").write(data)
            os.makedirs(os.path.dirname(dst),exist_ok=True)
            if not os.path.exists(dst): shutil.copyfile(live,dst)
            bases[rel]=h
        else:
            bases[rel]=None
            os.makedirs(os.path.dirname(dst),exist_ok=True)
    os.makedirs(SP,exist_ok=True); json.dump(bases,open(side(stage),"w"))
def seal(stage,title,after):
    bases=load(stage)
    for dp,_,fs in os.walk(os.path.join(SP,stage,"tree")):
        for f in fs:
            rel=os.path.relpath(os.path.join(dp,f),os.path.join(SP,stage,"tree"))
            if rel not in bases: bases[rel]=None
    doc={"version":1,"id":stage,"lane":"H220","title":title,"bases":bases,"deletes":[]}
    if after: doc["after"]=after
    json.dump(doc,open(os.path.join(SP,stage,"stage.json"),"w"),ensure_ascii=False,indent=1)
    for rel,h in bases.items():
        assert os.path.exists(os.path.join(SP,stage,"tree",rel)),rel
    print(stage,len(bases),"bases","title",len(title))
def rebase(child,parent):
    bases=load(child)
    for rel in list(bases):
        src=os.path.join(SP,parent,"tree",rel)
        if os.path.exists(src):
            data=open(src,"rb").read();h=hashlib.sha256(data).hexdigest()
            os.makedirs(os.path.join(SP,child,"base"),exist_ok=True)
            open(os.path.join(SP,child,"base",h),"wb").write(data)
            bases[rel]=h
    json.dump(bases,open(side(child),"w"))
def refresh(stage,parent=None):
    import subprocess
    bases=load(stage);d=os.path.join(SP,stage);conflicts=[]
    for rel,h in list(bases.items()):
        if h is None: continue
        src=os.path.join(SP,parent,"tree",rel) if parent and os.path.exists(os.path.join(SP,parent,"tree",rel)) else os.path.join(ROOT,rel)
        data=open(src,"rb").read();new=hashlib.sha256(data).hexdigest()
        if new==h: continue
        mine=os.path.join(d,"tree",rel)
        if "help" in rel and rel.endswith(".json") and "fixtures" in rel:
            shutil.copyfile(src,mine)
        else:
            old=os.path.join(d,"base",h)
            r=subprocess.run(["git","merge-file","-p",mine,old,src],capture_output=True)
            if r.returncode>0: conflicts.append(rel)
            open(mine,"wb").write(r.stdout)
        open(os.path.join(d,"base",new),"wb").write(data);bases[rel]=new
    json.dump(bases,open(side(stage),"w"));print("conflicts",conflicts)
if __name__=="__main__":
    c=sys.argv[1]
    if c=="take": take(sys.argv[2],sys.argv[3:])
    elif c=="refresh": refresh(sys.argv[2],sys.argv[3] if len(sys.argv)>3 else None)
    elif c=="rebase": rebase(sys.argv[2],sys.argv[3])
    elif c=="takefrom": take(sys.argv[2],sys.argv[4:],sys.argv[3])
    elif c=="seal": seal(sys.argv[2],sys.argv[3],sys.argv[4:])
