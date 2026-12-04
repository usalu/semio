import json,sys,os,shutil
R='/Users/ueli/Documents/semio/';O=os.path.expanduser('~/.l/3f08/boot-RS13/')
S=sys.argv[1];mode=sys.argv[2]
j=json.load(open(S+'/stage.json'))
n=0
paths=set(j['bases'])
for dp,dn,fn in os.walk(S+'/tree'):
    for f in fn:
        paths.add(os.path.relpath(os.path.join(dp,f),S+'/tree'))
for p in sorted(paths):
    src=(R+p) if mode=='live' else (S+'/tree/'+p)
    dst=O+p
    if mode=='live' and not os.path.exists(src):
        if os.path.exists(dst): os.remove(dst)
        continue
    assert os.path.realpath(os.path.dirname(dst)).startswith(os.path.realpath(O)) or not os.path.exists(os.path.dirname(dst))
    os.makedirs(os.path.dirname(dst),exist_ok=True)
    if os.path.islink(dst): raise SystemExit('link '+dst)
    shutil.copyfile(src,dst+'.rs13tmp');os.replace(dst+'.rs13tmp',dst);n+=1
print(mode,n)
