import os,sys,shutil
live='/Users/ueli/Documents/semio'; root=sys.argv[1]
files=[l.rstrip('\n') for l in open(sys.argv[2]) if l.strip()]
real={''}
for f in files:
    p=f.split('/')
    for i in range(1,len(p)): real.add('/'.join(p[:i]))
for d in sorted(real,key=len):
    os.makedirs(os.path.join(root,d),exist_ok=True)
    src=os.path.join(live,d)
    if not os.path.isdir(src): continue
    for n in os.listdir(src):
        rel=(d+'/'+n) if d else n
        t=os.path.join(root,rel)
        if rel in real or rel in files or os.path.lexists(t) or n=='.git': continue
        os.symlink(os.path.join(live,rel),t)
for f in files:
    if os.path.exists(os.path.join(live,f)): shutil.copyfile(os.path.join(live,f),os.path.join(root,f))
