"""🧹 Removes superseded compile units of the shared cargo build folder: per crate and profile the three newest variants and everything touched within two hours stay. Refuses to delete while any cargo or rustc runs, because a running build reads older units without touching them."""
import os,shutil,sys,time
root='/home/deck/semio/.cache/b/r/m/u/l/d/b';keep,hours=3,2.0
apply='--apply' in sys.argv;now=time.time();freed=count=0
assert os.path.isfile(os.path.join(root,'CACHEDIR.TAG'))
def builders():
    found=[]
    for pid in filter(str.isdigit,os.listdir('/proc')):
        try:name=open(f'/proc/{pid}/comm').read().strip()
        except OSError:continue
        if name in ('cargo','rustc'):found.append(f'{name}:{pid}')
    return found
if apply and (busy:=builders()):sys.exit('refused, builds are running: '+' '.join(busy))
for profile in ('debug',):
    build=os.path.join(root,profile,'build')
    for crate in sorted(os.listdir(build)):
        folder=os.path.join(build,crate);rows=[]
        if os.path.islink(folder) or not os.path.isdir(folder):continue
        for variant in os.listdir(folder):
            path=os.path.join(folder,variant);size=latest=0
            if os.path.islink(path) or not os.path.isdir(path):continue
            for base,_,files in os.walk(path):
                for name in files:
                    try:facts=os.lstat(os.path.join(base,name))
                    except OSError:continue
                    size+=facts.st_blocks*512;latest=max(latest,facts.st_mtime,facts.st_atime)
            rows.append((latest,size,path))
        for latest,size,path in sorted(rows,reverse=True)[keep:]:
            if now-latest<hours*3600:continue
            freed+=size;count+=1
            if apply:shutil.rmtree(path,ignore_errors=True)
print(('removed' if apply else 'would remove'),count,'variants',f'{freed/1e9:.1f} GB')
