"""🧪️ Proves state-tests-stop-stage in a scratch copy with an invented live state; the real live tree is only read. Usage: python3 -I state-tests-stop-proof.py <scratch copy> <bun>"""
import hashlib,json,os,subprocess,sys,tempfile
C,BUN=sys.argv[1:];SS=os.path.expanduser('~/.local/share/semio/');S=SS+'state-tests-stop-stage/';F=SS+'foreign-root-stage/'
assert not os.path.islink(C) and not os.path.islink(C+'/.cache'),'the copy must have no linked .cache'
d=json.load(open(S+'stage.json'));f=json.load(open(F+'stage.json'))
def put(p,b):
    q=C+'/'+p;os.makedirs(os.path.dirname(q),exist_ok=True);assert os.path.realpath(q)==os.path.realpath(C)+'/'+p and (not os.path.exists(q) or os.stat(q).st_nlink==1),'a link: '+p;open(q,'wb').write(b)
def lay(stage,meta,new):
    for p,h in meta['bases'].items():
        if new: put(p,open(stage+'tree/'+p,'rb').read())
        elif h: b=open('/Users/ueli/Documents/semio/'+p,'rb').read();assert hashlib.sha256(b).hexdigest()==h,'live moved: '+p;put(p,b)
def tree(r): return {os.path.relpath(a+'/'+x,r):hashlib.sha256(open(a+'/'+x,'rb').read()).hexdigest()[:8] for a,ds,fs in os.walk(r) for x in fs}|{os.path.relpath(a,r)+'/':'dir' for a,_,_ in os.walk(r)}
T=[p for p in d['bases'] if '/🧪️tests/' in p and p.endswith('.ts') and os.environ.get('ONLY','') in p]
for p in T:
    for a,_,fs in os.walk('/Users/ueli/Documents/semio/'+os.path.dirname(p)):
        for x in fs:
            q=os.path.relpath(a+'/'+x,'/Users/ueli/Documents/semio')
            if not os.path.exists(C+'/'+q) and not os.path.islink(a+'/'+x): put(q,open(a+'/'+x,'rb').read())
def run(name,p,env,flt=None):
    base=os.path.realpath(tempfile.mkdtemp(prefix='st-',dir='/private/tmp'));live=base+'/live';home=base+'/home';tmp=base+'/tmp';art=base+'/art'
    for x in (home,tmp,art,live+'/.cache/b/p/m',live+'/.cache/b/d',live+'/.cache/b/r'): os.makedirs(x)
    open(live+'/.cache/b/p/fixed.dir','w').write('anchor');open(live+'/.cache/b/d/image.json','w').write('{"real":1}');before=tree(live)
    e={k:v for k,v in os.environ.items() if not k.startswith('SEMIO_')};e.update(HOME=home,TMPDIR=tmp,NO_COLOR='1',SEMIO_TEST_ARTIFACT_DIR=art,SEMIO_REPO_SELF_REINSTALL='off',BUN_RUNTIME_TRANSPILER_CACHE_PATH='0',**{k:v.replace('@',live) for k,v in env.items()})
    r=subprocess.run(['nice','-n','10',BUN,'test','--timeout','30000',*(['-t',flt] if flt else []),'./'+p],cwd=C,env=e,capture_output=True,text=True,timeout=75);out=r.stdout+r.stderr
    said=any('would write to' in l and '${' not in l for l in out.split('\n'));diff=sorted({k for k,_ in set(tree(live).items())^set(before.items()) if not k.startswith('.cache/scratch')});bad=[l.strip()[:150] for l in out.split('\n') if 'Cannot find' in l or 'ENOENT' in l or 'rror:' in l][:1]
    print(f"{name:34} {p[-46:]:46} exit {r.returncode} {[l.strip() for l in out.split(chr(10)) if l.strip().endswith((' pass',' fail',' error'))]} {'REFUSED' if said else 'ran'+(' '+str(bad) if bad else '')} invented live {'unchanged' if not diff else 'CHANGED '+str(diff[:4])}",flush=True)
L={'SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT':'@'};M={'SEMIO_MACHINE_STATE_DIRECTORY':'@/.cache'}
flt=lambda p:'storage reader' if '🚢️fleet-status' in p else None
lay(F,f,False);lay(S,d,True)
for p in [] if os.environ.get('ROOT_ONLY') else T:
    if '🏖️sandbox' in p: run('new, table',p,{},'machine state of a test');continue
    run('new, live root',p,L,flt(p));run('new, state directory',p,M,flt(p));run('new, nothing set',p,{},flt(p))
lay(S,d,False)
for p in [] if os.environ.get('ROOT_ONLY') else T:
    if '🏖️sandbox' in p or '🚢️fleet-status' in p: continue
    run('OLD, live root',p,L);run('OLD, state directory',p,M);run('OLD, nothing set',p,{})
lay(F,f,True)
Z={'SEMIO_SOURCE_SNAPSHOT':'1','SEMIO_WORKSPACE_ROOT':C}
for files,label in ((True,'new'),(False,'OLD')):
    lay(S,d,files)
    for p in T:
        if '🏖️sandbox' in p:
            if files: run('new + root repair, table',p,{},'machine state of a test')
            continue
        if not files and '🚢️fleet-status' in p: continue
        run(label+' + root repair, live root',p,{**L,**Z},flt(p));run(label+' + root repair, both',p,{**L,**M,**Z},flt(p));run(label+' + root repair, no marker',p,{**M,'SEMIO_WORKSPACE_ROOT':C},flt(p))
lay(S,d,True);lay(F,f,False)
