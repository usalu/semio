"""🔒️ Applies the 1223e patch chain to a scratch copy (manifests, locks, touched files) and checks the BIM lock files against it."""
import os,re,shutil,subprocess,tempfile
T=os.path.dirname(os.path.abspath(__file__)); root=os.getcwd()
chain=['entities-split-live-1223.patch']+[f'converge-1223e-{n}.patch' for n in ('0-prerequisites','1-schema','2-io','3-editor','4-manifests')]
w=tempfile.mkdtemp()
def put(f):
    if os.path.isfile(f):
        os.makedirs(os.path.dirname(f'{w}/{f}'),exist_ok=True); shutil.copy(f,f'{w}/{f}')
listed=subprocess.run(['git','ls-files','-z','-co','--exclude-standard','--','*Cargo.toml','*Cargo.lock'],capture_output=True,text=True,check=True).stdout
for f in listed.split('\0'):
    if f and not f.startswith('.'): put(f)
for p in chain:
    for f in re.findall(r'(?m)^--- a/([^\t\n]+)',open(f'{T}/{p}',encoding='utf-8',errors='replace').read()): put(f)
def packages(path):
    s=open(path,encoding='utf-8').read()
    return s,set(re.findall(r'\[\[package\]\]\nname = "([^"]+)"\nversion = "([^"]+)"',s))
locks=['✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model','✏️s/🔌️plugins/🏙️bim/🏭️bridge']
before={l:packages(f'{w}/{l}/Cargo.lock')[1] for l in locks}
for p in chain:
    r=subprocess.run(['patch','-p1','-f','-s','--no-backup-if-mismatch','-i',f'{T}/{p}'],cwd=w,capture_output=True,text=True)
    if r.returncode: raise SystemExit(p+r.stdout[:2000])
for l in locks:
    s,ids=packages(f'{w}/{l}/Cargo.lock')
    names={}
    for n,v in ids: names.setdefault(n,set()).add(v)
    bad=[d for d in re.findall(r'(?m)^ "([^"]+)",',s) if d.split()[0] not in names or (len(d.split())>1 and d.split()[1] not in names[d.split()[0]]) or (len(d.split())==1 and len(names[d])>1)]
    print(l.split('/')[-1],'lost',sorted(before[l]-ids),'bad references',bad[:5],len(bad))
    out=subprocess.run(['python3','-I',f'{root}/.cache/bim-goal/lockcheck.py',l],cwd=w,capture_output=True,text=True).stdout
    print('\n'.join(x for x in out.splitlines() if 'bim' in x or 'no manifest' in x or re.search(r"EXTRA \['",x) and 'bim' in x)[:2500])
    print(out.splitlines()[-1][:200] if out else 'no output')
shutil.rmtree(w)
