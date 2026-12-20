import json,subprocess,tempfile,os,collections,difflib
S='/Users/Shared/semio-store/v1/'
A=json.load(open('ana3.json'))
def rb(sha):
    try:return open(S+'blobs/'+sha[:2]+'/'+sha,'rb').read()
    except Exception:return None
os.makedirs('🗑️generated/m3',exist_ok=True)
res=[]
for i,o in enumerate(A):
    r=o['row'];ls,hs,par=r[6],r[7],o['parent']
    H,L=rb(hs),rb(ls);P=rb(par) if par else b''
    d=f'🗑️generated/m3/{i}'
    open(d+'.head','wb').write(H);open(d+'.par','wb').write(P);open(d+'.los','wb').write(L)
    p=subprocess.run(['git','merge-file','-p','--diff3',d+'.head',d+'.par',d+'.los'],capture_output=True)
    conf=p.returncode
    out=p.stdout
    if conf==0:
        st='same' if out==H else 'clean'
    elif conf>0: st='conflict'
    else: st='error'
    if st=='clean': open(d+'.merged','wb').write(out)
    nd=0
    if st=='clean':
        nd=sum(1 for l in difflib.unified_diff(H.decode().splitlines(),out.decode().splitlines(),lineterm='',n=0) if l[:1] in '+-' and l[:3] not in('+++','---'))
    res.append((i,st,conf if conf>0 else 0,nd,bool(par)))
json.dump(res,open('m3.json','w'))
print(collections.Counter((s,hp) for _,s,_,_,hp in res))
