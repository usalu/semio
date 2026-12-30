"""🧊️ Renews the frozen tree of the postponed release build: `check` only reports, `renew <dir> <sha-list>` clones the live worktree once tooling stage 1 is live, applies the pending patches inside the clone and writes its checksum list."""
import ctypes,hashlib,os,shutil,subprocess,sys
T=os.path.dirname(os.path.abspath(__file__)); W=os.path.abspath(os.path.join(T,*['..']*7))
STAGE1='tooling-slot-stage1a.patch'
PATCHES=['capacity-second-build-and-lean-start.patch','hub-loss-rust-vector.patch','twin-cases-wirejson.patch']
DASH='🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard'; DASH_AT='a4148354808d'
BUILD='🧰️framework/🔨️modules/🏃️process/'
def git(at,*a): return subprocess.run(['git','-C',at,*a],capture_output=True)
def applies(at,name,*flags): return git(at,'apply','--check',*flags,os.path.join(T,name)).returncode==0
def state(at,name): return 'pending' if applies(at,name) else 'present' if applies(at,name,'-R') else 'conflict'
def files(name): return [row.split('\t',2)[2] for row in git(W,'apply','--numstat','-z',os.path.join(T,name)).stdout.decode().split('\0') if row]
def freeze(dest):
    libc=ctypes.CDLL(None,use_errno=True); made=set(); missing=0
    listed=lambda *a:git(W,'ls-files','-z',*a).stdout.decode().split('\0')
    generated=[p for p in listed('-o','-i','--exclude-standard','--','🧰️framework') if '/🤖️generated/' in p]
    paths=[p for p in listed()+listed('-o','--exclude-standard')+generated if p and not p.startswith(('.🧬semio/🦑️repo/🎫️tickets/','.cache/'))]
    for p in paths:
        target=os.path.join(dest,p); folder=os.path.dirname(target)
        if folder not in made: os.makedirs(folder,exist_ok=True); made.add(folder)
        if libc.clonefile(os.path.join(W,p).encode(),target.encode(),1)!=0: missing+=1
    shutil.rmtree(os.path.join(dest,DASH))
    archive=subprocess.Popen(['git','-C',W,'archive',DASH_AT,'--',DASH],stdout=subprocess.PIPE)
    subprocess.run(['tar','-x','-C',dest],stdin=archive.stdout,check=True)
    if archive.wait(): sys.exit('dashboard archive failed')
    print('frozen',len(paths),'skipped',missing)
stage1_live=os.path.exists(os.path.join(T,STAGE1)) and applies(W,STAGE1,'-R')
if sys.argv[1]=='check':
    print('stage1','live' if stage1_live else 'not live or drifted')
    for name in PATCHES: print(name,state(W,name))
    sys.exit(0)
dest,sums=map(os.path.abspath,sys.argv[2:4])
if not stage1_live: sys.exit('stage 1 is not live: no clone')
if os.path.exists(dest): sys.exit(dest+' exists')
freeze(dest)
for name in PATCHES:
    found=state(dest,name)
    if found=='conflict': sys.exit(name+' neither applies nor is present in the clone')
    if found=='pending' and git(dest,'apply',os.path.join(T,name)).returncode: sys.exit(name+' failed to apply')
    print(name,'applied' if found=='pending' else 'already present')
listed=sorted({p for name in PATCHES for p in files(name)}|{BUILD+'🧰️tools/🏃️run/🟦️.ts'})
with open(sums,'w') as out:
    for p in listed:
        if os.path.exists(os.path.join(dest,p)): out.write(hashlib.sha1(open(os.path.join(dest,p),'rb').read()).hexdigest()+'  '+p+'\n')
print('checksums',len(listed),sums)
