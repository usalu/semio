"""Stage tool of H299: seeds a stage file from the newest chain version (ownership > capacity > live), records its base hash and base copy."""
import hashlib,json,os,shutil,sys
SP="/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad"
LIVE="/Users/ueli/Documents/semio/"
STAGE=SP+"/H299/stage-reclaim"
def source(rel):
    for s in("stage-ownership","stage-capacity"):
        p=f"{SP}/H219/{s}/tree/{rel}"
        if os.path.exists(p):return p
    return LIVE+rel
def seed(rel):
    src=source(rel);data=open(src,"rb").read();h=hashlib.sha256(data).hexdigest()
    dst=f"{STAGE}/tree/{rel}"
    if not os.path.exists(dst):
        os.makedirs(os.path.dirname(dst),exist_ok=True);shutil.copyfile(src,dst)
    os.makedirs(STAGE+"/base",exist_ok=True);open(f"{STAGE}/base/{h}","wb").write(data)
    meta=json.load(open(STAGE+"/stage.json")) if os.path.exists(STAGE+"/stage.json") else {"version":1,"id":"stage-reclaim","lane":"H299","title":"Reclaim-first for cache images: detached images count as due, outcomes recorded and shown, fleet collect class image-blocks; after stage-ownership","deletes":[],"after":["stage-capacity","stage-ownership"],"bases":{}}
    meta["bases"][rel]=h;json.dump(meta,open(STAGE+"/stage.json","w"),indent=1,ensure_ascii=False)
    print(("chain " if src!=LIVE+rel else "live  ")+dst)
if __name__=="__main__":
    for r in sys.argv[1:]:seed(r)
