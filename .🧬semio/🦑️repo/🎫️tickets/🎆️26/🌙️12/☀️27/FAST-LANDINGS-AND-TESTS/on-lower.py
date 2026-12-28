"""🪜️ Makes a stage that was built on live sit on a stage that lands before it: files the lower one writes are merged three-way (base live). Usage: python3 -I on-lower.py <stage> <lower> <new stage>"""
import hashlib,json,os,shutil,subprocess,sys,tempfile
S=os.path.expanduser('~/.local/share/semio/');a,low,n=sys.argv[1:4];O=S+n+'/';rd=lambda p:open(p,'rb').read() if os.path.isfile(p) else None;sha=lambda b:hashlib.sha256(b).hexdigest()
d=json.load(open(S+a+'/stage.json'));L=json.load(open(S+low+'/stage.json'))['bases'];shutil.rmtree(O,ignore_errors=True);shutil.copytree(S+a,O)
for p,h in list(d['bases'].items()):
    if p not in L: continue
    o=rd(S+low+'/tree/'+p);b=rd(S+a+'/base/'+h) if h else b''
    with tempfile.TemporaryDirectory() as t:
        for k,v in(('o',o),('b',b),('t',rd(S+a+'/tree/'+p))): open(t+'/'+k,'wb').write(v)
        r=subprocess.run(['git','merge-file','-p',t+'/o',t+'/b',t+'/t'],capture_output=True)
    print('conflict' if r.returncode else 'merged',p.split('🔨️modules/',1)[-1])
    if r.returncode: sys.exit(1)
    if p.endswith('.json'): json.loads(r.stdout)
    open(O+'tree/'+p,'wb').write(r.stdout);open(O+'base/'+sha(o),'wb').write(o);d['bases'][p]=sha(o)
d['id']=n;d['after']=[low];json.dump(d,open(O+'stage.json','w'),ensure_ascii=False,indent=2);print(len(d['bases']),'files on',low)
