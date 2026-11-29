"""H205: stage helper. usage as module: from stage import Stage; s=Stage(); s.put(rel,bytes); s.save(). Copies the live bytes of an edited file to base/<sha256> and records the base hash (null for a new file)."""
import hashlib,json,os,shutil
ROOT="/Users/ueli/Documents/semio"
SP="/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H205/stage"
class Stage:
    def __init__(self,title="",reset=False):
        if reset:shutil.rmtree(SP,ignore_errors=True)
        os.makedirs(SP+"/base",exist_ok=True);os.makedirs(SP+"/tree",exist_ok=True)
        self.bases={};self.deletes=[];self.title=title
        if os.path.exists(SP+"/stage.json"):
            d=json.load(open(SP+"/stage.json"));self.bases=d["bases"];self.deletes=d["deletes"];self.title=title or d["title"]
    def live(self,rel):
        p=os.path.join(ROOT,rel);return open(p,"rb").read() if os.path.exists(p) else None
    def put(self,rel,data):
        if isinstance(data,str):data=data.encode("utf8")
        if rel not in self.bases:
            live=self.live(rel)
            if live is None:self.bases[rel]=None
            else:
                h=hashlib.sha256(live).hexdigest();self.bases[rel]=h
                open(SP+"/base/"+h,"wb").write(live)
        dest=os.path.join(SP,"tree",rel);os.makedirs(os.path.dirname(dest),exist_ok=True);open(dest,"wb").write(data)
    def current(self,rel):
        p=os.path.join(SP,"tree",rel)
        return open(p,"rb").read() if os.path.exists(p) else self.live(rel)
    def save(self):
        json.dump({"version":1,"id":"stage","lane":"H205","title":self.title,"bases":dict(sorted(self.bases.items())),"deletes":self.deletes},open(SP+"/stage.json","w",encoding="utf8"),ensure_ascii=False,indent=1)
