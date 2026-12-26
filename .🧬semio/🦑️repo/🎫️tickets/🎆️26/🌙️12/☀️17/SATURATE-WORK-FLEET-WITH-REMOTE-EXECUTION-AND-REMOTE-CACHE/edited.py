import os,sys,hashlib
L=os.path.expanduser('~/Documents/semio/');out=sys.argv[1]
skip={'node_modules','.git','.cache','target','dist','.nx','bazel-out','⚡️cache','🗑️generated'}
def h(p):
    try: return hashlib.sha256(open(p,'rb').read()).hexdigest()
    except OSError: return None
for t in ('.ffm','.ffab','.ff','.ffbase','.sv'):
    r=os.path.expanduser('~/'+t); born=os.lstat(r).st_birthtime; n=new=diff=0
    with open(f'{out}/{t[1:]}.tsv','w') as f:
        for d,ds,fs in os.walk(r):
            ds[:]=[x for x in ds if x not in skip and not os.path.islink(os.path.join(d,x))]
            for x in fs:
                p=os.path.join(d,x); n+=1
                try: s=os.lstat(p)
                except OSError: continue
                if s.st_mtime<=born or not os.path.isfile(p) or os.path.islink(p): continue
                new+=1; rel=os.path.relpath(p,r)
                if h(p)!=h(L+rel): diff+=1; f.write(f"{s.st_mtime:.0f}\t{s.st_size}\t{'differs' if os.path.exists(L+rel) else 'only here'}\t{rel}\n")
    print(t,'files',n,'changed since creation',new,'not equal to live',diff,flush=True)
print('done',flush=True)
