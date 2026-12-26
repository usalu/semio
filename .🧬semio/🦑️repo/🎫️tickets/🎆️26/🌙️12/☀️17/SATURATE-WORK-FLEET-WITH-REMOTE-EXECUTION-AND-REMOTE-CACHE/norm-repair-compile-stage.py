"""🧩️ Writes the compile view of the norm repair stage (`repo stage cargo` takes at most 512 entries): every staged source and every staged fixture a Rust source outside the test folders includes."""
import json,os,re,shutil
repo='/Users/ueli/Documents/semio';import sys
full=os.path.expanduser('~/.local/share/semio/'+(sys.argv[1] if len(sys.argv)>1 else 'norm-repair-stage'));out=full+'-compile'
data=json.load(open(full+'/stage.json'));staged=data['bases']
overlay=lambda p: os.path.join(full,'tree',p) if p in staged else os.path.join(repo,p)
included=set()
for folder,dirs,files in os.walk(os.path.join(repo,'✏️s/🔌️plugins/📕️norm')):
    dirs[:]=[d for d in dirs if d not in('node_modules','target','.cache')]
    for name in files:
        if not name.endswith('.rs') or '🧪️tests' in folder:continue
        path=os.path.relpath(os.path.join(folder,name),repo)
        for ref in re.findall(r'include_(?:str|bytes)!\(\s*"([^"]+)"',open(overlay(path),errors='replace').read()):
            included.add(os.path.normpath(os.path.join(os.path.dirname(path),ref)))
keep=[p for p in staged if '🧫️' not in p or p in included]
shutil.rmtree(out,ignore_errors=True)
for p in keep:
    target=os.path.join(out,'tree',p);os.makedirs(os.path.dirname(target),exist_ok=True);shutil.copyfile(os.path.join(full,'tree',p),target)
json.dump({**data,"id":"norm-repair-stage-compile","bases":{p:staged[p] for p in keep}},open(out+'/stage.json','w'),ensure_ascii=False,indent=1)
print(len(keep),'of',len(staged),'entries,',sum('🧫️' in p for p in keep),'fixtures')
