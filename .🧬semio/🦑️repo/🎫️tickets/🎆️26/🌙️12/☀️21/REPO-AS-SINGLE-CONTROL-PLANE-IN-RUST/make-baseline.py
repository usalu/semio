import os,sys,subprocess,shutil
root='/Users/ueli/Documents/semio';S='/private/tmp/claude-501/s/021920679700/scratchpad'
bk=S+'/worktree-backup/22-0654';dst=S+'/rc_base'
shutil.rmtree(dst,ignore_errors=True)
names=subprocess.run(['git','ls-files','-z','--cached','--others','--exclude-standard','--','🧰️framework'],cwd=root,capture_output=True,check=True).stdout.split(b'\0')
import ctypes
clone=ctypes.CDLL(None).clonefile
for raw in names:
    if not raw: continue
    rel=raw.decode();src=root+'/'+rel
    if not os.path.isfile(src) or os.path.islink(src): continue
    d=dst+'/'+rel;os.makedirs(os.path.dirname(d),exist_ok=True)
    if clone(src.encode(),d.encode(),0): shutil.copyfile(src,d)
for d,_,fs in os.walk(bk):
    for f in fs:
        rel=os.path.relpath(os.path.join(d,f),bk);t=dst+'/'+rel
        os.makedirs(os.path.dirname(t),exist_ok=True)
        if os.path.exists(t): os.remove(t)
        shutil.copyfile(os.path.join(d,f),t)
patched=[l.split('\t')[0][6:].strip() for l in open(sys.argv[1]) if l.startswith('+++ b/')]
for rel in patched:
    if os.path.exists(bk+'/'+rel): continue
    old=subprocess.run(['git','show','HEAD:'+rel],cwd=root,capture_output=True)
    if old.returncode==0: open(dst+'/'+rel,'wb').write(old.stdout); print('head',rel.split('🏛️sealed/')[-1])
    else: print('new',rel.split('🏛️sealed/')[-1])
for f in os.listdir(root):
    p=root+'/'+f
    if f in ('🧰️framework','.git'): continue
    if os.path.isfile(p) and not os.path.islink(p): shutil.copyfile(p,dst+'/'+f)
    else: os.symlink(p,dst+'/'+f)
