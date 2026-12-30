"""🔎️ Decides whether a stage `mNN-held-N-stage` may land without a reader: only new ticket files, none on live, none ignored by git, no output folder, none above 200 KB, at most 600, no text that looks like a secret, no path above 240 characters. Prints OK or REFUSED with the reason; exit 0 or 1. Usage, from the checkout root: python3 -I vet-held.py <stage> | --test"""
import json,os,re,subprocess,sys
T='.🧬semio/🦑️repo/🎫️tickets/';H=os.path.expanduser('~/.local/share/semio/')
SECRET=re.compile(rb'-----BEGIN [A-Z ]*PRIVATE KEY|sk-ant-[A-Za-z0-9]|sk-[A-Za-z0-9]{32}|gh[pousr]_[A-Za-z0-9]{30}|github_pat_|AKIA[0-9A-Z]{16}|xox[abprs]-|AIza[0-9A-Za-z_-]{30}|(?:password|passwd|passwort|api[_-]?key|secret|token)["\']?\s*[:=]\s*["\'][^"\'\s]{12,}["\']',re.I)
def why(name,stage,root,ignored):
    if not re.fullmatch(r'm\d\d-held-\d+-stage',name):return 'name'
    j=json.load(open(stage+'/stage.json',encoding='utf8'));b=j['bases'];tree=stage+'/tree/'
    if j.get('deletes'):return 'deletes'
    if not 0<len(b)<=600:return f'{len(b)} files'
    found={os.path.relpath(os.path.join(r,f),tree) for r,_,fs in os.walk(tree) for f in fs}
    if found!=set(b):return 'tree and list differ'
    for p,x in b.items():
        q=tree+p
        if x is not None:return 'an edit: '+p[-60:]
        if not p.startswith(T) or '..' in p.split('/') or '🗑️generated' in p:return 'place: '+p[-60:]
        if len(root+p)>240:return 'path too long: '+p[-60:]
        if os.path.lexists(root+p):return 'on live already: '+p[-60:]
        if os.path.islink(q) or os.path.getsize(q)>200000:return 'link or size: '+p[-60:]
        if SECRET.search(open(q,'rb').read()):return 'looks like a secret, a reader is needed: '+p[-60:]
    if ignored(b):return 'ignored by git'
def git(b):
    r=subprocess.run(['git','-c','core.fsmonitor=false','check-ignore','-q','--stdin'],input='\n'.join(b).encode(),env={**os.environ,'GIT_OPTIONAL_LOCKS':'0'}).returncode
    return r!=1
def test():
    import tempfile
    def case(files,name='m01-held-1-stage',live=(),**k):
        with tempfile.TemporaryDirectory() as d:
            s=d+'/s';root=d+'/live/'
            for p,c in files.items():os.makedirs(os.path.dirname(s+'/tree/'+p),exist_ok=True);open(s+'/tree/'+p,'wb').write(c)
            for p in live:os.makedirs(os.path.dirname(root+p),exist_ok=True);open(root+p,'w').close()
            json.dump({'bases':k.get('bases',{p:None for p in files}),'deletes':k.get('deletes',[])},open(s+'/stage.json','w'));return why(name,s,root,lambda b:k.get('ignored',False))
    a=T+'x/note.md';ok={a:b'text about a token bucket and a password field'}
    assert case(ok) is None;assert case(ok,name='m01-code-1-stage')=='name';assert case(ok,live=[a]).startswith('on live')
    assert case({'src/a.ts':b''}).startswith('place');assert case(ok,bases={a:'00'}).startswith('an edit');assert case(ok,deletes=['b'])=='deletes'
    assert case(ok,ignored=True)=='ignored by git';assert case({a:b'x'*200001}).startswith('link or size');assert case({T+'x/🗑️generated/a':b''}).startswith('place')
    for s in(b'-----BEGIN OPENSSH PRIVATE KEY-----',b'api_key = "abcdefghijklmnop"',b'ghp_'+b'a'*36,b"token: 'abcdefghijklmnopq'"):assert case({a:s}).startswith('looks like'),s
    assert case(ok,bases={a:None,T+'b':None})=='tree and list differ';print('15 cases pass')
if '--test' in sys.argv:test()
else:
    n=sys.argv[1];w=why(n,H+n,os.getcwd()+'/',git);print('OK' if w is None else 'REFUSED '+w);sys.exit(w is not None)
