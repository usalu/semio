"""🔗️ Points the symlinks of a build copy that still lead into the live tree or another copy at the copy itself. Usage: python3 -I relink.py [<copy, ~/.g/ui by default> [<other copy> …]]"""
import os, sys
ui=os.path.expanduser(sys.argv[1] if len(sys.argv)>1 else '~/.g/ui'); live='/Users/ueli/Documents/semio'; others=[os.path.expanduser(o) for o in sys.argv[2:]]; n=miss=0; left=set()
for a,ds,fs in os.walk(ui):
    for d in list(ds)+fs:
        p=os.path.join(a,d)
        if os.path.islink(p):
            t=os.readlink(p); new=None
            for base in (live,*others):
                if t.startswith(base+'/'):
                    rest=t[len(base)+1:].replace('.cache/b/d/m/j/','.deps/'); new=os.path.join(ui,rest)
            if new:
                if os.path.exists(new): os.unlink(p); os.symlink(new,p); n+=1
                else: miss+=1; left.add(t[:120])
    ds[:]=[d for d in ds if not os.path.islink(os.path.join(a,d)) and d not in ('target','.git')]
print(n,'relinked',miss,'missing'); print(sorted(left)[:6])
