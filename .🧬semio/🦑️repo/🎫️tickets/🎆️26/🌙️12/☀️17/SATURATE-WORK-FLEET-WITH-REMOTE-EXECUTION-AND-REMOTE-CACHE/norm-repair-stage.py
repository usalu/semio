"""🩹️ Writes the norm repair stage: `python3 norm-repair-stage.py <path-list> <content-root>...` adds each listed repository path, taking its bytes from the first content root that holds it, with the sha256 of the live file as base."""
import hashlib,json,os,shutil,sys
repo='/Users/ueli/Documents/semio';stage=os.path.expanduser('~/.local/share/semio/norm-repair-stage')
manifest=os.path.join(stage,'stage.json')
data=json.load(open(manifest)) if os.path.exists(manifest) else {"version":1,"id":"norm-repair-stage","lane":"agent","title":"norm: 17 December work restored and the overwrites of 20/24 December repaired","bases":{},"deletes":[]}
listing,roots=sys.argv[1],sys.argv[2:]
for path in json.load(open(listing)):
    source=next(os.path.join(root,path) for root in roots if os.path.exists(os.path.join(root,path)))
    target=os.path.join(stage,'tree',path);os.makedirs(os.path.dirname(target),exist_ok=True);shutil.copyfile(source,target)
    live=os.path.join(repo,path)
    data['bases'][path]=hashlib.sha256(open(live,'rb').read()).hexdigest() if os.path.exists(live) else None
json.dump(data,open(manifest,'w'),ensure_ascii=False,indent=1)
print(len(data['bases']),'staged')
