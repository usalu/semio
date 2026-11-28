"""H160: writes stage.json of a stage directory: the base of every file is the sha-256 of the live file, or of the same file in an `--after` stage (a stage that lands first); a file that exists in neither is new and has no base. Usage: python3 stage.py <stage-dir> <id> <title> [--after <stage-dir>...]"""
import hashlib,json,os,sys
ROOT="/Users/ueli/Documents/semio"
stage,ident,title=sys.argv[1:4];after=sys.argv[5:] if len(sys.argv)>4 and sys.argv[4]=="--after" else []
tree=os.path.join(stage,"tree");bases={}
sha=lambda p:hashlib.sha256(open(p,"rb").read()).hexdigest()
for d,_,fs in os.walk(tree):
    for f in fs:
        rel=os.path.relpath(os.path.join(d,f),tree);base=None
        for a in after:
            p=os.path.join(a,"tree",rel)
            if os.path.exists(p): base=sha(p)
        if base is None and os.path.exists(os.path.join(ROOT,rel)): base=sha(os.path.join(ROOT,rel))
        if base is not None: bases[rel]=base
json.dump({"version":1,"id":ident,"lane":"H160","title":title,"bases":dict(sorted(bases.items())),"deletes":[]},open(os.path.join(stage,"stage.json"),"w"),ensure_ascii=False,indent=1)
print(len(bases),"bases,",sum(len(fs) for _,_,fs in os.walk(tree))-len(bases),"new")
