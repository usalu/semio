"""🚀️ Puts a stage live directly: every base must equal live, no file outside the stage may import a file it deletes or a name it takes away (dropped-names.py), every relative import of the stage must lead to a file, files in the tree without a base count as new, all old versions are saved first, new files go first and must all stand in the hub's journal before a changed file is written (so no machine ever gets an importer without its file), changed files are written by rename, deletes come last. Usage: apply-stage.py <stage> [--write] [--test-texts-read: imports that lead nowhere inside test files were read and are only text] [--uses-checked: the search for users of deleted files ran just before] [--receivers-read=<reason>: land although a receiving machine lacks what a changed file newly asks for, or its state is not known (receivers-have.py)]"""
import sys as _s,glob as _g,os as _o,json as _j
_n=_s.argv[1] if len(_s.argv)>1 else ''
_h=[l.strip() for l in open('/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS/held-stages.txt',encoding='utf8') if l.strip() and l[0]!='#']
_hf=[x[5:].strip().replace('\ufe0f','') for x in _h if x.startswith('file:')];_hs=[x for x in _h if not x.startswith('file:')]
_hm=_j.load(open(_o.path.expanduser('~/.local/share/semio/')+_n+'/stage.json',encoding='utf8')) if _n else {};_hp=[p for p in [*_hm.get('bases',{}),*(_hm.get('deletes') or []),*[_o.path.relpath(_o.path.join(r,f),_o.path.expanduser('~/.local/share/semio/')+_n+'/tree') for r,_,g in _o.walk(_o.path.expanduser('~/.local/share/semio/')+_n+'/tree') for f in g]] if any(p.replace('\ufe0f','').endswith(x) for x in _hf)]
if _hp:print('STOP: held file, see held-stages.txt in FAST-LANDINGS-AND-TESTS; only the coordinating session lifts it:',sorted(set(_hp))[:3]);_s.exit(1)
if any(_n.startswith(x) for x in _hs):print('STOP: held while the DANGER line stands, see held-stages.txt in FAST-LANDINGS-AND-TESTS; only the coordinating session lifts it');_s.exit(1)
if _n.startswith('next-binary'):print('STOP: the text of the new sync program is never landed before every machine runs it by hand: running programs take a sealed binary of exactly this text by themselves (one-machine-only.md)');_s.exit(1)
_c=set(open('/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/contract-files.txt').read().split('\n'))
_t=_o.path.expanduser('~/.local/share/semio/')+_n+'/tree/'
_k=sorted({x for x in list(_j.load(open(_t[:-5]+'stage.json'))['bases'])+[_o.path.relpath(_o.path.join(r,f),_t) for r,_,g in _o.walk(_t) for f in g] if x in _c}) if _n else []
if _k and not any(a.startswith('--contract-read=') for a in _s.argv):print('STOP: contract files of the installed repo; changed in behaviour, the next direct call of repo starts an install on the hub that no hold stops; only with --contract-read=<why it is no change of behaviour>:');[print('  ',x[-110:]) for x in _k];_s.exit(1)
_r=[p for r,_,f in _o.walk(_o.path.expanduser('~/.local/share/semio/')+_n+'/tree') for p in [_o.path.join(r,x).split('/tree/',1)[1] for x in f] if p.endswith(('.rs','Cargo.toml','Cargo.lock')) and '🦑️repo/' in p and not p.startswith('.🧬semio/🦑️repo/🎫️tickets/')]
if _r and not any(a.startswith('--repo-rust=') for a in _s.argv):print('STOP: Rust or Cargo files of repo; every worker may ask for a rebuild and running sync programs look for exactly this text; only with --repo-rust=<who checked it and why it is safe>:');[print('  ',p[-100:]) for p in _r[:8]];_s.exit(1)
import json,os,hashlib,re,subprocess,sys,time
H=os.path.expanduser('~/.local/share/semio/');n=sys.argv[1];S=H+n+'/';M=json.load(open(S+'stage.json'));D=list(M.get('deletes') or []);B=M['bases'];h=lambda p:hashlib.sha256(open(p,'rb').read()).hexdigest() if os.path.isfile(p) else None

for r_,_,fs in os.walk(S+'tree'):
    for f_ in fs:B.setdefault(os.path.relpath(os.path.join(r_,f_),S+'tree'),None)
F=[p for p in B if p not in D];R='--resume' in sys.argv;done={p for p in F if R and h(p)==h(S+'tree/'+p)}|{p for p in D if R and not os.path.exists(p)};bad=[p for p,b in B.items() if p not in done and h(p)!=b]+[p for p in D if p not in B and not os.path.isfile(p)];lost=[p for p in F if not os.path.isfile(S+'tree/'+p)]
T={p:os.path.basename(p) if not re.fullmatch(r'\W*\.\w+(\.\w+)?',os.path.basename(p)) else os.path.basename(os.path.dirname(p)) for p in D};use=[]
if D and '--uses-checked' not in sys.argv:
    w=sorted(set(T.values()));o=subprocess.run(['git','-c','core.fsmonitor=false','-c','core.quotepath=off','grep','-lIF','--untracked','--threads=4']+[x for k in w for x in ('-e',k)]+['--','*.ts','*.tsx','*.mjs','*.mts','*.rs','*.toml','*.json'],capture_output=True,text=True,env={**os.environ,'GIT_OPTIONAL_LOCKS':'0'}).stdout.split('\n')
    for f in filter(None,o):
        if f in D or f.startswith('.🧬semio/'):continue
        t=open(S+'tree/'+f if f in F else f,encoding='utf8',errors='replace').read()
        for s in re.findall(r'["\'`](\.{1,2}/[^"\'`\n]+)["\'`]',t):
            q=os.path.normpath(os.path.join(os.path.dirname(f),s))
            if q in D:use.append((f[-80:],q[-60:]))
KEEP=[('🤝️shared-worktree/🧩️change-group/📖️texts/','the self-check of the shared worktree fails on this file; repaired, new code would be sealed and services restart on the silent machines'),('🧩️change-group/🛬️arrival/📖️texts/','the self-check of the shared worktree fails on this file; repaired, new code would be sealed and services restart on the silent machines'),('🧩️change-group/📮️courier/📖️texts/','the self-check of the shared worktree fails on this file; repaired, new code would be sealed and services restart on the silent machines'),('🧩️change-group/⚖️settle/📖️texts/','the self-check of the shared worktree fails on this file; repaired, new code would be sealed and services restart on the silent machines'),('🧩️change-group/🪦️lost-lines/📖️texts/','the self-check of the shared worktree fails on this file; repaired, new code would be sealed and services restart on the silent machines'),('🧩️change-group/🧰️tool-check/📖️texts/','the self-check of the shared worktree fails on this file; repaired, new code would be sealed and services restart on the silent machines'),('🤝️shared-worktree/🧩️not-live/📖️texts/','the self-check of the shared worktree fails on this file; repaired, new code would be sealed and services restart on the silent machines'),('🔁️replica/🩹️pending-restores/🧬️schema/','the self-check of the shared worktree fails on this file; repaired, new code would be sealed and services restart on the silent machines'),('🧩️change-group/🛡️guard/🔣️.json','a set held by today\'s sync program can lose the edit of its author: observe only'),('🧩️change-group/⚖️settle/🎚️switch/🔣️.json','observe until ten judged decisions'),('⚙️operations/🗜️runtime/🔣️.json','the failing native preflight is a second hold until native builds ask the hold themselves'),('🏗️build/✋️holds/','the holds of the user'),('🗜️compaction/✋️hold/🔣️.json','the hold of the store compaction, only the user releases it'),('🔁️replica/🧷️sidecars/','workers install it by themselves: only after the user said yes'),('🔁️replica/🥾️entry/','the start program installs itself and restarts the daemon: only after the user said yes')]
plain=lambda s:s.replace('\ufe0f','')
touched=[(p,w) for p in list(F)+D for k,w in KEEP if plain(k) in plain(p) and '🧪' not in p and h(p)!=h(S+'tree/'+p)]
RULE='🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🛡️resilience/🟦️.ts'
def still_refused(p):
    """🩺️ The words with which live's own rule of the self-check (`textsProblemV1`) refuses the text as it stands after the landing; None when it would pass, when this stage changes the rule, or when the rule cannot be run."""
    if p not in F or not plain(p).endswith('📖texts/🔣.json') or any(plain(q).startswith(plain(os.path.dirname(RULE))) for q in list(F)+D):return None
    code='import {readFileSync} from "node:fs";const {textsProblemV1}=await import(process.argv[1]);console.log("RULE "+JSON.stringify(textsProblemV1(JSON.parse(readFileSync(process.argv[2],"utf8")))));'
    try:r=subprocess.run([os.path.expanduser('~/.local/bin/bun'),'-e',code,os.path.abspath(RULE),os.path.abspath(S+'tree/'+p)],capture_output=True,text=True,timeout=60)
    except (OSError,subprocess.SubprocessError):return None
    said=[l[5:] for l in r.stdout.split('\n') if l.startswith('RULE ')]
    try:word=json.loads(said[0]) if r.returncode==0 and len(said)==1 else None
    except ValueError:return None
    return word if isinstance(word,str) and word else None
refused={p:still_refused(p) for p,w in touched if w.startswith('the self-check of the shared worktree fails')}
for p,word in refused.items():print('GUARDED TEXT:',p[-70:],'| the self-check still refuses it after the landing: '+word if word else '| would pass the self-check, or its rule could not be asked')
touched=[(p,w) for p,w in touched if not refused.get(p)]
held={q:n for n in ('next-binary-rounds-stage','next-binary-speed-stage','healer-that-never-harms-stage','mesh-41-2-stage') for f in [os.path.expanduser('~/.local/share/semio/'+n+'/stage.json')] if os.path.exists(f) for q in json.load(open(f))['bases']}
early=[(q,held[q]) for q in list(B)+D if q in held]
if early and '--new-program-after-the-users-yes' not in sys.argv:
    print('STOP: files of the new sync program; a landing alone lets machines switch without approval:');[print('  ',q[-90:],'|',n) for q,n in early];sys.exit(1)
if touched and not any(a.startswith('--protected=') for a in sys.argv):
    print('STOP: protected files, only with --protected=<reason>:');[print('  ',p[-90:],'|',w) for p,w in touched];sys.exit(1)
try:
    unsent={}
    for machine,rows in json.load(open(H+'unsealed-2026-12-29/all.json')).items():
        for row in rows:
            if row['state'] in('live-is-base','clean-merge','conflict'):unsent.setdefault(row['path'],{})[machine]=row['state']
except (OSError,ValueError):unsent={}
hits=[(p,unsent[p]) for p in list(F)+D if p in unsent and h(p)!=(h(S+'tree/'+p) if p in F else None)]
for p,machines in hits:print('UNSENT EDIT of',' '.join(f'{m} ({s})' for m,s in sorted(machines.items())),'|',p[-90:])
if hits and '--unsent-read' not in sys.argv:print('STOP: silent machines hold unsent edits of these files; is each saved on the hub? then --unsent-read');sys.exit(1)
ESC=re.compile(r'\\u\{([0-9a-fA-F]{1,6})\}|\\u([0-9a-fA-F]{4})')
def plain(s):
    """🔤️ An import path as JavaScript reads it: `\\u{1fa86}` and `\\uFE0F` are the characters they name."""
    try:return ESC.sub(lambda k:chr(int(k[1] or k[2],16)),s).encode('utf-16','surrogatepass').decode('utf-16')
    except (ValueError,OverflowError):return s
gone=[]
for p in F:
    if p.endswith(('.ts','.tsx','.mjs','.mts')) and not p.startswith('.🧬semio/🦑️repo/🎫️tickets/'):
        for s in re.findall(r'''(?:^|[\n;])\s*(?:import|export)\b[^"'`;]*?["'](\.{1,2}/[^"'\n]+)["']''',open(S+'tree/'+p,encoding='utf8',errors='replace').read()):
            q=os.path.normpath(os.path.join(os.path.dirname(p),plain(s).split('?')[0]))
            if q in D or not any(x in F or os.path.exists(x) for x in (q,q+'.ts',q+'.tsx',q+'/index.ts')):gone.append((p[-60:],s))
read=[a.split('=',1)[1] for a in sys.argv if a.startswith('--text-read=')]
tale=[g for g in gone if g[0].endswith('.ts') and '🧪️tests' in g[0]] if '--test-texts-read' in sys.argv else [];tale+=[g for g in gone if g[1] in read and g not in tale];gone=[g for g in gone if g not in tale]
if tale:print('read by hand as mere text or a path joined elsewhere:',tale)
print('imports that lead nowhere',gone[:8]);print(len(F),'files to write,',len(D),'to delete; moved',bad,'; missing in tree',lost,'; deleted but still used',use[:8])
if bad or lost or use or gone:print('STOP');sys.exit(1)
N_=subprocess.run([sys.executable,'-I','/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/dropped-names.py',n],capture_output=True,text=True);print((N_.stdout+N_.stderr).strip())
if N_.returncode and '--names-read' not in sys.argv:print('STOP: names a file outside the stage still imports would be gone; read each, then --names-read');sys.exit(1)
if any(p.endswith('.rs') and not p.startswith('.🧬semio/') for p in F+D):
    Q_=subprocess.run([sys.executable,'-I','/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/LOGICAL-CHANGE-SETS-THAT-LEAVE-WHOLE-AND-COMPILE/rust-stage.py',n],capture_output=True,text=True);print('rust names, exit',Q_.returncode,(Q_.stdout+Q_.stderr).strip()[-1500:])
    if Q_.returncode and '--rust-names-read' not in sys.argv:print('STOP: Rust names this stage breaks (1) or that could not be judged (2); read them, then --rust-names-read');sys.exit(1)
RH='/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS/receivers-have.py';rh=subprocess.run([sys.executable,'-I',RH,n],capture_output=True,text=True);why=next((a.split('=',1)[1].strip() for a in sys.argv if a.startswith('--receivers-read=')),'')
print('\n'.join(l[:200] for l in rh.stdout.split('\n') if l and not l.startswith('ok')))
if rh.returncode and not why:print('STOP: a changed file newly asks for something that a receiving machine lacks, that no machine has yet, or whose state is not known; only with --receivers-read=<reason>',rh.stderr[-300:]);sys.exit(1)
if rh.returncode:print('receiving machines passed by with the reason:',why)
if any(p.startswith('🧰️framework/') and p.endswith(('.rs','.json','Cargo.toml')) or p in('Cargo.toml','Cargo.lock','rust-toolchain.toml','.cargo/config.toml') for p in F+D):
    sp=subprocess.run([sys.executable,'-I','/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/LOGICAL-CHANGE-SETS-THAT-LEAVE-WHOLE-AND-COMPILE/sealed-programs.py'],capture_output=True,text=True)
    if sp.returncode:print('STOP: the store holds a sealed sync program that is not known, or could not be read; only the coordinating session decides:',(sp.stdout+sp.stderr)[-600:]);sys.exit(1)
ow=subprocess.run([sys.executable,'-I','/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS/own-texts.py',n],capture_output=True,text=True);print(ow.stdout.strip())
if ow.returncode==3:print('STOP: a machine holds a text of its own that was never sent; secured and read, then ownTextsReason in the stage.json');sys.exit(1)
if ow.returncode not in(0,4):print('STOP: the own texts could not be asked for',ow.stderr[-300:]);sys.exit(1)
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
def hint(k,P):
    P=list(P)
    for i in range(0,len(P),2500):
        f='.cache/f/hints/%smain-'+n+k+('-%02d'%(i//2500) if len(P)>2500 else '');open(f%'.','w').write('\n'.join(P[i:i+2500]));os.replace(f%'.',f%''+'.hint')
N=[p for p in F if B[p] is None];C=[p for p in F if B[p] is not None];start=time.time();waited=not N or not C
for p in N+C:
    if p in C and not waited:
        again=False;hint('-new',N)
        while True:
            left=out(N,start-5)
            print(time.strftime('%T'),'new files not yet published:',len(left),flush=True)
            if not left:break
            if time.time()-start>420:print('STOP: new files are live and harmless, but not published; nothing changed yet. Go on later with --resume.',sorted(left)[:5]);sys.exit(3)
            if time.time()-start>90 and not again:
                again=True
                hint('-again',sorted(left))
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
hint('-all',list(F)+D);print(time.strftime('%T'),'LIVE',all(h(p)==h(S+'tree/'+p) for p in F) and not any(os.path.exists(p) for p in D),'rollback',K)
import subprocess
N='/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS/landing-notice.py'
if os.path.exists(N):subprocess.run([sys.executable,'-I',N,'write',S.rstrip('/')],check=False,capture_output=True,timeout=20)
