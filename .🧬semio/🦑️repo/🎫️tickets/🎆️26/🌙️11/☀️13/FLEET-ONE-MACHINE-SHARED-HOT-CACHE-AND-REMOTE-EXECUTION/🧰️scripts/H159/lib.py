import os,shutil,sys
ROOT="/Users/ueli/Documents/semio"
SP="/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H159"
LIB="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/"
def stage_path(stage,rel): return os.path.join(SP,stage,"tree",rel)
def ensure(stage,rel):
    d=stage_path(stage,rel)
    if not os.path.exists(d):
        os.makedirs(os.path.dirname(d),exist_ok=True)
        shutil.copy(os.path.join(ROOT,rel),d)
    return d
def edit(stage,rel,old,new,count=1):
    p=ensure(stage,rel); t=open(p,encoding="utf8").read()
    assert t.count(old)==count,(rel,old[:60],t.count(old))
    open(p,"w",encoding="utf8").write(t.replace(old,new))
