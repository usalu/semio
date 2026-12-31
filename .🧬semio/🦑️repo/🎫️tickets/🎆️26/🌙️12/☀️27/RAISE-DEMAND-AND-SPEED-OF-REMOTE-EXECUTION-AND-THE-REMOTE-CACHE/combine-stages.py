"""🧩️ Lays stages over each other in landing order into one new check stage that is never landed, and refuses a base that fits neither live nor the stage before, unless the file landed already. Usage, from the checkout root: python3 -I combine-stages.py <new stage> <title> <stage>…"""
import hashlib,json,os,shutil,sys
home=os.path.expanduser("~/.local/share/semio/");name,title,*stages=sys.argv[1:];out=home+name
def digest(path):return hashlib.sha256(open(path,"rb").read()).hexdigest() if os.path.exists(path) else None
if os.path.exists(out):sys.exit("exists already: "+out)
top={};bases={}
for stage in stages:
    record=json.load(open(home+stage+"/stage.json"));tree=home+stage+"/tree"
    files=[os.path.relpath(folder+"/"+file,tree) for folder,_,names in os.walk(tree) for file in names]
    stale=[p for p in files if record["bases"].get(p)!=top.get(p,digest(p)) and digest(p)!=digest(tree+"/"+p)];unlisted=[p for p in files if p not in record["bases"]]
    if stale or unlisted or record.get("deletes"):sys.exit(f"{stage}: stale {stale}, unlisted {unlisted}, deletes {record.get('deletes')}")
    for p in files:
        os.makedirs(os.path.dirname(out+"/tree/"+p),exist_ok=True);shutil.copyfile(tree+"/"+p,out+"/tree/"+p);top[p]=digest(tree+"/"+p);bases.setdefault(p,digest(p))
json.dump({"version":1,"id":name,"lane":"agent","title":"Check only, never land: "+title,"bases":bases,"deletes":[]},open(out+"/stage.json","w"),ensure_ascii=False,indent=1);print(name,len(bases),"files,",sum(x is None for x in bases.values()),"new")
