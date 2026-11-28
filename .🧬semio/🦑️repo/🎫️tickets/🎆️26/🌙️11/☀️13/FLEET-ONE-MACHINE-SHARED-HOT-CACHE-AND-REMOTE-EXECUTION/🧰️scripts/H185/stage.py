import hashlib,json,os,shutil,sys
ROOT="/Users/ueli/Documents/semio/"
STAGE="/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H185/stage/"
def sha(p): return hashlib.sha256(open(p,"rb").read()).hexdigest()
def load(): return json.load(open(STAGE+"stage.json"))
def save(j): open(STAGE+"stage.json","w").write(json.dumps(j,indent=1,ensure_ascii=False)+"\n")
def checkout(rel):
    j=load();dst=STAGE+"tree/"+rel
    if os.path.exists(dst): print("already",rel);return
    os.makedirs(os.path.dirname(dst),exist_ok=True)
    src=ROOT+rel
    if os.path.exists(src): shutil.copy(src,dst);j["bases"][rel]=sha(src)
    else: j["bases"][rel]=None
    save(j);print("staged",rel)
if __name__=="__main__":
    for r in sys.argv[1:]: checkout(r)
