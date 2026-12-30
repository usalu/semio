import ctypes,os,sys,time,filecmp
from concurrent.futures import ThreadPoolExecutor
src,dst,limit=sys.argv[1],sys.argv[2],float(sys.argv[3]); end=time.time()+limit
c=ctypes.CDLL(None,use_errno=True).clonefile; c.argtypes=[ctypes.c_char_p,ctypes.c_char_p,ctypes.c_uint32]
def one(p):
    q=os.path.join(src,os.path.relpath(p,dst))
    try:
        a,b=os.lstat(p),os.lstat(q)
        if a.st_size!=b.st_size or a.st_size<4096 or a.st_nlink>1 or (a.st_mode&0o170000)!=0o100000 or (b.st_mode&0o170000)!=0o100000 or a.st_mode!=b.st_mode: return 0
        if not filecmp.cmp(p,q,shallow=False): return 0
        t=p+".reclone"
        if c(os.fsencode(q),os.fsencode(t),1): return 0
        if not filecmp.cmp(p,t,shallow=False): os.unlink(t); return 0
        os.rename(t,p); return a.st_blocks*512
    except OSError: return 0
def walk():
    for d,_,fs in os.walk(dst):
        for f in fs:
            if time.time()>end: return
            yield os.path.join(d,f)
with ThreadPoolExecutor(6) as x: r=list(x.map(one,walk()))
print(f"{sum(1 for v in r if v)} of {len(r)} files, {sum(r)/2**30:.2f} GiB nominal, {'complete' if time.time()<end else 'cut off'}")
