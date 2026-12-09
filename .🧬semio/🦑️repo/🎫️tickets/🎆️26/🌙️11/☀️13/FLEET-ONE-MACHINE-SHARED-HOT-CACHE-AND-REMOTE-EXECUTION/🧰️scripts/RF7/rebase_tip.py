"""🔁 usage: rebase_tip.py QUEUE ID STAGE [--apply]: 3-way rebases every stage file whose base differs from the simulated state just before ID lands (conflicts.py --tip: live plus in-flight plus every earlier queued stage) onto that state; conflicts go to STAGE-conflicts/"""
import sys,os,json,hashlib,subprocess,tempfile,shutil
q,sid,st=sys.argv[1:4];apply='--apply' in sys.argv
here=os.path.dirname(os.path.abspath(__file__));H=os.path.join(here,'..','H403')
out=tempfile.mkdtemp()
td=[a.split('=',1)[1] for a in sys.argv if a.startswith('--tipdir=')]
if td:out=td[0];r=None
else:r=subprocess.run(['python3',os.path.join(here,'..','precheck','conflicts.py'),os.path.abspath(q),'400',os.path.join(here,'..','..','🗑️generated','H403','train.log'),'--tip',sid,'--out',out],capture_output=True,text=True)
if not os.path.exists(out+'/bases.json'):sys.exit('tip failed rc=%s stderr=%s'%(r.returncode,r.stderr[-300:]))
bm=json.load(open(out+'/bases.json'))
sh=lambda b:hashlib.sha256(b).hexdigest()
rd=lambda p:open(p,'rb').read() if os.path.exists(p) else None
def put(p,b):
    os.makedirs(os.path.dirname(p),exist_ok=True);open(p+'.tmp','wb').write(b);os.replace(p+'.tmp',p)
s=json.load(open(st+'/stage.json'));bad=0;ch=False
for p,b in list(s['bases'].items()):
    t=bm.get(p)
    if b is None or t is None or t==b:continue
    tip=rd(out+'/'+p);tree=rd(st+'/tree/'+p);base=rd(st+'/base/'+b)
    if base is None:print('NO-BASE',p);bad+=1;continue
    if tree==base:new=tip;print('TAKE',p.split('build/')[-1])
    else:
        d=tempfile.mkdtemp();open(d+'/o','wb').write(tree);open(d+'/b','wb').write(base);open(d+'/t','wb').write(tip)
        m=subprocess.run(['git','merge-file','-p','-L','stage','-L','base','-L','tip',d+'/o',d+'/b',d+'/t'],capture_output=True)
        if m.returncode!=0:put(st+'-conflicts/'+p,m.stdout);print('CONFLICT',m.returncode,p.split('build/')[-1]);bad+=1;continue
        new=m.stdout;print('MERGED',p.split('build/')[-1])
    if apply:put(st+'/tree/'+p,new);put(st+'/base/'+t,tip);s['bases'][p]=t;ch=True
if apply and ch:put(st+'/stage.json',json.dumps(s,ensure_ascii=False,indent=1).encode())
(td or shutil.rmtree(out));print('bad',bad)
