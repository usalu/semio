#!/usr/bin/env python3
"""Publishes a store snapshot named DIGEST that holds the binary of SOURCE (a snapshot digest prefix), so a native daemon whose worktree digest is DIGEST admits it at once (`offered` of the fleet duties) and stages the binary (`native::fetch`)."""
import glob,json,os,shutil,sys
store,source,digest=sys.argv[1:4]
base=os.path.join(store,"v1","bootstrap","code")
src=glob.glob(os.path.join(base,source+"*"))[0]
seal=json.load(open(os.path.join(src,"sealed.json")))
target=os.path.join(base,digest)
if os.path.exists(os.path.join(target,"sealed.json")):
    sys.exit("exists")
temporary=os.path.join(base,f".tmp-heal-g1-server-{os.getpid()}")
os.makedirs(os.path.join(temporary,"files","bin"))
for row in seal["files"]:
    shutil.copy2(os.path.join(src,"files",*row["path"].split("/")),os.path.join(temporary,"files",*row["path"].split("/")))
seal["digest"]=digest
seal["createdMs"]=seal["createdMs"]-1000
open(os.path.join(temporary,"sealed.json"),"w").write(json.dumps(seal,ensure_ascii=False,separators=(",",":")))
os.rename(temporary,target)
print("published",digest)
