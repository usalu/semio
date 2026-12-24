import sys,os,shutil
S,l=sys.argv[1:3]; n=0
for i,p in enumerate(open(l).read().splitlines()):
    f=f'{S}/{i:02d}'
    if os.path.exists(f) and not os.path.exists(p): os.makedirs(os.path.dirname(p),exist_ok=True); shutil.copyfile(f,p); n+=1; print('+',p.split('/')[2],'/'.join(p.split('/')[-6:-1])[-75:])
print('placed',n)
