"""🚀️ Puts a stage live directly: every base must equal live, no file outside the stage may import a file it deletes, every relative import of the stage must lead to a file, files in the tree without a base count as new, all old versions are saved first, new files go first and must all stand in the hub's journal before a changed file is written (so no machine ever gets an importer without its file), changed files are written by rename, deletes come last. Usage: apply-stage.py <stage> [--write] [--test-texts-read: imports that lead nowhere inside test files were read and are only text] [--uses-checked: the search for users of deleted files ran just before]"""
import json,os,hashlib,re,subprocess,sys,time
H=os.path.expanduser('~/.local/share/semio/');n=sys.argv[1];S=H+n+'/';M=json.load(open(S+'stage.json'));D=list(M.get('deletes') or []);B=M['bases'];h=lambda p:hashlib.sha256(open(p,'rb').read()).hexdigest() if os.path.isfile(p) else None

for r_,_,fs in os.walk(S+'tree'):
    for f_ in fs:B.setdefault(os.path.relpath(os.path.join(r_,f_),S+'tree'),None)
F=[p for p in B if p not in D];R='--resume' in sys.argv;done={p for p in F if R and h(p)==h(S+'tree/'+p)}|{p for p in D if R and not os.path.exists(p)};bad=[p for p,b in B.items() if p not in done and h(p)!=b]+[p for p in D if p not in B and not os.path.isfile(p)];lost=[p for p in F if not os.path.isfile(S+'tree/'+p)]
T={p:os.path.basename(p) if not re.fullmatch(r'\W*\.\w+(\.\w+)?',os.path.basename(p)) else os.path.basename(os.path.dirname(p)) for p in D};use=[]
if D and '--uses-checked' not in sys.argv:
    w=sorted(set(T.values()));o=subprocess.run(['git','-c','core.quotepath=off','grep','-lIF','--untracked','--threads=4']+[x for k in w for x in ('-e',k)]+['--','*.ts','*.tsx','*.mjs','*.mts','*.rs','*.toml','*.json'],capture_output=True,text=True,env={**os.environ,'GIT_OPTIONAL_LOCKS':'0'}).stdout.split('\n')
    for f in filter(None,o):
        if f in D or f.startswith('.🧬semio/'):continue
        t=open(S+'tree/'+f if f in F else f,encoding='utf8',errors='replace').read()
        for s in re.findall(r'["\'`](\.{1,2}/[^"\'`\n]+)["\'`]',t):
            q=os.path.normpath(os.path.join(os.path.dirname(f),s))
            if q in D:use.append((f[-80:],q[-60:]))
gone=[]
for p in F:
    if p.endswith(('.ts','.tsx','.mjs','.mts')):
        for s in re.findall(r'''(?:^|[\n;])\s*(?:import|export)\b[^"'`;]*?["'](\.{1,2}/[^"'\n]+)["']''',open(S+'tree/'+p,encoding='utf8',errors='replace').read()):
            q=os.path.normpath(os.path.join(os.path.dirname(p),s.split('?')[0]))
            if q in D or not any(x in F or os.path.exists(x) for x in (q,q+'.ts',q+'.tsx',q+'/index.ts')):gone.append((p[-60:],s))
read=[a.split('=',1)[1] for a in sys.argv if a.startswith('--text-read=')]
tale=[g for g in gone if g[0].endswith('.ts') and '🧪️tests' in g[0]] if '--test-texts-read' in sys.argv else [];tale+=[g for g in gone if g[1] in read and g not in tale];gone=[g for g in gone if g not in tale]
if tale:print('read by hand as mere text or a path joined elsewhere:',tale)
print('imports that lead nowhere',gone[:8]);print(len(F),'files to write,',len(D),'to delete; moved',bad,'; missing in tree',lost,'; deleted but still used',use[:8])
if bad or lost or use or gone:print('STOP');sys.exit(1)
if '--write' not in sys.argv:print('dry run, nothing written');sys.exit(0)
K=H+n+'-rollback-'+time.strftime('%Y-%m-%d')+'/'
for p in list(F)+D:
    if os.path.isfile(p) and p not in done and not (R and os.path.exists(K+p)):os.makedirs(os.path.dirname(K+p),exist_ok=True);open(K+p,'wb').write(open(p,'rb').read())
os.makedirs(K,exist_ok=True);json.dump({'stage':n,'new':[p for p in F if B[p] is None],'deleted':D,'at':time.strftime('%F %T')},open(K+'rollback.json','w'),ensure_ascii=False,indent=1)
def out(paths,since):
    left=set(paths);O='/Users/Shared/semio-store/v1/origins/g1-server'
    for r,_,fs in os.walk(O):
        for f in fs:
            q=os.path.join(r,f)
            if left and not f.endswith('.tmp') and os.path.exists(q) and os.path.getmtime(q)>=since:
                with open(q,'rb') as g:
                    g.seek(max(0,os.path.getsize(q)-40_000_000));d=g.read()
                left={x for x in left if json.dumps(x,ensure_ascii=False).encode() not in d}
    return left
N=[p for p in F if B[p] is None];C=[p for p in F if B[p] is not None];start=time.time();waited=not N or not C
for p in N+C:
    if p in C and not waited:
        again=False
        while True:
            left=out(N,start-5)
            print(time.strftime('%T'),'new files not yet published:',len(left),flush=True)
            if not left:break
            if time.time()-start>420:print('STOP: new files are live and harmless, but not published; nothing changed yet. Go on later with --resume.',sorted(left)[:5]);sys.exit(3)
            if time.time()-start>90 and not again:
                again=True
                for x in left:q=x+'.tmp-main';open(q,'wb').write(open(x,'rb').read());os.chmod(q,os.stat(x).st_mode&0o777);os.replace(q,x)
            time.sleep(8)
        waited=True;moved=[x for x in C if x not in done and h(x)!=B[x]]
        if moved:print('STOP: moved while waiting',moved);sys.exit(2)
    if p in done:continue
    m=os.stat(p).st_mode&0o777 if os.path.isfile(p) else os.stat(S+'tree/'+p).st_mode&0o777;os.makedirs(os.path.dirname(p) or '.',exist_ok=True);t=p+'.tmp-main';open(t,'wb').write(open(S+'tree/'+p,'rb').read());os.chmod(t,m)
    if h(p)!=B[p]:os.unlink(t);print('MOVED WHILE WRITING',p);sys.exit(2)
    os.replace(t,p)
for p in D:
    if h(p)==B.get(p,h(p)):
        os.unlink(p);d=os.path.dirname(p)
        while d and not os.listdir(d):os.rmdir(d);d=os.path.dirname(d)
print(time.strftime('%T'),'LIVE',all(h(p)==h(S+'tree/'+p) for p in F) and not any(os.path.exists(p) for p in D),'rollback',K)
import subprocess
N='/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS/landing-notice.py'
if os.path.exists(N):subprocess.run([sys.executable,'-I',N,'write',S.rstrip('/')],check=False,capture_output=True,timeout=20)
