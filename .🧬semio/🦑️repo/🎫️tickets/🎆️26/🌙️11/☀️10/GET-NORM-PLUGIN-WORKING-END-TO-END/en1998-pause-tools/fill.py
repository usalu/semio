import os,subprocess,sys
R='/Users/ueli/Documents/semio'; F=sys.argv[1]
def fill(rel):
    a,b=f'{R}/{rel}',f'{F}/{rel}'
    if os.path.islink(a): return
    if os.path.isfile(a):
        if not os.path.exists(b): os.makedirs(os.path.dirname(b),exist_ok=True); subprocess.run(['cp','-c',a,b],check=True)
        return
    if not os.path.exists(b): os.makedirs(os.path.dirname(b),exist_ok=True); subprocess.run(['cp','-c','-R',a,b],check=True); return
    for n in os.listdir(a):
        if n not in('node_modules','target','.cache','.git'): fill(rel+'/'+n)
for r in sys.argv[2:]: fill(r)
for d,ds,fs in os.walk(F):
    for n in ds+fs:
        if os.path.islink(f'{d}/{n}'): os.unlink(f'{d}/{n}')
