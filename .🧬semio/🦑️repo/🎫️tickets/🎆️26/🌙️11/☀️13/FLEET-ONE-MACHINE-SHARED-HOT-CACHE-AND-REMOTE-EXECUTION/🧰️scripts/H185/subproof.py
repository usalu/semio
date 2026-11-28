"""H185: builds sub-stages (subsets of the H185 stage, plus H172/s2 for the decision) so each proof overlay carries only one schema/oracle layout. usage: subproof.py <name> <regex over staged paths> [--with-h172]"""
import json,os,re,shutil,sys
SP="/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/"
name,rx=sys.argv[1],re.compile(sys.argv[2]);dst=SP+"H185/sub-"+name
shutil.rmtree(dst,ignore_errors=True);src=SP+"H185/stage/tree"
for dp,_,fs in os.walk(src):
    for f in fs:
        r=os.path.relpath(os.path.join(dp,f),src)
        if rx.search(r):
            d=os.path.join(dst,"tree",r);os.makedirs(os.path.dirname(d),exist_ok=True);shutil.copy(os.path.join(dp,f),d)
json.dump({"version":1,"id":name,"lane":"H185","title":name,"bases":{},"deletes":[]},open(dst+"/stage.json","w"))
print(dst)
