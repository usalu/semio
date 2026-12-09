import json,os,shutil,sys,hashlib
live="/Users/ueli/Documents/semio"
stage=sys.argv[1]; ov=sys.argv[2]
assert os.path.realpath(ov).startswith("/Users/ueli/semio-wave-sp/1208/FB2/ov")
if os.path.lexists(ov): shutil.rmtree(ov)
paths=[]
for d,_,fs in os.walk(os.path.join(stage,"tree")):
    for f in fs: paths.append(os.path.relpath(os.path.join(d,f),os.path.join(stage,"tree")))
for extra in sys.argv[3:]:
    s2=json.load(open(os.path.join(extra,"stage.json")))
    for d,_,fs in os.walk(os.path.join(extra,"tree")):
        for f in fs: paths.append(os.path.relpath(os.path.join(d,f),os.path.join(extra,"tree")))
trees={os.path.join(stage,"tree"):None}
for extra in sys.argv[3:]: trees[os.path.join(extra,"tree")]=None
def source(p):
    for t in [os.path.join(stage,"tree")]+[os.path.join(e,"tree") for e in sys.argv[3:]]:
        if os.path.exists(os.path.join(t,p)): return os.path.join(t,p)
dirs=set()
for p in paths:
    parts=p.split("/")
    for i in range(0,len(parts)): dirs.add("/".join(parts[:i]))
def build(rel):
    here=os.path.join(ov,rel) if rel else ov
    os.makedirs(here,exist_ok=True)
    livedir=os.path.join(live,rel) if rel else live
    for name in os.listdir(livedir):
        child=(rel+"/"+name) if rel else name
        if child in dirs: build(child)
        elif child in paths: pass
        else:
            target=os.path.join(here,name)
            if not os.path.lexists(target): os.symlink(os.path.join(livedir,name),target)
for rel in sorted(dirs,key=len):
    if rel=="": build("")
        
for p in paths:
    dst=os.path.join(ov,p);os.makedirs(os.path.dirname(dst),exist_ok=True)
    if not os.path.exists(os.path.dirname(os.path.join(live,p))): pass
    shutil.copyfile(source(p),dst)
print("overlay",ov,len(paths),"staged files")
