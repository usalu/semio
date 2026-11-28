"""H186: writes stage.json and base/ of a stage directory: the base of every staged file that exists live is the sha-256 of the live file (its bytes are kept in base/<sha>); a file that exists nowhere live is new. Usage: python3 stage.py <stage-dir> <id> <title>"""
import hashlib,json,os,shutil,sys
ROOT="/Users/ueli/Documents/semio"
stage,ident,title=sys.argv[1:4]
tree=os.path.join(stage,"tree");bases={};os.makedirs(os.path.join(stage,"base"),exist_ok=True)
for d,_,fs in os.walk(tree):
    for f in fs:
        rel=os.path.relpath(os.path.join(d,f),tree);live=os.path.join(ROOT,rel)
        if os.path.isfile(live):
            data=open(live,"rb").read();sha=hashlib.sha256(data).hexdigest();bases[rel]=sha
            target=os.path.join(stage,"base",sha)
            if not os.path.exists(target): open(target,"wb").write(data)
used=set(bases.values())
for name in os.listdir(os.path.join(stage,"base")):
    if name not in used: os.remove(os.path.join(stage,"base",name))
json.dump({"version":1,"id":ident,"lane":"H186","title":title,"bases":dict(sorted(bases.items())),"deletes":[]},open(os.path.join(stage,"stage.json"),"w"),ensure_ascii=False,indent=1)
print(len(bases),"bases,",sum(len(fs) for _,_,fs in os.walk(tree))-len(bases),"new")
