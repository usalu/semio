import json,os,shutil,subprocess,sys
S='/private/tmp/claude-501/s/630522798485/scratchpad';W='/Users/ueli/Documents/semio';X=S+'/slot-apply'
g={'__name__':'m'};sys.argv=['x'];exec(open(S+'/slot.py').read().replace("C=S+'/slot'","C=S+'/slot-apply'"),g)
files=json.load(open(S+'/slotfiles.json'));T=g['T'];git=g['git']
A=['python-host-bytecode','test-registration-inline-modules','twin-cases-wirejson','warden-booked-limit','walk-image-cleanup','cache-gc-tool-baseline','fleet-staged-proof','hub-loss-rust-vector']
B=['replica-test-isolation','sealed-verdict-judges','managed-tool-wait']
N=['schema-scope-units','twin-required','compliance-twins-and-string-lengths','retained-run-measured','decoder-close-source-turn','cli-root-diagnostic','reinstall-log-identity']
L=A+B
json.dump([A,B,N],open(S+'/stages.json','w'))
allf=sorted({p for n in L+N for p in files[n] if not (n=='compliance-twins-and-string-lengths' and p.startswith('✏️s/'))})
shutil.rmtree(X,ignore_errors=True);os.makedirs(X)
def g_(*a): return subprocess.run(['git','-C',X,'-c','core.quotePath=false','-c','core.autocrlf=false',*a],capture_output=True,check=True).stdout
g_('init','-q')
for p in allf:
    if os.path.exists(W+'/'+p): os.makedirs(os.path.dirname(X+'/'+p),exist_ok=True);shutil.copy2(W+'/'+p,X+'/'+p)
def tree(): g_('add','-A','-f','.');return g_('write-tree').decode().strip()
def ap(n,*extra):
    r=git(*extra,f'{T}/{n}.patch');assert r.returncode==0,(n,r.stderr)
cases=[p for p in files['twin-required'] if p.endswith('cases.json')][0]
t0=tree()
for n in A: ap(n)
ta=tree()
for n in B: ap(n)
t1=tree()
for n in N:
    ap(n,*((['--exclude=*twin-vectors/📼️cases.json'] if n in('twin-required','compliance-twins-and-string-lengths') else [])+(['--exclude=✏️s/*'] if n=='compliance-twins-and-string-lengths' else [])))
shutil.copy2(S+'/cases.merged.json',X+'/'+cases)
t2=tree()
out={'tooling-slot-batch':(t0,t2),'tooling-slot-stage1a':(t0,ta),'tooling-slot-stage1b':(ta,t1),'tooling-slot-stage2-native':(t1,t2)}
for name,(a,b) in out.items():
    for suffix,(x,y) in (('',(a,b)),('.reverse',(b,a))):
        d=g_('diff-tree','-r','-p','--no-renames','--binary','--full-index',x,y);open(f'{T}/{name}{suffix}.patch','wb').write(d)
        print(name+suffix,len(d),d.count(b'\ndiff --git')+d.startswith(b'diff --git'))
for name in('tooling-slot-batch','tooling-slot-stage1a'):
    r=subprocess.run(['git','--no-optional-locks','apply','--check',f'{T}/{name}.patch'],cwd=W,capture_output=True,text=True);print('live apply --check',name,r.returncode,r.stderr[:200])
g_('read-tree',t0)
for n in('stage1a','stage1b','stage2-native'): g_('apply','--cached',f'{T}/tooling-slot-{n}.patch')
print('1a+1b+2==batch',g_('write-tree').decode().strip()==t2)
g_('apply','--cached',f'{T}/tooling-slot-batch.reverse.patch');print('reverse restores',g_('write-tree').decode().strip()==t0)
g_('read-tree',ta);g_('apply','--cached',f'{T}/tooling-slot-stage1a.reverse.patch');print('1a reverse restores',g_('write-tree').decode().strip()==t0)
g_('read-tree',ta)
r=subprocess.run(['git','-C',X,'apply','--cached','--check',f'{T}/tooling-slot-stage2-native.patch'],capture_output=True,text=True);print('stage2 on 1a alone',r.returncode,r.stderr[:300])
g_('read-tree',t2)
