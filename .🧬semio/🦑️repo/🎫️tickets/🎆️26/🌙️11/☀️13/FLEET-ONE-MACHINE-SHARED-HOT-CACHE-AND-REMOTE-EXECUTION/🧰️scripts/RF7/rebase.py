"""🔁 usage: rebase.py STAGE [--parent PARENTSTAGE] [--apply] [--only SUBSTR]: 3-way rebases every stale tree file of STAGE onto live (or the parent stage tree file when the parent holds the path), writes conflicts into STAGE-out dir/rebase-conflicts (never into the tree), updates base blobs and bases atomically."""
import json,hashlib,os,sys,subprocess,tempfile
R='/Users/ueli/Documents/semio/'
a=sys.argv[1:];st=a[0];apply='--apply' in a;par=a[a.index('--parent')+1].split(',') if '--parent' in a else [];only=a[a.index('--only')+1] if '--only' in a else ''
def rd(p):
    try:return open(p,'rb').read()
    except OSError:return None
sh=lambda b:hashlib.sha256(b).hexdigest()
def put(p,b):
    os.makedirs(os.path.dirname(p),exist_ok=True);t=p+'.tmp';open(t,'wb').write(b);os.replace(t,p)
sj=st+'/stage.json';s=json.load(open(sj));changed=False;bad=[]
for p,b in list(s['bases'].items()):
    if only not in p:continue
    target=None
    hold=[q for q in par if os.path.exists(q+'/tree/'+p)]
    target=rd(hold[0]+'/tree/'+p) if hold else rd(R+p)
    if target is None or b is None or sh(target)==b:continue
    tree=rd(st+'/tree/'+p)
    base=rd(st+'/base/'+b)
    if base is None:print('NO-BASE',p);bad.append(p);continue
    if tree==base:
        new=target;print('UNEDITED->take',p.split('build/')[-1])
    else:
        d=tempfile.mkdtemp();open(d+'/o','wb').write(tree);open(d+'/b','wb').write(base);open(d+'/t','wb').write(target)
        r=subprocess.run(['git','merge-file','-p','-L','stage','-L','base','-L','live',d+'/o',d+'/b',d+'/t'],capture_output=True)
        if r.returncode!=0:
            out=st+'-conflicts/'+p;put(out,r.stdout);print('CONFLICT %d hunks'%r.returncode,p.split('build/')[-1],'->',out);bad.append(p);continue
        new=r.stdout;print('MERGED',p.split('build/')[-1])
    if apply:
        put(st+'/tree/'+p,new);put(st+'/base/'+sh(target),target);s['bases'][p]=sh(target);changed=True
if apply and changed:put(sj,json.dumps(s,ensure_ascii=False,indent=1).encode())
print('bad',len(bad))
