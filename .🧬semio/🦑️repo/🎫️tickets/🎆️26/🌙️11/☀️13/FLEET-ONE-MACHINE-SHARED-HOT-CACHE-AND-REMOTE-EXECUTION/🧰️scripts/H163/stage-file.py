"""H163: stages one file into a stage directory. usage: stage-file.py <stage> <rel-path> [<other-stage>] ; with <other-stage> the working copy and the base are that stage's version (a stage that lands after it), else the live file."""
import os,sys,json,hashlib,shutil
ROOT="/Users/ueli/Documents/semio"
stage,rel=sys.argv[1].rstrip("/"),sys.argv[2];other=sys.argv[3].rstrip("/") if len(sys.argv)>3 else None
src=os.path.join(other,"tree",rel) if other else os.path.join(ROOT,rel)
data=open(src,"rb").read();sha=hashlib.sha256(data).hexdigest()
js=os.path.join(stage,"stage.json")
s=json.load(open(js)) if os.path.exists(js) else {"version":1,"id":os.path.basename(stage),"lane":"H163","title":"","bases":{},"deletes":[]}
dst=os.path.join(stage,"tree",rel)
if rel not in s["bases"]:
    os.makedirs(os.path.join(stage,"base"),exist_ok=True);open(os.path.join(stage,"base",sha),"wb").write(data);s["bases"][rel]=sha
    os.makedirs(os.path.dirname(dst),exist_ok=True);shutil.copyfile(src,dst)
json.dump(s,open(js,"w"),indent=1,ensure_ascii=False);print(("staged " if True else "")+rel[-80:],sha[:12])
