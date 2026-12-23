import os,sys,shutil,json
root='/Users/ueli/Documents/semio'; stage=os.path.expanduser('~/.local/share/semio/'+sys.argv[1]); out=sys.argv[2]
tree=os.path.join(stage,'tree')
staged=[os.path.relpath(os.path.join(d,f),tree) for d,_,fs in os.walk(tree) for f in fs]
dirs={''}
for p in staged:
    parts=p.split('/')[:-1]
    for i in range(len(parts)): dirs.add('/'.join(parts[:i+1]))
if os.path.exists(out): shutil.rmtree(out)
for d in sorted(dirs,key=len):
    os.makedirs(os.path.join(out,d),exist_ok=True)
    live=os.path.join(root,d)
    if os.path.isdir(live):
        for n in os.listdir(live):
            rel=(d+'/' if d else '')+n
            if rel not in dirs and rel not in staged and not os.path.lexists(os.path.join(out,rel)): os.symlink(os.path.join(live,n),os.path.join(out,rel))
for p in staged:
    dst=os.path.join(out,p)
    if os.path.lexists(dst): os.remove(dst)
    os.symlink(os.path.join(tree,p),dst) if False else shutil.copy(os.path.join(tree,p),dst)
m=json.load(open(os.path.join(stage,'stage.json')))
for p in staged:
    if p not in m['bases']: m['bases'][p]=None if not os.path.exists(os.path.join(root,p)) else 'UNSTAGED'
json.dump(m,open(os.path.join(stage,'stage.json'),'w'),ensure_ascii=False,indent=1)
print(len(staged),[p for p,v in m['bases'].items() if v=='UNSTAGED'])
