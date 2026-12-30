"""🧭️ Says what a tool stage could start, new files included. STOP (exit 1): contract files of the installed repo (a native install on the hub), Rust and Cargo files of repo and every file such a Rust file takes in with include_str!/include_bytes! (workers judge their native repo stale), files of the shared worktree that are no tests (services of the sync may load anew). Usage, from the checkout root: python3 -I stage-reach.py <stage>… | --test
@see ../../☀️27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/native-inputs.py"""
import json,os,re,sys
H=os.path.expanduser('~/.local/share/semio/');F='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/contract-files.txt'
TOPS=('🧰️framework/🛍️products/🦑️repo/🔨️modules','🧰️framework/🔨️modules/🏃️process');SKIP={'node_modules','target','dist','.cache','🗑️generated'}
TAKE=re.compile(r'include_(?:str|bytes)!\(\s*"([^"]+)"')
def taken(root='.'):
    out=set()
    for top in TOPS:
        for d,ds,fs in os.walk(os.path.join(root,top)):
            ds[:]=[x for x in ds if x not in SKIP]
            for f in fs:
                if f.endswith('.rs'):
                    for x in TAKE.findall(open(os.path.join(d,f),encoding='utf8',errors='replace').read()):out.add(os.path.relpath(os.path.normpath(os.path.join(d,x)),root))
    return out
def files(stage):
    j=json.load(open(stage+'/stage.json',encoding='utf8'));t=stage+'/tree/'
    return set(j['bases'])|set(j.get('deletes') or [])|{os.path.relpath(os.path.join(r,f),t) for r,_,fs in os.walk(t) for f in fs}
def reach(p,contract,native):
    code=[x for x in p if not x.startswith('.🧬semio/')]
    return {'contract':[x for x in code if x in contract],'rust':[x for x in code if '🦑️repo/' in x and x.endswith(('.rs','Cargo.toml','Cargo.lock'))],'native':[x for x in code if x in native],'worktree':[x for x in code if '🤝️shared-worktree/' in x and '🧪️tests/' not in x]}
def test():
    a='🧰️framework/🛍️products/🦑️repo/🔨️modules/'
    r=reach({a+'x/🦀️.rs',a+'x/a.json',a+'🤝️shared-worktree/b.ts',a+'🤝️shared-worktree/🧪️tests/b.ts','c.json',a+'x/fine.ts','.🧬semio/🦑️repo/🎫️tickets/n/🦀️.rs'},{'c.json'},{a+'x/a.json'})
    assert {k:len(v) for k,v in r.items()}=={'contract':1,'rust':1,'native':1,'worktree':1},r;assert sum(map(len,reach({a+'x/fine.ts'},set(),set()).values()))==0
    n=taken();assert len(n)>500,len(n);print('passes; the native repo takes in',len(n),'files')
if '--test' in sys.argv:test();sys.exit()
contract=set(open(F,encoding='utf8').read().split('\n'))-{''};native=taken();found=0
L='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/🗑️generated/sync-digest-now.txt'
listed={x.split('\t')[-1].strip() for x in open(L,encoding='utf8')} if os.path.exists(L) else None
for n in sys.argv[1:]:
    p=files(H+n);r=reach(p,contract,native);print('STOP ' if any(r.values()) else 'clean',n,len(p),'files:',', '.join(f'{k} {len(v)}' for k,v in r.items()))
    for k,v in r.items():
        for x in sorted(v)[:6]:print('     ',k,x[-95:])
    d=sorted(x for x in p if listed is not None and x in listed);print('      sync digest (no stop; weigh it, no restart seen from such changes on 30 December):','list missing' if listed is None else len(d),*[x[-70:] for x in d[:5]])
    found+=sum(map(len,r.values()))
sys.exit(found>0)
