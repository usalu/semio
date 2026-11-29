import hashlib,json,os,shutil,sys
SP="/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H253/stage"
ROOT="/Users/ueli/Documents/semio"
def sha(p):return hashlib.sha256(open(p,"rb").read()).hexdigest()
def seed(rel):
    dst=os.path.join(SP,"tree",rel)
    if os.path.exists(dst):return dst
    live=os.path.join(ROOT,rel)
    os.makedirs(os.path.dirname(dst),exist_ok=True)
    shutil.copyfile(live,dst)
    return dst
def finish(title):
    bases={}
    tree=os.path.join(SP,"tree")
    os.makedirs(os.path.join(SP,"base"),exist_ok=True)
    for d,_,fs in os.walk(tree):
        for f in fs:
            rel=os.path.relpath(os.path.join(d,f),tree)
            live=os.path.join(ROOT,rel)
            if os.path.exists(live):
                h=sha(live)
                bases[rel]=h
                shutil.copyfile(live,os.path.join(SP,"base",h))
    json.dump({"version":1,"id":"stage-H253","lane":"H253","title":title,"bases":dict(sorted(bases.items())),"deletes":[]},open(os.path.join(SP,"stage.json"),"w"),ensure_ascii=False,indent=1)
if __name__=="__main__":
    if sys.argv[1]=="seed":print(seed(sys.argv[2]))
    else:finish(sys.argv[2])
